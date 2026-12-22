//! Eigenständiger Einstieg. Kein lokaler PLAN-Checkout und kein Server erforderlich.
mod abschnitt;
mod ansicht;
mod anzeige;
mod app;
mod astra;
mod auftrag;
mod ausgabe;
mod auswertung;
mod bemessung;
mod betondeckung;
mod bogen;
mod deckung;
mod design;
mod druck;
mod durchstanzen;
mod entwurf;
mod ermuedung;
mod fach;
mod flaechen;
mod flaechenstahl;
mod fundament;
mod kollision;
mod kplan;
mod laengs;
mod laengsliste;
mod norm;
mod pfahlkopf;
mod plan;
mod planauftrag;
mod planblatt;
mod plattenverformung;
mod profil;
mod projekt;
mod rechenlauf;
mod schnittkraft;
mod schubfuge;
mod spannstahl;
mod stossbereich;
mod stuetzenkorb;
mod verbund;
mod verlegung;
mod vermassung;
mod wandabgleich;
mod wandanschluss;
mod zugband;

use eframe::egui;
use std::{path::PathBuf, sync::atomic::AtomicBool};
fn main() -> Result<(), String> {
    let mut raum = false;
    let mut args = std::env::args_os().skip(1);
    let mut pfad = None;
    let mut entwurf_pfad = None;
    let mut pruefen = false;
    let mut grat = false;
    let mut beispiel = false;
    let mut bild = None;
    let mut ausgabe = None;
    let mut flaechenplan = None;
    let mut fundamentplan = None;
    let mut zugbandplan = None;
    let mut pfahlplan = None;
    let mut plattenanschlussplan = None;
    let mut spannplan = None;
    let mut stuetzenplan = None;
    let mut size = [1440., 900.];
    while let Some(a) = args.next() {
        if matches!(a.to_str(), Some("--help" | "-h")) {
            println!("PLAN-Modell in 3D · Projekt.kplan --plan-3d [--cpu] [--check]");
        }
        match a.to_str() {
            Some("--entwurf") if entwurf_pfad.is_none() => {
                entwurf_pfad = Some(PathBuf::from(
                    args.next().ok_or("Dateiname für den Fachentwurf fehlt.")?,
                ))
            }
            Some("--planblatt") => {
                ausgabe = Some(PathBuf::from(args.next().ok_or("HTML-Dateiname fehlt.")?))
            }
            Some("--flaechenplan") if flaechenplan.is_none() => {
                flaechenplan = Some(PathBuf::from(
                    args.next()
                        .ok_or("Dateiname mit .html, .dxf, .json oder .csv fehlt.")?,
                ));
            }
            Some("--fundamentplan") if fundamentplan.is_none() => {
                fundamentplan = Some(PathBuf::from(
                    args.next().ok_or("Dateiname mit .html oder .json fehlt.")?,
                ));
            }
            Some("--plattenanschlussplan") if plattenanschlussplan.is_none() => {
                plattenanschlussplan = Some(PathBuf::from(
                    args.next()
                        .ok_or("Dateiname mit .html, .dxf, .json oder .csv fehlt.")?,
                ));
            }
            Some("--pfahlplan") if pfahlplan.is_none() => {
                pfahlplan = Some(PathBuf::from(
                    args.next()
                        .ok_or("Dateiname mit .html, .dxf, .json oder .csv fehlt.")?,
                ));
            }
            Some("--spannplan") if spannplan.is_none() => {
                spannplan = Some(PathBuf::from(
                    args.next()
                        .ok_or("Dateiname mit .html, .dxf, .json oder .csv fehlt.")?,
                ));
            }
            Some("--zugbandplan") if zugbandplan.is_none() => {
                zugbandplan = Some(PathBuf::from(
                    args.next()
                        .ok_or("Dateiname mit .html, .dxf, .json oder .csv fehlt.")?,
                ));
            }
            Some("--stuetzenplan") if stuetzenplan.is_none() => {
                stuetzenplan = Some(PathBuf::from(
                    args.next()
                        .ok_or("Dateiname mit .html, .dxf, .json oder .csv fehlt.")?,
                ));
            }
            Some("--check-astra") => return astra::Astra::probe(),
            Some("--check") => pruefen = true,
            Some("--beispiel") => beispiel = true,
            Some("--grat") => grat = true,
            Some("--plan-3d") => raum = true,
            Some("--cpu") => {}
            Some("--capture") => {
                bild = Some(PathBuf::from(
                    args.next().ok_or("Dateiname für Sichtprobe fehlt.")?,
                ))
            }
            Some("--size") => {
                let size_arg = args.next().ok_or("Fenstergröße fehlt.")?;
                let (w, h) = size_arg
                    .to_str()
                    .and_then(|s| s.split_once('x'))
                    .ok_or("Erwartet wird Breite x Höhe.")?;
                let w: u32 = w.parse().map_err(|_| "Breite ungültig.")?;
                let h: u32 = h.parse().map_err(|_| "Höhe ungültig.")?;
                if !(720..=4096).contains(&w) || !(620..=2400).contains(&h) {
                    return Err("Unterstützte Größe 720×620 bis 4096×2400.".into());
                }
                size = [w as f32, h as f32]
            }
            Some("--help" | "-h") => {
                println!("{} [Projekt.kplan | Projekt.json | --beispiel] [--entwurf Bewehrung.json] [--check] [--check-astra] [--planblatt Ausgabe.html] [--flaechenplan Ausgabe.html|.json|.dxf|.csv] [--fundamentplan Ausgabe.html|.json] [--plattenanschlussplan Ausgabe.html|.json|.dxf|.csv] [--pfahlplan Ausgabe.html|.json|.csv|.dxf] [--spannplan Ausgabe.html|.json|.csv|.dxf] [--zugbandplan Ausgabe.html|.json|.csv|.dxf] [--stuetzenplan Ausgabe.html|.json|.csv|.dxf] [--grat] [--size 1440x900] [--capture Ausgabe.png]",profil::NAME);
                return Ok(());
            }
            _ if pfad.is_none()
                && PathBuf::from(&a).extension().is_some_and(|s| {
                    s.eq_ignore_ascii_case("kplan") || s.eq_ignore_ascii_case("json")
                }) =>
            {
                pfad = Some(PathBuf::from(a))
            }
            _ => return Err("Unbekannter Parameter. --help zeigt die Optionen.".into()),
        }
    }
    if beispiel && pfad.is_some() {
        return Err("Entweder Projekt oder Beispiel wählen.".into());
    }
    let mut stand = None;
    let quelle = if let Some(datei) = pfad {
        if datei
            .extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("json"))
        {
            let (plan, s) = entwurf::lokal(&datei)?
                .ok_or("Bei einem gebundenen Entwurf zuerst die PLAN-Datei öffnen.")?;
            stand = Some(s);
            plan
        } else {
            plan::Plan::oeffnen(&datei, &AtomicBool::new(false))?
        }
    } else if beispiel {
        plan::Plan::beispiel()
    } else {
        plan::Plan::neu()
    };
    if let Some(path) = entwurf_pfad {
        if quelle.pfad.is_none() || stand.is_some() {
            return Err("--entwurf erfordert eine PLAN-Datei.".into());
        }
        stand = Some(entwurf::lesen(&path, &quelle)?);
    }
    if let Some(path) = plattenanschlussplan {
        if pfahlplan.is_some()
            || spannplan.is_some()
            || zugbandplan.is_some()
            || stuetzenplan.is_some()
            || ausgabe.is_some()
            || fundamentplan.is_some()
            || flaechenplan.is_some()
            || pruefen
            || bild.is_some()
        {
            return Err("Plattenanschlüsse als eigenen Auftrag starten.".into());
        }
        let s = stand
            .as_ref()
            .ok_or("Gespeicherten Entwurf mit Plattenanschlüssen laden.")?;
        s.fach.aktuell(&quelle)?;
        flaechen::plattenanschluss::export(&path, &quelle, &s.flaechen, &s.plattenanschluesse)?;
        println!("Anschlussplan gespeichert · {}", path.display());
        return Ok(());
    }
    if let Some(path) = pfahlplan {
        if spannplan.is_some()
            || zugbandplan.is_some()
            || stuetzenplan.is_some()
            || ausgabe.is_some()
            || fundamentplan.is_some()
            || flaechenplan.is_some()
            || pruefen
            || bild.is_some()
        {
            return Err("Pfahlplan als eigenen Auftrag starten.".into());
        }
        let s = stand
            .as_ref()
            .ok_or("Einen gespeicherten Pfahlentwurf laden.")?;
        s.fach.aktuell(&quelle)?;
        pfahlkopf::ausgeben(
            &path,
            &quelle,
            s.pfahlkopf
                .as_ref()
                .ok_or("In diesem Entwurf sind keine Pfahlkopfplatten vorhanden.")?,
        )?;
        println!("Pfahlplan gespeichert · {}", path.display());
        return Ok(());
    }
    if let Some(path) = spannplan {
        if zugbandplan.is_some()
            || stuetzenplan.is_some()
            || ausgabe.is_some()
            || fundamentplan.is_some()
            || flaechenplan.is_some()
            || pruefen
            || bild.is_some()
        {
            return Err("Spannplan als eigenen Auftrag starten.".into());
        }
        let s = stand
            .as_ref()
            .ok_or("Einen gespeicherten Spannentwurf laden.")?;
        s.fach.aktuell(&quelle)?;
        spannstahl::ausgeben(
            &path,
            &quelle,
            s.spannstahl
                .as_ref()
                .ok_or("In diesem Entwurf sind keine Spannglieder vorhanden.")?,
        )?;
        println!("Spannplan gespeichert · {}", path.display());
        return Ok(());
    }
    if let Some(path) = zugbandplan {
        if stuetzenplan.is_some()
            || ausgabe.is_some()
            || fundamentplan.is_some()
            || flaechenplan.is_some()
            || pruefen
            || bild.is_some()
        {
            return Err("Zugbandplan als eigenen Auftrag starten.".into());
        }
        let s = stand
            .as_ref()
            .ok_or("Einen gespeicherten Zugbandentwurf laden.")?;
        s.fach.aktuell(&quelle)?;
        zugband::ausgeben(
            &path,
            &quelle,
            s.zugband
                .as_ref()
                .ok_or("In diesem Entwurf sind keine Zugbänder vorhanden.")?,
        )?;
        println!("Zugbandplan gespeichert · {}", path.display());
        return Ok(());
    }
    if let Some(path) = stuetzenplan {
        if ausgabe.is_some()
            || fundamentplan.is_some()
            || flaechenplan.is_some()
            || pruefen
            || bild.is_some()
        {
            return Err("Stützenplan als eigenen Auftrag starten.".into());
        }
        let s = stand
            .as_ref()
            .ok_or("Einen gespeicherten Stützenentwurf laden.")?;
        s.fach.aktuell(&quelle)?;
        stuetzenkorb::ausgeben(
            &path,
            &quelle,
            s.stuetzenkorb
                .as_ref()
                .ok_or("In diesem Entwurf sind keine Stützenkörbe vorhanden.")?,
        )?;
        println!("Stützenplan gespeichert · {}", path.display());
        return Ok(());
    }
    if let Some(path) = fundamentplan {
        if ausgabe.is_some() || flaechenplan.is_some() || pruefen || bild.is_some() {
            return Err("Fundamentplan als eigenen Auftrag starten.".into());
        }
        let s = stand
            .as_ref()
            .ok_or("Einen gespeicherten Fundamententwurf laden.")?;
        s.fach.aktuell(&quelle)?;
        fundament::ausgeben(
            &path,
            &quelle,
            s.fundament
                .as_ref()
                .ok_or("In diesem Entwurf sind keine Fundamente vorhanden.")?,
        )?;
        println!("Fundamentplan gespeichert · {}", path.display());
        return Ok(());
    }
    if let Some(path) = flaechenplan {
        if ausgabe.is_some() || pruefen || bild.is_some() {
            return Err("Flächenplan als eigenen Auftrag starten.".into());
        }
        let s = stand
            .as_ref()
            .ok_or("Einen gespeicherten Entwurf mit Platten oder Wänden laden.")?;
        s.fach.aktuell(&quelle)?;
        flaechen::export(&path, &quelle, &s.flaechen)?;
        println!("Flächenentwurf gespeichert · {}", path.display());
        return Ok(());
    }
    if let Some(path) = ausgabe {
        let s = stand
            .as_ref()
            .ok_or("Für die direkte Ausgabe ein eigenes REBAR-Projekt laden.")?;
        ausgabe::speichern(&path, &quelle, s, true, false)?;
        println!("Planentwurf gespeichert · {}", path.display());
        return Ok(());
    }
    if raum {
        let b = &quelle.bezug;
        let g = quelle.raummodell.abgleichen(
            &b.projekt_id,
            &quelle.raumkennung,
            &b.revision,
            &b.digest,
        )?;
        if pruefen {
            println!("{}", g.pruefbericht()?);
            return Ok(());
        }
    }
    if pruefen {
        let d = stand.as_ref().map(|s| s.fach.clone()).unwrap_or_else(|| {
            if beispiel {
                fach::Fach::beispiel()
            } else {
                Default::default()
            }
        });
        d.pruefen(&quelle)?;
        println!(
            "{}",
            serde_json::json!({"module":profil::ID,"plan":quelle.bezug,"levels":quelle.ebenen.len(),"storeys":quelle.hoehen,"objects":quelle.teile.len(),
            "summary":quelle.pfad.is_some().then(||serde_json::json!({"columns":auswertung::SPALTEN,"levels":auswertung::gruppieren(&quelle)})),"hint":quelle.pfad.is_some().then(||fach::pruefe(&quelle)),"preview":d.feld.as_ref().map(|f|f.empfehlung()),"members":d.alle().count()})
        );
        return Ok(());
    }
    let capture = bild.is_some();
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size(size)
        .with_min_inner_size([720., 620.])
        .with_icon(
            eframe::icon_data::from_png_bytes(include_bytes!("../assets/KIONOV-128.png"))
                .map_err(|e| e.to_string())?,
        );
    if capture {
        viewport = viewport
            .with_active(false)
            .with_position([-8192., 0.])
            .with_taskbar(false)
            .with_decorations(false)
    }
    let config = eframe::NativeOptions {
        viewport,
        persist_window: false,
        ..Default::default()
    };
    ansicht3d::nativ::starten(
        profil::NAME,
        config,
        std::env::args_os().any(|a| a == "--cpu"),
        Box::new(move |cc| {
            if capture {
                cc.egui_ctx.set_pixels_per_point(1.)
            }
            let mut app = app::App::neu(&cc.egui_ctx, quelle, grat, bild);
            if let Some(s) = stand {
                app.laden(s)
            }
            if raum {
                app.plan_3d();
            }
            Ok(Box::new(app))
        }),
    )
    .map_err(|e| e.to_string())
}
