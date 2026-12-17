//! OpenAI-kompatibler lokaler Inferenzserver. Keine URLs, Plugins oder
//! Dateipfade aus Modellantworten übernehmen.
use crate::auftrag::Auftrag;
use crate::fach::{Feld, Vorgabe};
use eframe::egui::*;
use serde_json::{json, Value};
use std::{
    io::Write,
    process::{Command, Stdio},
    sync::mpsc,
};

fn anwenden(f: &Feld, auftrag: &Auftrag, antwort: &str) -> Result<(Vorgabe, String), String> {
    let mut w: Value = serde_json::from_str(antwort)
        .map_err(|_| "Keine lesbare Werkzeugantwort. Auftrag bitte präzisieren.")?;
    let obj = w.as_object_mut().ok_or("Ungültige Werkzeugantwort.")?;
    let reason = obj
        .remove("reason")
        .and_then(|v| v.as_str().map(str::to_owned))
        .filter(|v| !v.trim().is_empty() && v.len() <= 800)
        .ok_or("Begründung fehlt oder ist zu lang.")?;
    let decision = obj.remove("decision");
    if decision.as_ref().and_then(Value::as_str) == Some("clarify") {
        return Err(format!("Rückfrage des Modells · {reason}"));
    }
    if decision != Some(json!("confirm")) || w != auftrag.parameter() {
        return Err(format!(
            "Antwort weicht vom Auftrag ab. Bitte Ziel und Maß prüfen · {}",
            auftrag.beschreibung()
        ));
    }
    Ok((auftrag.vorschau(f)?, reason))
}
fn senden(port: u16, body: Value) -> Result<String, String> {
    let mut cmd = Command::new(if cfg!(windows) { "curl.exe" } else { "curl" });
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let mut child = cmd
        .args([
            "-q",
            "--noproxy",
            "*",
            "--proto",
            "=http",
            "--max-time",
            "90",
            "--connect-timeout",
            "3",
            "--max-filesize",
            "262144",
            "-fsS",
            "-H",
            "Content-Type: application/json",
            "--data-binary",
            "@-",
        ])
        .arg(format!("http://127.0.0.1:{port}/v1/chat/completions"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Lokales curl fehlt. {e}"))?;
    let write = child
        .stdin
        .take()
        .unwrap()
        .write_all(body.to_string().as_bytes());
    let output = child.wait_with_output().map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(format!("KI nicht erreichbar oder Anfrage abgelehnt. Port {port}, Modell und lokalen Server prüfen."));
    }
    write.map_err(|e| e.to_string())?;
    let json: Value = serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())?;
    json["choices"][0]["message"]["content"]
        .as_str()
        .map(str::to_owned)
        .ok_or("Keine Modellantwort empfangen.".into())
}
type Antwort = Result<String, String>;
#[derive(Default)]
pub struct Astra {
    port: String,
    modell: String,
    frage: String,
    aktiv: bool,
    lauf: Option<(Feld, String, Auftrag, mpsc::Receiver<Antwort>)>,
    angebot: Option<(Feld, String, Vorgabe)>,
    info: String,
}
impl Astra {
    pub fn neu() -> Self {
        Self {
            port: std::env::var("KIONOV_AI_PORT").unwrap_or("8080".into()),
            modell: std::env::var("KIONOV_AI_MODEL").unwrap_or_default(),
            ..Default::default()
        }
    }
    fn anfrage(&self, f: &Feld) -> Result<(u16, Value, Auftrag), String> {
        let port = self
            .port
            .parse::<u16>()
            .ok()
            .filter(|n| *n > 0)
            .ok_or("Port prüfen.")?;
        if !self.aktiv || self.modell.trim().is_empty() || self.frage.trim().is_empty() {
            return Err("Lokales Modell bestätigen und Auftrag eingeben.".into());
        }
        let auftrag = Auftrag::lesen(f, &self.frage)?;
        let v = auftrag.vorschau(f)?;
        let (_, _, b) = f.bereich(&f.eingabe, auftrag.index);
        let sys="Prüfe, ob die vorgeschlagene Aktion der deutschen Anweisung entspricht. Nur ein JSON-Objekt. Übernimm die Schlüssel und Werte aus candidate unverändert, Maße in mm. Ergänze decision (confirm bei Übereinstimmung, sonst clarify) und reason (kurze deutsche Begründung oder Rückfrage). Keine weiteren Schlüssel. Keine Freigabe.";
        let a = f.bereich(&v, auftrag.index).2;
        let count = f
            .layout(&v)
            .ok()
            .map(|z| z.stellen.range(a.start..=a.end).count());
        let context = json!({"question":self.frage,"candidate":auftrag.parameter(),"current":{"start":b.start,"end":b.end,"spacing":b.spacing,"maximum":b.maximum,"locks":b.locks},"fieldBars":count});
        let mut body = json!({"model":self.modell,"messages":[{"role":"system","content":sys},{"role":"user","content":context.to_string()}],"temperature":0,"max_tokens":160,"stream":false,"response_format":{"type":"json_object"}});
        if self.modell == "grat" {
            body["chat_template_kwargs"] = json!({"enable_thinking":false});
            body["response_format"]["schema"] = auftrag.schema();
        }
        Ok((port, body, auftrag))
    }
    pub fn probe() -> Result<(), String> {
        let f = crate::fach::Fach::beispiel().feld.unwrap();
        let client=Self{aktiv:true,frage:"Ändere ausschließlich den Abstand im Feld auf exakt 120 mm. Behalte beide Randachsen.".into(),..Self::neu()};
        let (port, body, auftrag) = client.anfrage(&f)?;
        let (v, reason) = anwenden(&f, &auftrag, &senden(port, body)?)?;
        let mut ziel = f.eingabe.clone();
        ziel.spacing = "120 mm".into();

        if v != ziel {
            return Err("Modellvorschlag weicht vom synthetischen Auftrag ab.".into());
        }
        println!(
            "{} · {} Bügel · {reason}",
            v.spacing,
            f.layout(&v)?.achsen.len()
        );
        Ok(())
    }
    fn starten(&mut self, ui: &Ui, f: &Feld) -> Result<(), String> {
        let (port, body, auftrag) = self.anfrage(f)?;
        let (tx, rx) = mpsc::channel();
        let c = ui.ctx().clone();
        std::thread::spawn(move || {
            let _ = tx.send(senden(port, body));
            c.request_repaint();
        });
        self.info = format!("Modell prüft · {}", auftrag.beschreibung());
        self.lauf = Some((f.clone(), self.frage.clone(), auftrag, rx));
        Ok(())
    }
    pub fn zeigen(&mut self, ui: &mut Ui, f: &Feld) -> Option<Vorgabe> {
        let mut neu = None;
        if let Some((alt, frage, auftrag, rx)) = &self.lauf {
            if let Ok(result) = rx.try_recv() {
                self.info = if alt != f || frage != &self.frage || !self.aktiv {
                    "Auswahl oder Vorgabe geändert. Antwort verworfen.".into()
                } else {
                    match result.and_then(|s| anwenden(f, auftrag, &s)) {
                        Ok((v, text)) => {
                            if v != f.eingabe {
                                self.angebot = Some((alt.clone(), frage.clone(), v))
                            }
                            format!("{}\nModell · {text}", auftrag.beschreibung())
                        }
                        Err(e) => e,
                    }
                };
                self.lauf = None;
            }
        }
        if self
            .angebot
            .as_ref()
            .is_some_and(|(alt, frage, _)| alt != f || frage != &self.frage)
        {
            self.angebot = None;
            self.info = "Vorschlag nach Änderung verworfen.".into()
        }
        ui.collapsing("KI auf diesem Rechner", |ui| {
            ui.label("Nur offline verwenden. Lokales Modell prüft Auftrag, Bereich und Maße.");
            ui.horizontal_wrapped(|ui| {
                ui.label("Port");
                ui.add(
                    TextEdit::singleline(&mut self.port)
                        .desired_width(60.)
                        .char_limit(5),
                );
                ui.add(
                    TextEdit::singleline(&mut self.modell)
                        .desired_width(140.)
                        .hint_text("Modellname")
                        .char_limit(128),
                );
            });
            ui.checkbox(&mut self.aktiv, "Lokales Modell ohne Weiterleitung");
            ui.label("Eine Änderung je Auftrag. Bei mehreren Feldern den Bereich nennen.");
            if ui
                .add(
                    TextEdit::multiline(&mut self.frage)
                        .desired_rows(3)
                        .hint_text("Abstand im Feld auf exakt … mm")
                        .char_limit(1200),
                )
                .changed()
                || !self.aktiv
            {
                self.lauf = None;
                self.angebot = None;
                self.info.clear();
            }
            let klar = match Auftrag::lesen(f, &self.frage) {
                Ok(a) => {
                    ui.label(format!("Lokal erkannt · {}", a.beschreibung()));
                    true
                }
                Err(e) => {
                    if !self.frage.trim().is_empty() {
                        ui.label(format!("Bitte präzisieren · {e}"));
                    }
                    false
                }
            };
            if self.lauf.is_some() {
                if ui.button("Antwort verwerfen").clicked() {
                    self.lauf = None;
                    self.info.clear()
                }
            } else if ui
                .add_enabled(self.aktiv && klar, Button::new("KI-Vorschau anfordern"))
                .clicked()
            {
                self.angebot = None;
                if let Err(e) = self.starten(ui, f) {
                    self.info = format!("Bitte Auftrag prüfen · {e}")
                }
            }
            ui.label(&self.info);
            if self.angebot.is_some() {
                if ui.button("In Vorschau anzeigen").clicked() {
                    neu = self.angebot.take().map(|(_, _, v)| v);
                    self.info = "In der Vorschau. Vor der Übernahme prüfen.".into()
                }
                if ui.button("Vorschlag verwerfen").clicked() {
                    self.angebot = None;
                    self.info.clear()
                }
            }
        });
        neu
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ziel_und_masse_bleiben_an_den_auftrag_gebunden() {
        let f = crate::fach::Fach::beispiel().feld.unwrap();
        for (eingabe, mm) in [
            ("Setze Abstand im Feld auf exakt 12 cm", 120),
            ("Bügel alle 90mm", 90),
            ("Abstand höchstens 155 mm", 155),
        ] {
            let a = Auftrag::lesen(&f, eingabe).unwrap();
            let mut w = a.parameter();
            w["decision"] = json!("confirm");
            w["reason"] = json!("Prüfung");
            let (v, _) = anwenden(&f, &a, &w.to_string()).unwrap();
            assert_eq!(v.spacing, format!("{mm} mm"));
            assert_eq!(v.maximum, mm == 155);
            for (key, value) in [
                ("area", json!("Ost")),
                ("tool", json!("inspectLinks")),
                ("start", json!(1200)),
                ("fix", json!(2400)),
                ("spacing", json!(999)),
                ("maximum", json!(mm != 155)),
                ("decision", json!("clarify")),
            ] {
                let mut bad = w.clone();
                bad[key] = value;
                assert!(anwenden(&f, &a, &bad.to_string()).is_err())
            }
        }
        for frage in [
            "Abstand 120 mm",
            "Abstand exakt 120",
            "Abstand exakt 120 mm und 180 mm",
            "Abstand nicht exakt 100 mm",
            "Abstand im Feld West exakt 150 mm",
            "Löse Bügel 2400 mm",
        ] {
            assert!(Auftrag::lesen(&f, frage).is_err(), "{frage}")
        }
        let a = Auftrag::lesen(&f, "Prüfe den Abstand").unwrap();
        assert_eq!(a.parameter()["tool"], "inspectLinks");
        let a = Auftrag::lesen(&f, "Fixiere Achse bei 2400 mm").unwrap();
        assert_eq!(a.vorschau(&f).unwrap().locks, [2400]);
        let (_, s) = crate::entwurf::lokal(std::path::Path::new("beispiele/Zweifeldtraeger.json"))
            .unwrap()
            .unwrap();
        let f = s.fach.feld.unwrap();
        assert!(Auftrag::lesen(&f, "Abstand exakt 100 mm").is_err());
        assert!(Auftrag::lesen(&f, "Abstand im Bereich Mitte exakt 100 mm").is_err());
        let v = Auftrag::lesen(&f, "Abstand im Feld Ost exakt 100 mm")
            .unwrap()
            .vorschau(&f)
            .unwrap();
        assert_eq!(v.zones[1].distribution.spacing, "100 mm");
        assert_eq!(v.zones[0], f.eingabe.zones[0]);
        assert_eq!(v.spacing, f.eingabe.spacing);
    }
}
