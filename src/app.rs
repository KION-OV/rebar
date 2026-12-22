//! Arbeitsoberfläche der Fachanwendung. Quelle, Entwurf und Navigation leben getrennt.
use crate::{
    ansicht::Ansicht,
    anzeige::*,
    design::*,
    entwurf::{self, Stand},
    fach,
    plan::Plan,
    profil::*,
};
use eframe::egui::*;
use std::{
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver},
        Arc,
    },
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seite {
    Arbeit,
    Flaechen,
    Fundamente,
    Pfahlkopf,
    Spannstahl,
    Zugband,
    Stuetzen,
    Modell,
    Projekt,
    Verlauf,
    Hilfe,
}
impl Seite {
    fn titel(self) -> &'static str {
        match self {
            Self::Arbeit => TITEL,
            Self::Flaechen => "Platten und Wände",
            Self::Fundamente => "Fundamente",
            Self::Pfahlkopf => "Pfahlkopfplatten",
            Self::Spannstahl => "Spannglieder",
            Self::Zugband => "Zugbänder",
            Self::Stuetzen => "Stützen",
            Self::Modell => "Grundriss, 3D und Objekte",
            Self::Projekt => "Projektstand",
            Self::Verlauf => "Bearbeitungsverlauf",
            Self::Hilfe => "Hilfe und Grenzen",
        }
    }
}
#[derive(Clone, Copy)]
enum Datei {
    Protokoll,
    Plan,
    Entwurf,
    Speichern,
    Rueckgabe,
    Register,
    Liste(bool, bool),
}
#[derive(Clone)]
enum Aktion {
    Oeffnen(Datei),
    Pfad(PathBuf),
    Beispiel,
    Neu,
    Schliessen,
}
struct Arbeit {
    stop: Arc<AtomicBool>,
    result: Receiver<Result<Plan, String>>,
}
struct Schritt {
    vorher: Stand,
    titel: String,
}
#[derive(Default)]
struct Suche {
    offen: bool,
    neu: bool,
    wort: String,
    treffer: usize,
    focus: Option<Id>,
}
pub struct App {
    ui: Workspace,
    ki: crate::astra::Astra,
    feldansicht: crate::verlegung::Ansicht,
    flaechenansicht: crate::flaechen::Sicht,
    fundamentansicht: crate::fundament::Sicht,
    pfahlkopfansicht: crate::pfahlkopf::Sicht,
    anschlussansicht: crate::flaechen::plattenanschluss::Sicht,
    spannstahlansicht: crate::spannstahl::Sicht,
    zugbandansicht: crate::zugband::Sicht,
    stuetzenansicht: crate::stuetzenkorb::Sicht,
    menu: Menu,
    grat: bool,
    schmal: bool,
    details: bool,
    seite: Seite,
    letzte: Seite,
    plan: Plan,
    stand: Stand,
    gesichert: Stand,
    wahl: Option<String>,
    historie: Vec<Schritt>,
    wieder: Vec<Schritt>,
    ansicht: Ansicht,
    suche: Suche,
    hinweis: Option<(String, bool)>,
    auftrag: Option<Arbeit>,
    bestaetigung: Option<Aktion>,
    exit_ok: bool,
    pfad: Option<(Datei, String)>,
    pub capture: Option<PathBuf>,
    frame: u32,
}
fn einstellung() -> Option<PathBuf> {
    let dir = if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".config")))
    };
    dir.map(|x| x.join("KIONOV").join(ID).join("navigation.json"))
}
fn startziel(p: &Plan) -> Option<String> {
    if p.bezug.beispiel && p.index(FOKUS).is_some() {
        Some(FOKUS.into())
    } else {
        p.teile
            .iter()
            .find(|v| v.geschoss == p.aktiv)
            .map(|v| v.token.clone())
    }
}
impl App {
    pub fn neu(c: &Context, p: Plan, grat: bool, capture: Option<PathBuf>) -> Self {
        style(c);
        let mut menu = Menu::Auto;
        if capture.is_none() && !cfg!(test) {
            if let Some(b) = einstellung().and_then(|path| std::fs::read(path).ok()) {
                menu = serde_json::from_slice(&b).unwrap_or_default()
            }
        }
        let seite = if p.bezug.beispiel || p.eigen() {
            Seite::Arbeit
        } else {
            Seite::Modell
        };
        let wahl = startziel(&p);
        let stand = Self::anfang(&p);
        Self {
            ui: Workspace::new(c),
            ki: crate::astra::Astra::neu(),
            feldansicht: Default::default(),
            flaechenansicht: Default::default(),
            fundamentansicht: Default::default(),
            pfahlkopfansicht: Default::default(),
            anschlussansicht: Default::default(),
            spannstahlansicht: Default::default(),
            zugbandansicht: Default::default(),
            stuetzenansicht: Default::default(),
            menu,
            grat,
            seite,
            letzte: seite,
            details: false,
            schmal: false,
            plan: p,
            stand: stand.clone(),
            gesichert: stand,
            wahl,
            historie: Vec::new(),
            wieder: Vec::new(),
            ansicht: Ansicht::neu(),
            suche: Suche::default(),
            hinweis: None,
            auftrag: None,
            bestaetigung: None,
            exit_ok: false,
            pfad: None,
            capture,
            frame: 0,
        }
    }
    fn anfang(p: &Plan) -> Stand {
        let mut stand = Stand::default();
        if p.bezug.beispiel {
            stand.fach = fach::Fach::beispiel()
        }
        stand
    }
    fn offen(&self) -> bool {
        self.stand != self.gesichert
    }
    fn melden(&mut self, text: impl Into<String>, fehler: bool) {
        self.hinweis = Some((text.into(), fehler))
    }
    pub fn plan_3d(&mut self) {
        if self.plan.raummodell.vorhanden() {
            self.weg(Seite::Modell);
            self.ansicht.liste = false;
            self.ansicht.raum = true;
        }
    }
    fn weg(&mut self, z: Seite) {
        if z != self.seite {
            self.letzte = self.seite;
            self.seite = z
        }
        self.details = false;
        self.hinweis = None;
    }
    fn merke(&mut self, vorher: Stand, titel: &str) {
        if self.stand == vorher {
            return;
        }
        self.plan.aktualisiere(&self.stand);
        if self.historie.len() == 80 {
            self.historie.remove(0);
        }
        self.historie.push(Schritt {
            vorher,
            titel: titel.into(),
        });
        self.wieder.clear();
    }
    fn rueck(&mut self, redo: bool) {
        let s = if redo {
            self.wieder.pop()
        } else {
            self.historie.pop()
        };
        if let Some(s) = s {
            let vorher = std::mem::replace(&mut self.stand, s.vorher);
            self.plan.aktualisiere(&self.stand);
            self.wahl = self
                .stand
                .fach
                .feld
                .as_ref()
                .map(|f| f.quelle.plan.member_id.clone())
                .or_else(|| startziel(&self.plan));
            self.feldansicht = Default::default();
            self.ki = crate::astra::Astra::neu();
            let name = s.titel;
            if name.starts_with("Astra") {
                self.feldansicht.zeige_entwurf();
            }
            self.melden(
                format!(
                    "{} · {name}",
                    if redo {
                        "Wiederhergestellt"
                    } else {
                        "Zurückgenommen"
                    }
                ),
                false,
            );
            let neu = Schritt {
                vorher,
                titel: name,
            };
            if redo {
                self.historie.push(neu)
            } else {
                self.wieder.push(neu)
            }
        }
    }
    fn empfehlung(&self) -> String {
        self.stand
            .fach
            .feld
            .as_ref()
            .map(|f| f.empfehlung())
            .unwrap_or_else(|| fach::pruefe(&self.plan))
    }
    fn astra(&mut self) {
        let alt = self.stand.clone();
        let text = self.empfehlung();
        if let Err(e) = self.stand.fach.aktuell(&self.plan) {
            self.melden(e, true);
            return;
        }
        if let Some(f) = &mut self.stand.fach.feld {
            if let Err(e) = self.stand.blatt.sperre(f, &f.eingabe) {
                self.melden(e, true);
                return;
            }
            if let Err(e) = f.anwenden() {
                self.melden(e, true);
                return;
            }
            self.stand.markierung = Some(f.quelle.plan.member_id.clone());
            self.feldansicht.zeige_entwurf();
        } else {
            self.stand.markierung = self.wahl.clone()
        }
        self.stand.vorschlag = Some(text);
        self.merke(alt, "Astra · lokaler Entwurf");
        self.melden("Lokal übernommen. Keine Freigabe oder Übertragung.", false)
    }
    fn neuer_stand(&mut self, p: Plan) {
        let seite = if p.bezug.beispiel || p.eigen() {
            Seite::Arbeit
        } else {
            Seite::Modell
        };
        self.wahl = startziel(&p);
        self.plan = p;
        self.ki = crate::astra::Astra::neu();
        self.stand = Self::anfang(&self.plan);
        self.feldansicht = Default::default();
        self.flaechenansicht = Default::default();
        self.fundamentansicht = Default::default();
        self.pfahlkopfansicht = Default::default();
        self.anschlussansicht = Default::default();
        self.spannstahlansicht = Default::default();
        self.zugbandansicht = Default::default();
        self.stuetzenansicht = Default::default();
        self.gesichert = self.stand.clone();
        self.historie.clear();
        self.wieder.clear();
        self.ansicht = Ansicht::neu();
        self.suche = Suche::default();
        self.weg(seite);
        self.letzte = seite;
    }
    fn anfordern(&mut self, aktion: Aktion, c: &Context) {
        if self.auftrag.is_some() {
            self.melden("Bitte den laufenden Import beenden oder abbrechen.", true);
            return;
        }
        if self.offen()
            && !matches!(
                aktion,
                Aktion::Oeffnen(
                    Datei::Speichern
                        | Datei::Rueckgabe
                        | Datei::Register
                        | Datei::Protokoll
                        | Datei::Liste(..)
                )
            )
        {
            self.bestaetigung = Some(aktion);
            return;
        }
        self.start(aktion, c)
    }
    fn start(&mut self, aktion: Aktion, c: &Context) {
        match aktion {
            Aktion::Neu => self.neuer_stand(Plan::neu()),
            Aktion::Beispiel => self.neuer_stand(Plan::beispiel()),
            Aktion::Schliessen => {
                self.exit_ok = true;
                c.send_viewport_cmd(ViewportCommand::Close)
            }
            Aktion::Pfad(p) => self.datei(
                if p.extension()
                    .is_some_and(|x| x.eq_ignore_ascii_case("json"))
                {
                    Datei::Entwurf
                } else {
                    Datei::Plan
                },
                &p,
                c,
            ),
            Aktion::Oeffnen(art) => {
                #[cfg(windows)]
                {
                    let picker = rfd::FileDialog::new();
                    let pfad = match art {
                        Datei::Rueckgabe | Datei::Register => picker.pick_folder(),
                        Datei::Protokoll => picker
                            .add_filter("Prüfprotokoll", &["html"])
                            .set_file_name("REBAR-Pruefprotokoll.html")
                            .save_file(),
                        Datei::Liste(_, csv) => {
                            let ext = if csv { "csv" } else { "html" };
                            picker
                                .add_filter("Ausgabe", &[ext])
                                .set_file_name(format!("Bewehrung.{ext}"))
                                .save_file()
                        }
                        Datei::Plan => picker.add_filter("KIONOV.plan", &["kplan"]).pick_file(),
                        Datei::Entwurf => picker.add_filter("Fachentwurf", &["json"]).pick_file(),
                        Datei::Speichern => picker
                            .add_filter("Fachentwurf", &["json"])
                            .set_file_name(format!("KIONOV-{ID}-Entwurf.json"))
                            .save_file(),
                    };
                    if let Some(path) = pfad {
                        self.datei(art, &path, c)
                    }
                }
                #[cfg(not(windows))]
                {
                    self.pfad = Some((art, String::new()));
                }
            }
        }
    }
    fn datei(&mut self, art: Datei, path: &Path, c: &Context) {
        match art {
            Datei::Protokoll => match crate::ausgabe::protokoll(path, &self.plan, &self.stand) {
                Ok(()) => self.melden(
                    format!("Prüfprotokoll gespeichert · {}", path.display()),
                    false,
                ),
                Err(e) => self.melden(e, true),
            },
            Datei::Liste(alle, csv) => {
                match crate::ausgabe::speichern(path, &self.plan, &self.stand, alle, csv) {
                    Ok(()) => {
                        self.melden(format!("Ausgabe gespeichert · {}", path.display()), false)
                    }
                    Err(e) => self.melden(e, true),
                }
            }
            Datei::Register | Datei::Rueckgabe => match entwurf::rueckgabe(
                path,
                &self.plan,
                &self.stand,
                matches!(art, Datei::Register),
            ) {
                Ok(path) => self.melden(
                    format!("Prüfentwurf lokal gespeichert · {}", path.display()),
                    false,
                ),
                Err(e) => self.melden(e, true),
            },
            Datei::Speichern => match entwurf::speichern(path, &self.plan, &self.stand) {
                Ok(_) => {
                    self.gesichert = self.stand.clone();
                    self.melden("Entwurf lokal gespeichert und wieder eingelesen.", false)
                }
                Err(e) => self.melden(e, true),
            },
            Datei::Entwurf => match entwurf::lokal(path).and_then(|local| match local {
                Some((p, s)) => {
                    self.neuer_stand(p);
                    Ok(s)
                }
                None => entwurf::lesen(path, &self.plan),
            }) {
                Ok(s) => self.laden(s),
                Err(e) => self.melden(e, true),
            },
            Datei::Plan => {
                let (tx, result) = mpsc::channel();
                let stop = Arc::new(AtomicBool::new(false));
                let flag = stop.clone();
                let path = path.to_owned();
                let ctx = c.clone();
                std::thread::spawn(move || {
                    let _ = tx.send(Plan::oeffnen(&path, &flag));
                    ctx.request_repaint();
                });
                self.auftrag = Some(Arbeit { result, stop });
                self.hinweis = None;
            }
        }
    }
    pub fn laden(&mut self, s: Stand) {
        self.flaechenansicht = Default::default();
        self.fundamentansicht = Default::default();
        self.pfahlkopfansicht = Default::default();
        self.anschlussansicht = Default::default();
        self.spannstahlansicht = Default::default();
        self.zugbandansicht = Default::default();
        self.stuetzenansicht = Default::default();
        self.feldansicht = Default::default();
        self.ki = crate::astra::Astra::neu();
        self.stand = s.clone();
        self.gesichert = s;
        self.historie.clear();
        self.wieder.clear();
        self.wahl = self
            .stand
            .markierung
            .clone()
            .or_else(|| startziel(&self.plan));
        if let Some(v) = self.auswahl() {
            self.plan.aktiv = v.geschoss;
        }
        self.weg(
            if !self.stand.flaechen.is_empty() && self.stand.fach.feld.is_none() {
                Seite::Flaechen
            } else if self.stand.fundament.is_some() && self.stand.fach.feld.is_none() {
                Seite::Fundamente
            } else if self.stand.pfahlkopf.is_some() && self.stand.fach.feld.is_none() {
                Seite::Pfahlkopf
            } else if self.stand.spannstahl.is_some() && self.stand.fach.feld.is_none() {
                Seite::Spannstahl
            } else if self.stand.zugband.is_some() && self.stand.fach.feld.is_none() {
                Seite::Zugband
            } else if self.stand.stuetzenkorb.is_some() && self.stand.fach.feld.is_none() {
                Seite::Stuetzen
            } else {
                Seite::Arbeit
            },
        );
        self.melden("Projekt und Entwurf geöffnet.", false)
    }
    fn import(&mut self) {
        if let Some(arbeit) = &self.auftrag {
            let stop = arbeit.stop.load(Ordering::Relaxed);
            let r = match arbeit.result.try_recv() {
                Ok(r) => r,
                Err(mpsc::TryRecvError::Empty) => return,
                Err(_) => Err("Import beendet.".to_owned()),
            };
            self.auftrag = None;
            if stop {
                self.melden(
                    "Import abgebrochen. Der vorherige Stand bleibt geöffnet.",
                    false,
                );
                return;
            }
            match r {
                Ok(p) => {
                    self.neuer_stand(p);
                    self.melden("PLAN-Stand gelesen und Prüfsumme bestätigt.", false)
                }
                Err(e) => self.melden(e, true),
            }
        }
    }
    fn auswahl(&self) -> Option<&crate::plan::Bauteil> {
        self.wahl
            .as_ref()
            .and_then(|key| self.plan.index(key))
            .map(|i| &self.plan.teile[i])
    }
    fn suchstart(&mut self, c: &Context) {
        self.suche.focus = c.memory(|m| m.focused());
        self.suche.offen = true;
        self.suche.neu = true;
        self.suche.treffer = 0;
    }
    fn suchende(&mut self, c: &Context) {
        self.suche.offen = false;
        if let Some(id) = self.suche.focus.take() {
            c.memory_mut(|m| m.request_focus(id));
        }
    }
    fn treffer(&self) -> Vec<(String, Seite, Option<usize>)> {
        let q = self.suche.wort.trim().to_lowercase();
        let mut v = Vec::new();
        let direkt = if q.is_empty() {
            None
        } else {
            self.plan
                .teile
                .iter()
                .position(|t| t.token.eq_ignore_ascii_case(&q))
        };
        if let Some(i) = direkt {
            let e = &self.plan.teile[i];
            v.push((
                format!("{} · {}", e.label(), self.plan.ebenen[e.geschoss]),
                Seite::Modell,
                Some(i),
            ));
        }
        for f in self.stand.fach.alle() {
            let name = format!(
                "{} · {} · Bügelverteilung",
                f.quelle.structure.mark, f.quelle.plan.member_id
            );
            if name.to_lowercase().contains(&q) {
                v.push((
                    name,
                    Seite::Arbeit,
                    self.plan.index(&f.quelle.plan.member_id),
                ))
            }
        }
        for (titel, z) in [
            (BEREICH, Seite::Arbeit),
            (
                "Platten und Wände · Flächenbewehrung · EC2",
                Seite::Flaechen,
            ),
            (
                "Fundamente · Einzelfundament · Sohlpressung · Durchstanzen · EC2",
                Seite::Fundamente,
            ),
            (
                "Pfahlkopfplatte · Pfähle · Gründung · EC2",
                Seite::Pfahlkopf,
            ),
            ("Spannstahl · Anker · Vorspannung · EC2", Seite::Spannstahl),
            (
                "Zugbänder · Knoten · Konsolen · Stabwerk · EC2",
                Seite::Zugband,
            ),
            (
                "Stützen · Stützenkorb · Stützenbewehrung · EC2",
                Seite::Stuetzen,
            ),
            ("Projektstand", Seite::Projekt),
            (
                if self.plan.eigen() {
                    "Grundriss"
                } else {
                    "PLAN-Modell"
                },
                Seite::Modell,
            ),
            ("Verlauf", Seite::Verlauf),
            ("Hilfe", Seite::Hilfe),
        ] {
            if format!("{titel} {}", z.titel()).to_lowercase().contains(&q) {
                v.push((titel.into(), z, None))
            }
        }
        for (i, e) in self.plan.teile.iter().enumerate() {
            if direkt == Some(i) {
                continue;
            }
            let name = format!("{} · {}", e.label(), self.plan.ebenen[e.geschoss]);
            if q.is_empty() || name.to_lowercase().contains(&q) {
                v.push((name, Seite::Modell, Some(i)));
            }
            if v.len() == 10 {
                break;
            }
        }
        v
    }
    fn suche(&mut self, c: &Context) {
        let response = Modal::new(Id::new("Suchdialog")).show(c, |ui| {
            ui.set_width((c.screen_rect().width() - 70.).clamp(240., 500.));
            ui.label(title("Im Projekt suchen", 20.));
            ui.label(txt(
                "Bereich, Kennung oder Objektart · ↑↓ wählen · Eingabe öffnen · Esc zurück",
            ));
            let edit = ui.add_sized(
                [ui.available_width(), 40.],
                TextEdit::singleline(&mut self.suche.wort)
                    .hint_text("z. B. Wand, Projekt oder UZ-04"),
            );
            if self.suche.neu {
                edit.request_focus();
                self.suche.neu = false;
            }
            if edit.changed() {
                self.suche.treffer = 0;
            }
            let hit = self.treffer();
            let n = hit.len().max(1);
            if c.input(|i| i.key_pressed(Key::ArrowDown)) {
                self.suche.treffer = (self.suche.treffer + 1) % n
            }
            if c.input(|i| i.key_pressed(Key::ArrowUp)) {
                self.suche.treffer = (self.suche.treffer + n - 1) % n
            }
            if hit.is_empty() {
                ui.label("Keine Treffer. Verkürze die Eingabe oder suche nach einer Objektart.");
            }
            let mut action = None;
            ScrollArea::vertical()
                .max_height(c.screen_rect().height() - 230.)
                .show(ui, |ui| {
                    for (i, (s, z, idx)) in hit.iter().enumerate() {
                        let sel = i == self.suche.treffer;
                        let a =
                            ui.add_sized([ui.available_width(), 38.], SelectableLabel::new(sel, s));
                        if sel {
                            a.scroll_to_me(None);
                        }
                        if a.clicked() || sel && c.input(|q| q.key_pressed(Key::Enter)) {
                            action = Some((*z, *idx));
                        }
                    }
                });
            if let Some((z, index)) = action {
                if let Some(i) = index {
                    let e = &self.plan.teile[i];
                    self.wahl = Some(e.token.clone());
                    self.plan.aktiv = e.geschoss;
                    self.ansicht.zoom = 1.;
                    self.ansicht.verschiebung = Vec2::ZERO;
                    self.ansicht.liste = false
                }
                if z == Seite::Arbeit && index.is_some() {
                    if let Some(id) = self.wahl.clone() {
                        self.traeger(&id)
                    }
                }
                self.weg(z);
                self.suchende(c)
            }
        });
        if response.should_close() {
            self.suchende(c)
        }
    }
    fn kopf(&mut self, c: &Context) {
        let breite = c.screen_rect().width();
        TopBottomPanel::top("kopf")
            .exact_height(60.)
            .frame(
                Frame::new()
                    .fill(WHITE)
                    .inner_margin(Margin::symmetric(12, 0)),
            )
            .show(c, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.set_height(59.);
                    if self
                        .ui
                        .control(ui, 0, "Navigation wechseln", false)
                        .clicked()
                    {
                        self.menu = self.menu.next(breite, false);
                        if !cfg!(test) && self.capture.is_none() {
                            if let Some(p) = einstellung() {
                                let saved =
                                    std::fs::create_dir_all(p.parent().unwrap()).and_then(|_| {
                                        std::fs::write(&p, serde_json::to_vec(&self.menu)?)
                                    });
                                if saved.is_err() {
                                    self.melden("Menü nur für dieses Fenster geändert.", true)
                                }
                            }
                        }
                    }
                    self.ui
                        .brand(ui, if self.grat { ID } else { ZUSATZ }, self.grat);
                    ui.add_space(if breite > 1050. { 24. } else { 4. });
                    if self
                        .ui
                        .search(ui, ((breite - 850.) * 0.72).clamp(40., 382.))
                        .clicked()
                    {
                        self.suchstart(c)
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .button(if breite < 860. {
                                "Sichern"
                            } else {
                                "Entwurf sichern"
                            })
                            .on_hover_text("Neue Fachdatei schreiben · Strg+S")
                            .clicked()
                        {
                            self.anfordern(Aktion::Oeffnen(Datei::Speichern), c)
                        }
                        ui.menu_button("Öffnen", |ui| {
                            for (s, a) in [
                                ("Neues Projekt", Aktion::Neu),
                                ("PLAN-Datei …", Aktion::Oeffnen(Datei::Plan)),
                                (
                                    "Projekt oder Auftrag öffnen …",
                                    Aktion::Oeffnen(Datei::Entwurf),
                                ),
                                ("Campus Lindenhof · Beispiel", Aktion::Beispiel),
                            ] {
                                if ui.button(s).clicked() {
                                    ui.close_menu();
                                    self.anfordern(a, c)
                                }
                            }
                        });
                        if self.schmal
                            && ui
                                .button(if self.details { "Zurück" } else { "Details" })
                                .clicked()
                        {
                            self.details = !self.details
                        }
                        if breite >= 1060. {
                            let text = if self.plan.eigen() {
                                "Lokales Projekt".to_owned()
                            } else {
                                format!("KIONOV.plan  ·  {}", self.plan.bezug.revision)
                            };
                            if ui
                                .add(
                                    Label::new(RichText::new(text).font(sem(13.)).color(TEAL))
                                        .truncate()
                                        .sense(Sense::click()),
                                )
                                .on_hover_text("Projektstand anzeigen")
                                .clicked()
                            {
                                self.weg(Seite::Projekt)
                            }
                        }
                    });
                });
            });
    }
    fn fuss(&mut self, c: &Context) {
        TopBottomPanel::bottom("status")
            .exact_height(34.)
            .frame(
                Frame::new()
                    .fill(WHITE)
                    .inner_margin(Margin::symmetric(16, 0)),
            )
            .show(c, |ui| {
                ui.horizontal_centered(|ui| {
                    let p = &self.plan;
                    let status = if self.offen() {
                        "Ungesicherter Entwurf"
                    } else if self.gesichert != Self::anfang(p) {
                        "Lokal gesichert"
                    } else {
                        "Unverändert"
                    };
                    let quelle = if p.eigen() {
                        "Lokales Projekt"
                    } else if p.bezug.beispiel {
                        "Beispieldaten"
                    } else {
                        "KPLAN · nur lesen"
                    };
                    ui.label(RichText::new(quelle).font(sem(12.)).color(TEAL));
                    ui.separator();
                    ui.label(if self.offen() {
                        txt(status).color(WARNUNG)
                    } else {
                        txt(status)
                    });
                    ui.separator();
                    ui.add(
                        Label::new(txt(format!(
                            "{}   /   {}   /   {}",
                            p.name,
                            p.bezug.revision,
                            if p.eigen() {
                                self.seite.titel()
                            } else {
                                &p.ebenen[p.aktiv]
                            }
                        )))
                        .truncate(),
                    );
                    if !self.schmal {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(txt("Lokal   ·   Keine Übertragung"));
                        });
                    }
                });
            });
    }
    fn nav(&mut self, c: &Context) {
        let mode = self.menu.actual(c.screen_rect().width(), false);
        if mode == Menu::Aus {
            if c.screen_rect().width() < 980. {
                TopBottomPanel::top("einklappen")
                    .exact_height(46.)
                    .frame(
                        Frame::new()
                            .fill(NAVY)
                            .inner_margin(Margin::symmetric(12, 0)),
                    )
                    .show(c, |ui| {
                        ui.horizontal_centered(|ui| {
                            ui.menu_button(RichText::new("Bereiche").color(INK), |ui| {
                                for (s, z) in [
                                    ("Projektstand", Seite::Projekt),
                                    (
                                        if self.plan.eigen() {
                                            "Grundriss"
                                        } else {
                                            "PLAN-Modell"
                                        },
                                        Seite::Modell,
                                    ),
                                    (BEREICH, Seite::Arbeit),
                                    ("Platten und Wände", Seite::Flaechen),
                                    ("Fundamente", Seite::Fundamente),
                                    ("Pfahlkopfplatten", Seite::Pfahlkopf),
                                    ("Spannglieder", Seite::Spannstahl),
                                    ("Zugbänder", Seite::Zugband),
                                    ("Stützen", Seite::Stuetzen),
                                    ("Verlauf", Seite::Verlauf),
                                    ("Hilfe", Seite::Hilfe),
                                ] {
                                    if ui.selectable_label(z == self.seite, s).clicked() {
                                        self.weg(z);
                                        ui.close_menu()
                                    }
                                }
                            });
                            ui.label(
                                RichText::new(if self.details {
                                    "Auswahl und KI-Agent"
                                } else {
                                    self.seite.titel()
                                })
                                .font(sem(13.))
                                .color(WHITE),
                            );
                        });
                    });
            }
            return;
        }
        let text = mode == Menu::Text;
        SidePanel::left("bereiche")
            .resizable(false)
            .exact_width(mode.width())
            .frame(
                Frame::new()
                    .fill(NAVY)
                    .inner_margin(Margin::symmetric(12, 18)),
            )
            .show(c, |ui| {
                ScrollArea::vertical().id_salt("nav").show(ui, |ui| {
                    let groups: [(&str, &[(Seite, &'static str, &'static str, usize)]); 3] = [
                        (
                            "PROJEKT",
                            &[
                                (Seite::Projekt, "projekt", "Projektstand", 2),
                                (
                                    Seite::Modell,
                                    "modell",
                                    if self.plan.eigen() {
                                        "Grundriss"
                                    } else {
                                        "PLAN-Modell"
                                    },
                                    4,
                                ),
                            ],
                        ),
                        (
                            GRUPPE,
                            &[
                                (Seite::Arbeit, ID, BEREICH, SYMBOL),
                                (Seite::Flaechen, "flaechen", "Platten und Wände", 5),
                                (Seite::Fundamente, "fundamente", "Fundamente", 6),
                                (Seite::Pfahlkopf, "pfahlkopf", "Pfahlkopfplatten", 7),
                                (Seite::Spannstahl, "spannstahl", "Spannglieder", 7),
                                (Seite::Zugband, "zugband", "Zugbänder", 7),
                                (Seite::Stuetzen, "stuetzen", "Stützen", 7),
                            ],
                        ),
                        (
                            "ARBEIT",
                            &[
                                (Seite::Verlauf, "verlauf", "Verlauf", 10),
                                (Seite::Hilfe, "hilfe", "Hilfe", 9),
                            ],
                        ),
                    ];
                    for (group, links) in groups {
                        if text {
                            ui.horizontal(|ui| {
                                ui.add_space(10.);
                                ui.label(
                                    RichText::new(group.to_uppercase())
                                        .font(sem(11.5))
                                        .color(QUIET),
                                );
                            });
                        }
                        for &(z, id, title, icon) in links {
                            if self
                                .ui
                                .destination(
                                    ui,
                                    crate::design::Link { id, title, icon },
                                    z == self.seite,
                                    text,
                                )
                                .clicked()
                            {
                                self.weg(z)
                            }
                        }
                        ui.add_space(19.);
                    }
                });
            });
    }
    fn seitenleiste(&mut self, ui: &mut Ui) {
        ui.set_width(ui.available_width());
        ui.label(RichText::new("AUSWAHL").font(sem(11.5)).color(SUB));
        let feld_aktiv = self.stand.fach.formular.is_none()
            && self.stand.fach.feld.is_some()
            && self.seite == Seite::Arbeit;
        if feld_aktiv {
            let f = self.stand.fach.feld.as_ref().unwrap();
            let q = &f.quelle;
            ui.label(title(&format!("Bügel {}", q.structure.mark), 19.));
            ui.label(txt(QUELLE));
            textzeile(ui, "Bezug", &q.plan.member_id);
            if let Some(l) = self.plan.lage(f) {
                ui.label(txt(&l.text()));
            }
            textzeile(
                ui,
                if q.manuell() {
                    "Lokale Vorgabe"
                } else {
                    "STRUCT"
                },
                &q.structure.design_revision,
            );
            textzeile(
                ui,
                "Vorgabe",
                if f.freigegeben() {
                    if q.fixture_only {
                        "Testfreigabe"
                    } else {
                        "Freigabe referenziert"
                    }
                } else {
                    "Freigabe offen"
                },
            );
            textzeile(
                ui,
                "Feld",
                &format!("{}–{} mm", f.eingabe.start, f.eingabe.end),
            );
        } else if let Some(v) = self.auswahl() {
            ui.label(title(&v.art, 20.));
            ui.label(txt(&v.token));
            textzeile(ui, "Ebene", &self.plan.ebenen[v.geschoss]);
            if let Some((_, e)) = self.plan.niveau(&v.token) {
                ui.label(txt(&e.info()));
            }
            if v.laenge() > 0. && v.art != "Decke" {
                textzeile(ui, "Länge", &format!("{} m", zahl(v.laenge(), 3)));
            }
            if v.dicke > 0. {
                textzeile(
                    ui,
                    "Breite / Dicke",
                    &format!("{} mm", zahl(1000. * v.dicke, 0)),
                );
            }
            if v.hoehe > 0. {
                textzeile(ui, "Höhe", &format!("{} m", zahl(v.hoehe, 2)));
            }
            if let Some(host) = &v.bezug {
                textzeile(ui, "Wand", host)
            }
        } else {
            ui.label(title("Projekt", 19.));
            ui.label(&self.plan.name);
        }
        textzeile(
            ui,
            "Quelle",
            &if self.plan.eigen() {
                "Eigene Geometrie".into()
            } else {
                format!("PLAN · {}", self.plan.bezug.revision)
            },
        );
        ui.add_space(6.);
        ui.separator();
        ui.add_space(7.);
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(21., 21.), Sense::hover());
            for (at, radius) in [
                (r.center() + vec2(-2., 2.), 8.),
                (r.right_top() + vec2(-4., 4.), 3.8),
            ] {
                for i in 0..4 {
                    let a = Vec2::angled(std::f32::consts::FRAC_PI_2 * i as f32);
                    let b = a.rot90();
                    ui.painter().add(Shape::convex_polygon(
                        vec![
                            at,
                            at + radius * a,
                            at + (a + b) * radius * 0.26,
                            at + radius * b,
                        ],
                        TEAL,
                        Stroke::NONE,
                    ));
                }
            }
            ui.label(title("KI-Agent", 19.));
            ui.label(txt("Lokale Regeln"));
        });
        let frage = if feld_aktiv {
            AUFTRAG
        } else {
            if self.plan.eigen() {
                "Wie bearbeite ich eigene Träger?"
            } else {
                "Welche Daten aus PLAN kann ich hier verwenden?"
            }
        };
        Frame::new()
            .fill(PAPER)
            .corner_radius(10)
            .inner_margin(12)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(bold(frage, 13.));
            });
        let hint = if feld_aktiv {
            self.empfehlung()
        } else {
            if self.plan.eigen() {
                "Projektangaben und Träger werden lokal gespeichert. Wähle einen Träger für die Verlegung.".into()
            } else {
                fach::pruefe(&self.plan)
            }
        };
        ui.add_space(3.);
        ui.label(&hint);
        ui.add_space(4.);
        if primary(
            ui,
            if feld_aktiv {
                AKTION
            } else {
                "Prüfhinweis vormerken"
            },
        )
        .clicked()
        {
            if feld_aktiv {
                self.astra()
            } else {
                let alt = self.stand.clone();
                self.stand.vorschlag = Some(hint);
                self.stand.markierung = self.wahl.clone();
                self.merke(alt, "Astra · Modellhinweis");
            }
        }
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(!self.historie.is_empty(), Button::new("Rückgängig"))
                .on_hover_text("Letzten Schritt rückgängig machen")
                .clicked()
            {
                self.rueck(false)
            }
            if ui
                .add_enabled(!self.wieder.is_empty(), Button::new("Wiederholen"))
                .clicked()
            {
                self.rueck(true)
            }
        });
        if let Some(t) = &self.stand.vorschlag {
            ui.label(RichText::new("Im Entwurf").font(sem(13.)).color(GUT));
            ui.label(txt(t));
        }
        if feld_aktiv {
            let f = self.stand.fach.feld.as_ref().unwrap();
            if let Some(v) = self
                .ki
                .zeigen(ui, f, self.feldansicht.fokus(f), &self.stand.blatt)
            {
                let alt = self.stand.clone();
                self.stand.fach.feld.as_mut().unwrap().eingabe = v;
                self.feldansicht = Default::default();
                self.stand.vorschlag = None;
                self.merke(alt, "KI · Vorschau")
            }
        }
        ui.separator();
        ui.add_space(3.);
        ui.label(bold("Eigene Notiz", 14.));
        let alt = self.stand.clone();
        let resp = ui.add(
            TextEdit::multiline(&mut self.stand.notiz)
                .desired_width(f32::INFINITY)
                .desired_rows(3)
                .char_limit(12000)
                .hint_text("Was soll als Nächstes geprüft werden?"),
        );
        if resp.changed() {
            if !self
                .historie
                .last()
                .is_some_and(|s| s.titel == "Notiz" && self.gesichert != alt)
            {
                self.merke(alt, "Notiz");
            } else {
                self.wieder.clear()
            }
        }
        if self.schmal && ui.button("Zur Arbeitsfläche").clicked() {
            self.details = false;
        }
    }
    fn auswertung(&mut self, ui: &mut Ui) {
        if let Some(i) = crate::auswertung::zeigen(ui, &self.plan) {
            self.plan.aktiv = i;
            self.ansicht = Ansicht::neu();
            self.wahl = self
                .plan
                .teile
                .iter()
                .find(|t| t.geschoss == i)
                .map(|t| t.token.clone());
            self.weg(Seite::Modell);
        }
    }
    fn inhalt(&mut self, ui: &mut Ui, c: &Context) {
        let seite = self.seite;
        ui.label(txt(format!(
            "{}    /    {}",
            self.plan.name,
            if self.plan.eigen() {
                "Lokales Projekt"
            } else if self.plan.bezug.beispiel {
                "Beispielprojekt"
            } else {
                "KIONOV.plan"
            }
        )));
        let headline = if self.plan.eigen() && seite == Seite::Modell {
            "Träger im Grundriss"
        } else if seite == Seite::Arbeit && !self.plan.bezug.beispiel {
            BEREICH
        } else {
            seite.titel()
        };
        let aktuell = if seite == Seite::Arbeit {
            self.stand
                .fach
                .feld
                .as_ref()
                .map(|f| format!("Bewehrung {}", f.quelle.plan.member_id))
        } else {
            None
        };
        ui.label(title(
            aktuell.as_deref().unwrap_or(headline),
            if self.schmal { 24. } else { 29. },
        ));
        ui.add_space(10.);
        card().show(ui,|ui|{
            ui.set_width(ui.available_width());
            if seite==Seite::Arbeit&&self.projektleiste(ui,c){return}
            match seite{
                Seite::Fundamente|Seite::Flaechen|Seite::Stuetzen|Seite::Pfahlkopf|Seite::Spannstahl|Seite::Zugband=>{
                    let alt=self.stand.clone();
                    let titel=match seite{
                        Seite::Fundamente=>{self.fundamentansicht.zeigen(ui,&self.plan,&mut self.stand.fundament);"Fundamentbewehrung"}
                        Seite::Flaechen=>{self.anschlussansicht.zeigen(ui,&self.plan,&self.stand.flaechen,&mut self.stand.plattenanschluesse);self.flaechenansicht.zeigen(ui,&self.plan,&mut self.stand.flaechen);"Flächenbewehrung"}
                        Seite::Pfahlkopf=>{self.pfahlkopfansicht.zeigen(ui,&self.plan,&mut self.stand.pfahlkopf);"Pfahlkopfbewehrung"}
                        Seite::Spannstahl=>{self.spannstahlansicht.zeigen(ui,&self.plan,&mut self.stand.spannstahl);"Spannstahlbewehrung"}
                        Seite::Zugband=>{self.zugbandansicht.zeigen(ui,&self.plan,&mut self.stand.zugband);"Zugbandbewehrung"}
                        Seite::Stuetzen=>{self.stuetzenansicht.zeigen(ui,&self.plan,&mut self.stand.stuetzenkorb);"Stützenbewehrung"}
                        _=>unreachable!()
                    };
                    if self.stand!=alt {
                        self.stand.vorschlag=None;
                        if !(ui.input(|i|i.pointer.any_down())&&self.historie.last().is_some_and(|s|s.titel==titel)&&self.gesichert!=alt){
                            self.merke(alt,titel)
                        }else{self.wieder.clear()}
                    }
                }
                Seite::Arbeit if self.stand.fach.feld.is_some()=>{
                    let alt=self.stand.clone();
                    if self.feldansicht.zeigen(ui,self.stand.fach.feld.as_mut().unwrap(),&self.plan){
                        self.anfordern(Aktion::Oeffnen(Datei::Rueckgabe),c)
                    }
                    if self.stand!=alt{
                        self.stand.vorschlag=None;
                        if !(ui.input(|i|i.pointer.any_down())&&self.historie.last().is_some_and(|s|s.titel=="Fachwerte")&&self.gesichert!=alt){
                           self.merke(alt,"Fachwerte")
                        }else{self.wieder.clear()}
                    }
                    ui.add_space(6.);ui.label(txt(GRENZE));
                }
                Seite::Arbeit if self.plan.eigen()=>{ui.label("Lege den ersten Träger an. Die Eingaben lassen sich auch unvollständig sichern.");}
                Seite::Arbeit=>{
                    if ui.button("PLAN-/STRUCT-Auftrag öffnen …").clicked(){self.anfordern(Aktion::Oeffnen(Datei::Entwurf),c)}
                    band(ui,"Daten aus dem geöffneten PLAN-Modell");
                    werte(ui,&[("Geschosse",self.plan.ebenen.len().to_string()),("Zeichenobjekte",self.plan.teile.len().to_string()),("Wände",self.plan.anzahl("Wand").to_string()),("Fenster",self.plan.anzahl("Fenster").to_string())]);
                    self.auswertung(ui);
                    ui.label(fach::pruefe(&self.plan));ui.label(txt(GRENZE));ui.add_space(8.);
                    ui.label(txt("Die Beispielrechnung bleibt getrennt. Die Planansicht zeigt die tatsächlich gelesenen Zeichenobjekte."));
                    if ui.button("Im Modell nachsehen").clicked(){self.weg(Seite::Modell)}
                    if let Some(s)=&self.stand.vorschlag{band(ui,"Arbeitsauftrag");ui.label(s);}
                    if !self.stand.notiz.is_empty(){band(ui,"Eigene Notiz");ui.label(&self.stand.notiz);}
                }
                Seite::Modell=>{
                    if !self.plan.bezug.beispiel&&self.wahl.is_some()&&ui.button("Auswahl in der Bewehrung öffnen").clicked(){
                        let id=self.wahl.clone().unwrap();
                        let vorhanden=self.stand.fach.alle().any(|f|f.quelle.plan.member_id==id);
                        self.weg(Seite::Arbeit);
                        if vorhanden{self.traeger(&id)}else{self.neuer_traeger()}
                    }
                    self.ansicht.zeichnen(ui,&mut self.plan,&mut self.wahl)
                },
                Seite::Projekt=>{
                    ui.label(title(&self.plan.name,21.));
                    let p=&self.plan;
                    for (n,v) in [("Quelle",if p.eigen(){"Manuell erfasst"}else if p.bezug.beispiel{"Katalogbeispiel"}else{"KIONOV.plan · Format 2"}),("Projektkennung",p.bezug.projekt_id.as_str()),("Revision",p.bezug.revision.as_str())]{textzeile(ui,n,v);}
                    if !p.eigen(){ui.label(txt("Prüfwert des Stands"));ui.add(Label::new(RichText::new(&p.bezug.digest).monospace().size(12.)).wrap());}
                    ui.add_space(8.);
                    ui.horizontal_wrapped(|ui|{
                       if ui.button("Neues Projekt").clicked(){self.anfordern(Aktion::Neu,c)}
                       if ui.button("PLAN-Datei öffnen").clicked(){self.anfordern(Aktion::Oeffnen(Datei::Plan),c)}
                       if ui.button("Entwurf laden").clicked(){self.anfordern(Aktion::Oeffnen(Datei::Entwurf),c)}
                       if ui.button("Beispiel öffnen").clicked(){self.anfordern(Aktion::Beispiel,c)}
                    });
                    if self.plan.eigen(){ui.label(format!("{} lokale Träger",self.plan.teile.len()));}else if !self.plan.bezug.beispiel{self.auswertung(ui);}
                    if self.plan.eigen(){
                        ui.label("Die Träger wurden in REBAR erfasst. Unter Ausgabe kannst du Verlegepläne und Positionslisten für die Auswahl oder alle Träger speichern.");
                    }else{
                    band(ui,"Übernahme und Rückgabe");ui.label(DATEN);
                    ui.label(RUECKGABE);
                    ui.label(txt("Die erste Version liest die Zeichenobjekte der Geschosse. Sie ändert keine PLAN-Datei. Übergaben an andere Systeme bleiben Entwürfe."));}
                }
                Seite::Verlauf=>{
                    ui.label("Die letzten 80 lokalen Änderungen bleiben bis zum Projektwechsel oder Schließen verfügbar.");
                    if self.historie.is_empty(){ui.label(txt("Bisher gibt es keine Änderungen im Verlauf."));}
                    for (i,s) in self.historie.iter().enumerate().rev(){ui.separator();ui.label(format!("{:02}    {}",i+1,s.titel));}
                    if ui.button("Zurück zur Arbeit").clicked(){self.weg(Seite::Arbeit)}
                }
                Seite::Hilfe=>{
                    ui.label(title(NAME,20.));ui.label(KURZ);band(ui,"Bedienung");
                    for a in ["Strg+K öffnet die Suche. Wähle mit den Pfeiltasten und bestätige mit Eingabe. Esc führt zurück.","Strg+O öffnet eine .kplan-Datei. Du kannst sie auch auf das Fenster ziehen. Zum Laden eines Fachentwurfs zuerst denselben PLAN-Stand öffnen.","Strg+S sichert eine neue .json-Datei. Vorhandene Dateien bleiben unverändert. Strg+Z nimmt einen Arbeitsschritt zurück, Strg+Y wiederholt ihn.","Die Lupe und das Menü sind auch bei schmalen Fenstern erreichbar. Details zeigt Auswahl und Astra. F1 öffnet die Hilfe."]{ui.label(a);}
                    band(ui,"Entwicklungsstand");ui.label(GRENZE);ui.label("Der lokale Vorschlag dient dem Test der Bedienung. Es gibt keinen externen KI-Aufruf, keine automatische Freigabe und keinen Versand.");
                    if ui.button("Zurück").clicked(){self.weg(self.letzte)}
                }
            }
        });
        if self.schmal {
            ui.add_space(10.);
            if primary(ui, "Auswahl und KI-Agent anzeigen").clicked() {
                self.details = true
            }
        }
    }
    fn zeichnen(&mut self, c: &Context) {
        self.import();
        self.schmal = c.screen_rect().width() < 1090.;
        if c.input(|i| i.viewport().close_requested()) && !self.exit_ok && self.offen() {
            c.send_viewport_cmd(ViewportCommand::CancelClose);
            self.bestaetigung = Some(Aktion::Schliessen);
        }
        let block = self.suche.offen
            || self.pfad.is_some()
            || self.bestaetigung.is_some()
            || self.auftrag.is_some();
        if !block {
            let command = |k| c.input_mut(|i| i.consume_key(Modifiers::COMMAND, k));
            if command(Key::K) {
                self.suchstart(c)
            }
            if command(Key::O) {
                self.anfordern(Aktion::Oeffnen(Datei::Plan), c)
            }
            if command(Key::S) {
                self.anfordern(Aktion::Oeffnen(Datei::Speichern), c)
            }
            if !c.wants_keyboard_input() {
                if command(Key::Z) {
                    self.rueck(false)
                }
                if command(Key::Y) {
                    self.rueck(true)
                }
            }
            if c.input(|i| i.key_pressed(Key::F1)) {
                self.weg(Seite::Hilfe)
            }
            if c.input(|i| i.key_pressed(Key::Escape)) {
                if self.details {
                    self.details = false
                } else if self.hinweis.is_some() {
                    self.hinweis = None
                } else {
                    self.weg(self.letzte)
                }
            }
            if let Some(p) = c.input(|i| i.raw.dropped_files.first().and_then(|f| f.path.clone())) {
                self.anfordern(Aktion::Pfad(p), c)
            }
        }
        self.kopf(c);
        self.fuss(c);
        self.nav(c);
        if !self.schmal {
            self.details = false;
            SidePanel::right("auswahl")
                .resizable(false)
                .exact_width((c.screen_rect().width() * 0.247).clamp(340., 430.))
                .frame(
                    Frame::new()
                        .fill(WHITE)
                        .inner_margin(Margin::symmetric(20, 21)),
                )
                .show(c, |ui| {
                    ScrollArea::vertical()
                        .id_salt(("details", self.seite as u8))
                        .auto_shrink([false, false])
                        .show(ui, |ui| self.seitenleiste(ui));
                });
        }
        CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(PAPER)
                    .inner_margin(if self.schmal { 12 } else { 22 }),
            )
            .show(c, |ui| {
                if let Some((text, err)) = self.hinweis.clone() {
                    ui.horizontal_wrapped(|ui| {
                        if ui
                            .small_button("×")
                            .on_hover_text("Hinweis schließen")
                            .clicked()
                        {
                            self.hinweis = None;
                        }
                        ui.label(
                            RichText::new(text)
                                .size(13.)
                                .color(if err { RED } else { GUT }),
                        );
                    });
                }
                ScrollArea::vertical()
                    .id_salt(("arbeitsflaeche", self.seite as u8, self.details))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if self.details {
                            self.seitenleiste(ui)
                        } else {
                            self.inhalt(ui, c)
                        }
                    });
            });
        if self.suche.offen {
            self.suche(c)
        }
        if let Some(a) = self.bestaetigung.clone() {
            let ask=Modal::new(Id::new("schutz")).show(c,|ui|{
                ui.set_width(380.);ui.label(title("Ungesicherte Änderungen",20.));ui.label("Der aktuelle Entwurf enthält Änderungen. Wenn du fortfährst, gehen sie verloren.");
                ui.horizontal(|ui|{
                    if ui.button("Zurück").clicked(){self.bestaetigung=None;}
                    if ui.button("Änderungen verwerfen").clicked(){self.bestaetigung=None;self.start(a,c)}
                });
            });
            if ask.should_close() {
                self.bestaetigung = None;
            }
        }
        if let Some(job) = &self.auftrag {
            Modal::new(Id::new("laden")).show(c, |ui| {
                ui.label("PLAN-Stand wird gelesen und geprüft …");
                if ui.button("Abbrechen").clicked() || c.input(|i| i.key_pressed(Key::Escape)) {
                    job.stop.store(true, Ordering::Relaxed)
                }
            });
        }
        if let Some((art, pfad)) = &mut self.pfad {
            let art = *art;
            let response = Modal::new(Id::new("pfad")).show(c, |ui| {
                ui.set_width(460.);
                ui.label(match art {
                    Datei::Protokoll => "Neuer Dateiname für das Prüfprotokoll (.html)",
                    Datei::Liste(_, csv) => {
                        if csv {
                            "Neuer Dateiname (.csv)"
                        } else {
                            "Neuer Dateiname (.html)"
                        }
                    }
                    Datei::Register | Datei::Rueckgabe => "Zielordner für den PLAN-Prüfentwurf",
                    Datei::Plan => "Pfad zur .kplan-Datei",
                    Datei::Entwurf => "Pfad zur Entwurfsdatei",
                    Datei::Speichern => "Neuer Dateiname (.json)",
                });
                ui.text_edit_singleline(pfad);
                if ui.button("Bestätigen").clicked() {
                    Some(Some(PathBuf::from(pfad.trim())))
                } else if ui.button("Abbrechen").clicked() {
                    Some(None)
                } else {
                    None
                }
            });
            if response.should_close() {
                self.pfad = None
            } else if let Some(path) = response.inner {
                self.pfad = None;
                if let Some(p) = path {
                    self.datei(art, &p, c)
                }
            }
        }
    }
    fn capture(&mut self, c: &Context) {
        let Some(path) = self.capture.as_ref() else {
            return;
        };
        self.frame += 1;
        if self.frame == 5 {
            c.send_viewport_cmd(ViewportCommand::Screenshot(Default::default()))
        }
        if let Some(image) = c.input(|i| {
            i.events.iter().find_map(|e| {
                if let Event::Screenshot { image, .. } = e {
                    Some(image.clone())
                } else {
                    None
                }
            })
        }) {
            let bytes = image
                .pixels
                .iter()
                .flat_map(|x| x.to_array())
                .collect::<Vec<_>>();
            let mut f = std::fs::OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(path)
                .expect("Neuer Ausgabepfad für die Sichtprobe");
            image::ImageEncoder::write_image(
                image::codecs::png::PngEncoder::new(&mut f),
                &bytes,
                image.width() as u32,
                image.height() as u32,
                image::ExtendedColorType::Rgba8,
            )
            .expect("Sichtprobe schreiben");
            self.exit_ok = true;
            self.capture = None;
            c.send_viewport_cmd(ViewportCommand::Close);
        } else if self.frame > 400 {
            panic!("Keine Antwort auf den Bildabruf")
        }
        c.request_repaint();
    }
}
impl eframe::App for App {
    fn update(&mut self, c: &Context, _: &mut eframe::Frame) {
        self.zeichnen(c);
        self.capture(c)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn test_frame(ctx: &Context, app: &mut App, w: f32, h: f32, events: Vec<Event>) -> usize {
        let frame = ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(w, h))),
                events,
                ..Default::default()
            },
            |c| {
                app.zeichnen(c);
                let r = c.used_rect();
                assert!(
                    r.is_finite() && r.left() >= -2. && r.right() <= w + 2.,
                    "Ungültiges Layout bei {w} auf {} bei {:?}",
                    app.seite.titel(),
                    r
                );
            },
        );
        frame.shapes.len()
    }
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/module/ansicht3d/tests/hilfen/auswahl.rs"
    ));

    #[test]
    fn plan_3d_bauteil_ins_richtige_geschoss_und_zurueck() {
        let c = Context::default();
        let mut app = App::neu(&c, Plan::beispiel(), false, None);
        let offen = app.offen();
        app.plan_3d();
        assert!(app.ansicht.raum && !app.ansicht.liste);
        for (w, h) in [(1440., 900.), (1280., 720.), (720., 620.)] {
            for _ in 0..2 {
                test_frame(&c, &mut app, w, h, vec![]);
            }
            let a = app
                .ansicht
                .fenster
                .ansicht()
                .expect("3D-Ansicht im Modellbereich");
            let (pos, token) = sichtbares_bauteil(a, app.wahl.as_deref());
            let ziel = app
                .plan
                .teile
                .iter()
                .find(|t| t.token == token)
                .unwrap()
                .geschoss;
            for pressed in [true, false] {
                let events = vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    },
                ];
                test_frame(&c, &mut app, w, h, events);
            }
            assert_eq!(app.wahl.as_ref(), Some(&token));
            assert_eq!(app.plan.aktiv, ziel);
            app.ansicht.raum = false;
            test_frame(&c, &mut app, w, h, vec![]);
            assert_eq!(app.wahl.as_ref(), Some(&token));
            app.plan_3d();
            test_frame(&c, &mut app, w, h, vec![]);
            let a = app.ansicht.fenster.ansicht().unwrap();
            assert_eq!(a.viewer.gruppe.as_ref(), Some(&token));
        }
        assert_eq!(app.offen(), offen);
        app.plan.bezug.digest.push('0');
        test_frame(&c, &mut app, 1280., 720., vec![]);
        assert!(app.ansicht.fenster.ansicht().is_none());
    }

    #[test]
    fn fenster_und_navigation() {
        for (w, h) in [(1440., 900.), (1280., 720.), (980., 680.), (720., 620.)] {
            let c = Context::default();
            let mut app = App::neu(&c, Plan::beispiel(), false, None);
            for z in [
                Seite::Arbeit,
                Seite::Flaechen,
                Seite::Fundamente,
                Seite::Pfahlkopf,
                Seite::Spannstahl,
                Seite::Zugband,
                Seite::Stuetzen,
                Seite::Projekt,
                Seite::Modell,
                Seite::Verlauf,
                Seite::Hilfe,
            ] {
                app.weg(z);
                assert!(test_frame(&c, &mut app, w, h, vec![]) > 10);
                test_frame(&c, &mut app, w, h, vec![]);
            }
            app.menu = Menu::Symbole;
            app.details = true;
            test_frame(&c, &mut app, w, h, vec![]);
        }
    }
    #[test]
    fn suche_und_rueckweg() {
        let c = Context::default();
        let mut app = App::neu(&c, Plan::beispiel(), false, None);
        app.suchstart(&c);
        app.suche.wort = "fehlt-vollstaendig".into();
        assert!(app.treffer().is_empty());
        app.suche.wort = "Sohlpressung".into();
        assert_eq!(app.treffer()[0].1, Seite::Fundamente);
        app.suche.wort = "Stützenkorb".into();
        assert_eq!(app.treffer()[0].1, Seite::Stuetzen);
        app.suche.wort = " UZ-04 ".into();
        assert_eq!(app.treffer()[0].2, app.plan.index("UZ-04"));
        let key = |key| Event::Key {
            key,
            physical_key: Some(key),
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        test_frame(&c, &mut app, 1280., 720., vec![]);
        test_frame(&c, &mut app, 1280., 720., vec![key(Key::Enter)]);
        assert_eq!(app.seite, Seite::Modell);
        assert_eq!(app.wahl.as_deref(), Some("UZ-04"));
        app.suchstart(&c);
        test_frame(&c, &mut app, 1280., 720., vec![]);
        test_frame(&c, &mut app, 1280., 720., vec![key(Key::Escape)]);
        assert!(!app.suche.offen);
    }
    #[test]
    fn projektansicht_ohne_beispieldaten() {
        let c = Context::default();
        let mut p = Plan::beispiel();
        p.bezug.beispiel = false;
        p.name = "Neuer Stand".into();
        p.bezug.revision = "Revision 42".into();
        p.teile.clear();
        let mut app = App::neu(&c, p, false, None);
        assert_eq!(app.seite, Seite::Modell);
        for z in [Seite::Projekt, Seite::Arbeit, Seite::Modell] {
            app.weg(z);
            test_frame(&c, &mut app, 1280., 720., vec![]);
        }
        app.astra();
        assert!(app.stand.markierung.is_none());
        assert_eq!(
            app.stand.vorschlag.as_deref(),
            Some(fach::pruefe(&app.plan).as_str())
        );
    }
    #[test]
    fn astra_und_aufgabenschutz() {
        let c = Context::default();
        let mut app = App::neu(&c, Plan::beispiel(), true, None);
        app.stand.notiz = "Eigene Notiz".into();
        let alt = app.stand.clone();
        app.astra();
        let neu = app.stand.clone();
        assert_ne!(alt, neu);
        assert!(app.offen());
        app.anfordern(Aktion::Beispiel, &c);
        assert!(app.bestaetigung.is_some());
        app.rueck(false);
        assert_eq!(app.stand, alt);
        app.rueck(true);
        assert_eq!(app.stand, neu);
    }
}

