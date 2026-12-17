//! OpenAI-kompatibler lokaler Inferenzserver. Keine URLs, Plugins oder
//! Dateipfade aus Modellantworten übernehmen.
use crate::fach::{Feld, Vorgabe};
use eframe::egui::*;
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    io::Write,
    process::{Command, Stdio},
    sync::mpsc,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Werkzeug {
    tool: String,
    area: Option<String>,
    reason: String,
    spacing: Option<String>,
    maximum: Option<bool>,
    start: Option<i32>,
    end: Option<i32>,
    fix: Option<i32>,
    loesen: Option<i32>,
}
fn anwenden(f: &Feld, antwort: &str) -> Result<(Vorgabe, String), String> {
    let w: Werkzeug =
        serde_json::from_str(antwort).map_err(|e| format!("Ungültiger Werkzeugaufruf. {e}"))?;
    if w.reason.trim().is_empty() || w.reason.len() > 1200 {
        return Err("Begründung fehlt oder ist zu lang.".into());
    }
    let mut v = f.eingabe.clone();
    match w.tool.as_str() {
        "layoutLinks" => {
            let v = match w.area.as_deref() {
                Some(name) if name != "Feld" => {
                    &mut v
                        .zones
                        .iter_mut()
                        .find(|b| b.name == name && !b.support)
                        .ok_or("Feld fehlt oder ist als Auflager geschützt.")?
                        .distribution
                }
                None if !v.zones.is_empty() => {
                    return Err("Bereich für die Korrektur benennen.".into())
                }
                _ => &mut v,
            };
            if let Some(x) = w.start {
                v.start = x
            }
            if let Some(x) = w.end {
                v.end = x
            }
            if let Some(x) = w.spacing {
                v.spacing = x
            }
            if let Some(x) = w.maximum {
                v.maximum = x
            }
            if let Some(x) = w.fix {
                if !v.locks.contains(&x) {
                    v.locks.push(x);
                    v.locks.sort()
                }
            }
            if let Some(x) = w.loesen {
                v.locks.retain(|n| *n != x)
            }
        }
        "inspectLinks" => {}
        _ => return Err("Unbekanntes Werkzeug. Keine Änderung.".into()),
    }
    let z = f.layout(&v)?;
    if !z.konflikte.is_empty() {
        return Err(z.konflikte.join("\n"));
    }
    Ok((v, w.reason))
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
    lauf: Option<(Feld, mpsc::Receiver<Antwort>)>,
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
    fn anfrage(&self, f: &Feld) -> Result<(u16, Value), String> {
        let port = self
            .port
            .parse::<u16>()
            .ok()
            .filter(|n| *n > 0)
            .ok_or("Port prüfen.")?;
        if !self.aktiv || self.modell.trim().is_empty() || self.frage.trim().is_empty() {
            return Err("Lokales Modell bestätigen und Auftrag eingeben.".into());
        }
        let sys="Du bist Astra in REBAR. Antworte nur als JSON-Objekt mit tool (layoutLinks für Vorschlag oder inspectLinks für Prüfung), reason (deutsche Begründung bis 12 Wörter), bei mehreren Bereichen zwingend area mit dem exakten Feldnamen (erstes Feld heißt Feld). Auflager bleiben gesperrt. Optional spacing (ganze Zahl mit Einheit mm oder cm), maximum (bool), start und end (ganze mm), fix oder loesen (Achse in mm). Sende nur ausdrücklich gewünschte Änderungen. Alle 15 cm bedeutet exakt, höchstens bedeutet maximum=true. Keine eigenen Bemessungswerte, Freigaben oder Aussagen über bereits ausgeführte Aktionen. Unklare Vorgaben mit inspectLinks klären.";
        let zones = |v: &Vorgabe| {
            (0..=v.zones.len()).map(|i|{
            let (area,locked,b)=f.bereich(v,i);
            json!({"area":area,"locked":locked,"start":b.start,"end":b.end,"spacing":b.spacing,"maximum":b.maximum,"fixed":b.locks})
        }).collect::<Vec<_>>()
        };
        let context = json!({"question":self.frage,"current":zones(&f.eingabe),"accepted":zones(&f.entwurf),"lengthMm":f.quelle.laenge(),"supportAxesMm":f.quelle.structure.supports_mm});
        let mut body = json!({"model":self.modell,"messages":[{"role":"system","content":sys},{"role":"user","content":context.to_string()}],"temperature":0,"max_tokens":180,"stream":false,"response_format":{"type":"json_object"}});
        if self.modell == "grat" {
            body["chat_template_kwargs"] = json!({"enable_thinking":false});
            body["response_format"]["schema"] = json!({"type":"object","properties":{
                "tool":{"type":"string","enum":["layoutLinks","inspectLinks"]},"reason":{"type":"string"},"area":{"type":"string"},"spacing":{"type":"string"},"maximum":{"type":"boolean"},"start":{"type":"integer"},"end":{"type":"integer"},"fix":{"type":"integer"},"loesen":{"type":"integer"}
            },"required":["tool","reason"],"additionalProperties":false});
        }
        Ok((port, body))
    }
    pub fn probe() -> Result<(), String> {
        let f = crate::fach::Fach::beispiel().feld.unwrap();
        let client=Self{aktiv:true,frage:"Ändere ausschließlich den Abstand im Feld auf exakt 120 mm. Behalte beide Randachsen.".into(),..Self::neu()};
        let (port, body) = client.anfrage(&f)?;
        let (v, reason) = anwenden(&f, &senden(port, body)?)?;
        let mut ziel = f.eingabe.clone();
        ziel.spacing = "120 mm".into();
        if v.spacing == "12 cm" {
            ziel.spacing = v.spacing.clone()
        }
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
        let (port, body) = self.anfrage(f)?;
        let (tx, rx) = mpsc::channel();
        let c = ui.ctx().clone();
        std::thread::spawn(move || {
            let _ = tx.send(senden(port, body));
            c.request_repaint();
        });
        self.lauf = Some((f.clone(), rx));
        self.info.clear();
        Ok(())
    }
    pub fn zeigen(&mut self, ui: &mut Ui, f: &Feld) -> Option<Vorgabe> {
        let mut neu = None;
        if let Some((alt, rx)) = &self.lauf {
            if let Ok(result) = rx.try_recv() {
                self.info = if alt != f {
                    "Auswahl oder Vorgabe geändert. Antwort verworfen.".into()
                } else {
                    match result.and_then(|s| anwenden(f, &s)) {
                        Ok((v, text)) => {
                            if v != f.eingabe {
                                neu = Some(v)
                            }
                            format!("KI-Vorschlag · {text}")
                        }
                        Err(e) => e,
                    }
                };
                self.lauf = None;
            }
        }
        ui.collapsing("KI auf diesem Rechner",|ui|{
            ui.label("Nur einen offline betriebenen Modellserver verwenden. Auftrag und Feldmaße gehen an 127.0.0.1.");
            ui.horizontal_wrapped(|ui|{
                ui.label("Port");ui.add(TextEdit::singleline(&mut self.port).desired_width(60.).char_limit(5));
                ui.add(TextEdit::singleline(&mut self.modell).desired_width(140.).hint_text("Modellname").char_limit(128));
            });
            ui.checkbox(&mut self.aktiv,"Lokales Modell ohne Weiterleitung");
            ui.add(TextEdit::multiline(&mut self.frage).desired_rows(2).hint_text("Auftrag oder Korrektur").char_limit(1200));
            if self.lauf.is_some(){
                if ui.button("Antwort verwerfen").clicked(){self.lauf=None}
            }else if ui.add_enabled(self.aktiv,Button::new("KI-Vorschau anfordern")).clicked(){
                if let Err(e)=self.starten(ui,f){self.info=e}
            }
            ui.label(&self.info);
        });
        neu
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn werkzeug_vorschau_bleibt_lokal() {
        let f = crate::fach::Fach::beispiel().feld.unwrap();
        let (v, _) = anwenden(
            &f,
            r#"{"tool":"layoutLinks","spacing":"120 mm","fix":2400,"reason":"Korrektur"}"#,
        )
        .unwrap();
        assert_eq!(f.layout(&v).unwrap().achsen.len(), 31);
        assert_ne!(v, f.entwurf);
        assert!(anwenden(&f, r#"{"tool":"publish","reason":"X"}"#).is_err());
        assert!(anwenden(&f, r#"{"tool":"layoutLinks","spacing":"15","reason":"X"}"#).is_err());
    }
}