impl App {
    fn traeger(&mut self, id: &str) {
        if self.stand.fach.formular.is_some() {
            self.melden("Trägereingabe erst abschließen.", true);
            return;
        }
        let alt = self.stand.clone();
        self.stand.fach.waehlen(id);
        self.wahl = Some(id.into());
        self.stand.markierung = self.wahl.clone();
        self.stand.vorschlag = None;
        self.ki = crate::astra::Astra::neu();
        self.feldansicht = Default::default();
        self.merke(alt, "Träger wechseln");
    }
    fn neuer_traeger(&mut self) {
        if self.stand.fach.formular.is_some() {
            return;
        }
        let alt = self.stand.clone();
        let form = if self.plan.eigen() {
            Default::default()
        } else {
            match crate::projekt::Formular::aus_plan(
                &self.plan,
                self.wahl.as_deref().unwrap_or_default(),
            ) {
                Ok(f) => f,
                Err(e) => {
                    self.melden(e, true);
                    return;
                }
            }
        };
        self.stand.fach.formular = Some(form);
        self.merke(alt, "Träger anlegen")
    }
    fn fertig(&mut self) -> Result<(), String> {
        let form = self.stand.fach.formular.as_ref().unwrap();
        let f = form.bauen(&self.plan)?;
        let id = f.quelle.plan.member_id.clone();
        if let Some(alt) = &form.ersetzt {
            let old = self.stand.fach.feld.as_mut().ok_or("Träger fehlt.")?;
            if !old.quelle.manuell() || alt != &id || old.quelle.plan.member_id != id {
                return Err("Quellträger kann nicht ersetzt werden.".into());
            }
            let mut neu = f;
            let basis = &old.quelle.structure.initial;
            if !old.quelle.structure.supports_mm.is_empty()
                && neu.quelle.structure.supports_mm == old.quelle.structure.supports_mm
                && neu.layout(basis).is_err()
            {
                return Err("Die neue Geometrie passt nicht zu den gesperrten Auflagern. Auflager und Ausgangsform prüfen.".into());
            }
            // Die Ausgangsform der gesperrten Auflager bleibt erhalten.
            if neu.quelle.structure.supports_mm == old.quelle.structure.supports_mm
                && neu.layout(basis).is_ok()
            {
                neu.quelle.structure.initial = basis.clone();
                if neu.layout(&neu.entwurf).is_err() {
                    return Err("Geänderte Abmessungen mit Auflagern nicht vereinbar.".into());
                }
            }
            // Unvollständige Stabzuordnungen bleiben lokal korrigierbar.
            if neu.lauf == old.lauf && neu.entwurf == old.entwurf {
                neu.wahl = old.wahl.clone();
            }
            neu.einbau = old.einbau.clone();
            neu.laengs = old.laengs.clone();
            if neu.lauf != old.lauf {
                if let Some(l) = &mut neu.laengs {
                    l.bestaetigung.clear()
                }
            }
            *old = neu;
        } else {
            self.stand.fach.hinzufuegen(f)?
        }
        self.stand.fach.formular = None;
        self.stand.markierung = Some(id.clone());
        self.wahl = Some(id);
        self.stand.vorschlag = None;
        self.feldansicht = Default::default();
        self.ki = crate::astra::Astra::neu();
        Ok(())
    }
    fn projektleiste(&mut self, ui: &mut Ui, c: &Context) -> bool {
        if self.plan.eigen() {
            let alt = self.stand.clone();
            ui.horizontal_wrapped(|ui| {
                ui.label("Projekt");
                ui.add(
                    TextEdit::singleline(&mut self.stand.name)
                        .hint_text("Projektname")
                        .char_limit(120),
                );
            });
            if alt.name != self.stand.name {
                self.merke(alt, "Projektname")
            }
        }
        ui.collapsing(
            "Planblatt · Deutschland / Österreich und Prüfvorgaben",
            |ui| {
                let alt = self.stand.clone();
                self.stand.blatt.ui(ui, self.stand.fach.feld.as_ref());
                self.merke(alt, "Planblatt")
            },
        );
        if !self.plan.koerper.is_empty()
            && self.stand.fach.formular.is_none()
            && self.stand.fach.feld.is_some()
        {
            ui.collapsing("PLAN · Sonderwände und Schichtdecken prüfen", |ui| {
                let alt = self.stand.clone();
                crate::kollision::dialog(ui, &self.plan, self.stand.fach.feld.as_mut().unwrap());
                self.merke(alt, "Geometrieabgleich");
            });
        }
        if self.stand.fach.formular.is_none() && self.stand.fach.feld.is_some() {
            let alt = self.stand.clone();
            crate::schnittkraft::ui(ui, self.stand.fach.feld.as_mut().unwrap());
            self.merke(alt, "Schnittgrößenauswahl");
            ui.collapsing(
                "EC2 · Querschnitt, Kombinationen und Gebrauchstauglichkeit",
                |ui| {
                    let alt = self.stand.clone();
                    let bl = &mut self.stand.blatt;
                    let f = self.stand.fach.feld.as_ref().unwrap();
                    if !matches!(bl.land.as_str(), "AT" | "DE") {
                        ui.label("Im Planblatt Deutschland oder Österreich wählen.");
                        return;
                    }
                    let mut profil = bl.profil(f);
                    let mut e = profil.ec2.get(&bl.land).cloned().unwrap_or_default();
                    let vorher = e.clone();
                    e.ui(ui, bl, f);
                    if e != vorher {
                        profil.ec2.insert(bl.land.clone(), e);
                        bl.profile.insert(crate::norm::schluessel(f), profil);
                    }
                    self.merke(alt, "EC2-Eingaben");
                },
            );
            ui.collapsing(
                "Längsbewehrung · Bemessung, Verankerung und Stöße",
                |ui| {
                    let alt = self.stand.clone();
                    crate::laengs::ui(self.stand.fach.feld.as_mut().unwrap(), ui);
                    self.merke(alt, "Längsbewehrung");
                },
            );
        }
        if let Some(f) = &self.stand.fach.feld {
            if let Ok(z) = f.layout(&f.eingabe) {
                if let Some(e) = f.schlussfehler(&f.eingabe, &z) {
                    ui.colored_label(RED, e);
                }
                let mut bericht = self.stand.blatt.bericht(f, &f.eingabe, &z);
                if let Some(raum) = self.feldansicht.abstand(&self.plan, f, &z, false) {
                    raum.ergaenzen(&mut bericht);
                }
                if let Some(fehler) = bericht.fehler.first() {
                    ui.colored_label(RED, fehler);
                }
                ui.collapsing(
                    format!("Prüfprotokoll · Vorschau · {}", bericht.status()),
                    |ui| {
                        ui.label(self.stand.blatt.bezug());
                        for zeile in bericht.zeilen() {
                            ui.label(zeile);
                        }
                    },
                );
            }
        }
        if self.stand.fach.formular.is_some() {
            let alt = self.stand.clone();
            let aktion = self
                .stand
                .fach
                .formular
                .as_mut()
                .unwrap()
                .zeigen(ui, &self.plan);
            match aktion {
                Some(true) => match self.fertig() {
                    Ok(()) => self.melden("Lokaler Träger übernommen. Keine Freigabe.", false),
                    Err(e) => self.melden(e, true),
                },
                Some(false) => {
                    self.stand.fach.formular = None;
                    self.hinweis = None
                }
                None => {}
            }
            self.merke(
                alt,
                if aktion.is_some() {
                    "Trägereingabe abschließen"
                } else {
                    "Trägereingabe"
                },
            );
            return true;
        }
        let mut wechsel = None;
        let mut ausgabe = None;
        let mut bearbeiten = false;
        let mut entfernen = false;
        let mut binden = false;
        ui.horizontal_wrapped(|ui| {
            if self.plan.eigen()
                && self.stand.fach.feld.is_none()
                && self.stand.flaechen.is_empty()
                && self.stand.fundament.is_none()
                && self.stand.pfahlkopf.is_none()
                && self.stand.spannstahl.is_none()
                && self.stand.zugband.is_none()
                && self.stand.stuetzenkorb.is_none()
            {
                if ui.button("Projekt öffnen …").clicked() {
                    self.anfordern(Aktion::Oeffnen(Datei::Entwurf), c)
                }
                if ui.button("PLAN öffnen …").clicked() {
                    self.anfordern(Aktion::Oeffnen(Datei::Plan), c)
                }
            }
            if !self.plan.bezug.beispiel
                && ui
                    .button(if self.plan.eigen() {
                        "+ Träger"
                    } else {
                        "PLAN-Linie ergänzen"
                    })
                    .clicked()
            {
                self.neuer_traeger()
            }
            if let Some(f) = &self.stand.fach.feld {
                let id = &f.quelle.plan.member_id;
                if !self.stand.fach.weitere.is_empty() {
                    ComboBox::from_id_salt("Träger")
                        .selected_text(id)
                        .show_ui(ui, |ui| {
                            for x in self.stand.fach.alle() {
                                let k = &x.quelle.plan.member_id;
                                if ui.selectable_label(k == id, k).clicked() {
                                    wechsel = Some(k.clone())
                                }
                            }
                        });
                }
                if f.quelle.manuell() {
                    bearbeiten = ui.button("Träger bearbeiten").clicked();
                    ui.menu_button("Entfernen", |ui| {
                        if ui.button(format!("{id} aus Entwurf entfernen")).clicked() {
                            entfernen = true;
                            ui.close_menu()
                        }
                    });
                }
                if self.plan.pfad.is_some() {
                    binden = ui.button("PLAN-Auftrag verknüpfen").clicked();
                }
                ui.menu_button("Ausgabe", |ui| {
                    for (label, art) in [
                        (
                            "Verlegeplan und Biegeliste · Auswahl",
                            Datei::Liste(false, false),
                        ),
                        ("Positionen als CSV · Auswahl", Datei::Liste(false, true)),
                        (
                            "Verlegeplan und Biegeliste · alle",
                            Datei::Liste(true, false),
                        ),
                        ("Positionen als CSV · alle", Datei::Liste(true, true)),
                        ("Prüfprotokoll · alle Vorschauen", Datei::Protokoll),
                    ] {
                        if ui.button(label).clicked() {
                            ui.close_menu();
                            ausgabe = Some(art)
                        }
                    }
                });
            }
        });
        if let Some(art) = ausgabe {
            self.anfordern(Aktion::Oeffnen(art), c)
        }
        if let Some(id) = wechsel {
            self.traeger(&id)
        }
        if bearbeiten || entfernen || binden {
            let alt = self.stand.clone();
            let f = self.stand.fach.feld.as_ref().unwrap();
            let id = f.quelle.plan.member_id.clone();
            if bearbeiten {
                self.stand.fach.formular = Some(crate::projekt::Formular::von(f))
            } else if entfernen {
                self.stand.fach.feld = self.stand.fach.weitere.pop();
                self.stand.markierung = self
                    .stand
                    .fach
                    .feld
                    .as_ref()
                    .map(|f| f.quelle.plan.member_id.clone());
                self.wahl = self.stand.markierung.clone();
                self.stand.vorschlag = None;
                self.feldansicht = Default::default();
                self.ki = crate::astra::Astra::neu();
                if self.stand.bindung.as_ref().is_some_and(|(k, _)| k == &id) {
                    self.stand.bindung = None
                }
            } else {
                match self
                    .stand
                    .fach
                    .aktuell(&self.plan)
                    .and_then(|_| entwurf::auftrag(&self.plan, &id))
                {
                    Ok(r) => self.stand.bindung = Some((id, r)),
                    Err(e) => self.melden(e, true),
                }
            }
            self.merke(alt, "Träger und Auftrag");
        }
        if let Some((id, r)) = &self.stand.bindung {
            let aktiv = self
                .stand
                .fach
                .feld
                .as_ref()
                .is_some_and(|x| &x.quelle.plan.member_id == id);
            ui.label(txt(format!(
                "PLAN · {} · {} · {} · Fokus {}",
                id, r["operationId"], r["revisionId"], r["focus"]
            )));
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_enabled(aktiv, Button::new("Entwurf für PLAN speichern …"))
                    .clicked()
                {
                    self.anfordern(Aktion::Oeffnen(Datei::Register), c)
                }
                if ui.button("Verknüpfung lösen").clicked() {
                    let alt = self.stand.clone();
                    self.stand.bindung = None;
                    self.merke(alt, "Auftrag lösen")
                }
            });
        }
        self.stand.fach.formular.is_some()
    }
}
