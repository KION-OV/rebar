use super::*;
use std::sync::atomic::AtomicBool;

#[test]
fn plattenverformung_uebergabe_und_ruecklesen() {
    let Some(wurzel) = std::env::var_os("REBAR_PLATTENVERFORMUNG_ORDNER") else {
        return;
    };
    for land in ["DE", "AT"] {
        let dir = Path::new(&wurzel).join(land);
        let p = Plan::oeffnen(&dir.join("Platte.kplan"), &AtomicBool::new(false)).unwrap();
        let mut stand =
            crate::entwurf::lesen(&dir.join("Deckung").join("Bewehrung.json"), &p).unwrap();
        let f = &mut stand.flaechen[0];
        assert_eq!(f.land, land);
        assert_eq!(f.stand(), f.bestaetigt);
        f.verformung = Some(crate::plattenverformung::tests::vorgabe(
            land,
            &f.region,
            "SLS_QP-001",
            false,
        ));
        assert_ne!(f.stand(), f.bestaetigt);
        f.bestaetigt = f.stand();
        let e = f.rechnen().unwrap();
        let er = e.verformung.as_ref().unwrap();
        let pruefung = serde_json::to_value(er).unwrap();
        let streifen = pruefung["streifen"].as_array().unwrap();
        assert_eq!(streifen.len(), 3);
        for s in &streifen[..2] {
            assert_eq!(
                s["luecken"].as_array().unwrap().len(),
                0,
                "{}",
                s["luecken"]
            );
            assert_eq!(s["faelle"].as_array().unwrap().len(), 6);
            for f in s["faelle"].as_array().unwrap() {
                assert!(f["meldung"].is_null(), "{}", f["meldung"]);
                assert!(!f["kurve"].as_array().unwrap().is_empty());
                if f["art"] == "SLS_QP" {
                    assert!(f["ende_mm"].as_f64().unwrap() > 0.);
                }
            }
        }
        assert!(!streifen[2]["luecken"].as_array().unwrap().is_empty());
        assert!(streifen[2]["faelle"].as_array().unwrap().is_empty());
        assert!(er.offen.iter().any(|t| t.contains("Drillmoment")));
        assert!(er.fehler.is_empty(), "{land} · {:?}", er.fehler);
        if std::env::var_os("REBAR_PLATTENVERFORMUNG_NUR_PRUEFEN").is_some() {
            continue;
        }
        let aus = dir.join("Verformung");
        std::fs::create_dir_all(&aus).unwrap();
        let datei = aus.join("Bewehrung.json");
        if !datei.exists() {
            crate::entwurf::speichern(&datei, &p, &stand).unwrap();
        }
        let neu = crate::entwurf::lesen(&datei, &p).unwrap();
        assert_eq!(stand, neu);
        let f = &neu.flaechen[0];
        let e = f.rechnen().unwrap();
        for ext in ["html", "json"] {
            let dst = aus.join(format!("Flaechenplan.{ext}"));
            if !dst.exists() {
                ausgabe::speichern(&dst, &p, &[(f, &e)]).unwrap();
            }
        }
        let html = std::fs::read_to_string(aus.join("Flaechenplan.html")).unwrap();
        assert!(
            html.contains("Plattenverformung")
                && html.contains("Biegelinien")
                && html.contains("Öffnung")
                && !html.contains("NaN")
        );
        let doc: serde_json::Value =
            serde_json::from_slice(&std::fs::read(aus.join("Flaechenplan.json")).unwrap()).unwrap();
        assert_eq!(doc["members"][0]["result"]["verformung"], pruefung);
    }
}

fn beispiel() -> Feld {
    let mut f = Feld {
        id: "P-01".into(),
        land: "DE".into(),
        region: "Bayern".into(),
        grundlage: "Synthetische Prüfung, nur Softwarevergleich".into(),
        quelle: "Manueller Bezug auf die ganze Fläche".into(),
        betrachter: "Test".into(),
        eingabe: ec2::pruefeingabe("DE", false),
        dicke_mm: 240.,
        stahl: "B500 Test".into(),
        dichte: 7850.,
        ringe_mm: vec![
            vec![[0., 0.], [5000., 0.], [5000., 4000.], [0., 4000.]],
            vec![
                [2000., 1500.],
                [3000., 1500.],
                [3000., 2500.],
                [2000., 2500.],
            ],
        ],
        ..Default::default()
    };
    for (i, art) in FAMILIEN.iter().enumerate() {
        f.lasten.push(Last {
            fall: format!("K{i}"),
            art: art.to_string(),
            element: 0,
            werte: [0., 0., 0., 8., 5., 1., 3., 1.],
        });
    }
    f.bestaetigt = f.stand();
    f
}
#[test]
fn stablagen_mit_oeffnung() {
    for winkel in [0., 33., -60., 90.] {
        let mut f = beispiel();
        f.winkel_grad = winkel;
        let (plan, _) = f.vorbereiten().unwrap();
        assert!(gleich(plan.netto_m2, 19.));
        assert_eq!(
            plan.positionen.iter().map(|p| p.anzahl).sum::<usize>(),
            plan.staebe.len()
        );
        let laenge = plan.staebe.iter().map(|s| s.mm as f64).sum::<f64>();
        assert!(gleich(
            plan.kg,
            laenge * 36. * std::f64::consts::PI * 1e-9 * 7850.
        ));
        for st in &plan.staebe {
            let differenz = minus(st.start_m, st.ende_m);
            assert!(gleich(
                dot(differenz, differenz).sqrt() * 1000.,
                st.mm as f64
            ));
            for i in 0..=120 {
                let t = i as f64 / 120.;
                let [x, y, _] = std::array::from_fn(|j| {
                    (st.start_m[j] + t * (st.ende_m[j] - st.start_m[j])) * 1000.
                });
                assert!(x.min(5000. - x).min(y).min(4000. - y) >= 41. - 1e-5);
                let rand = (x - x.clamp(2000., 3000.)).hypot(y - y.clamp(1500., 2500.));
                assert!(
                    rand >= 41. - 1e-5,
                    "Achse bei {x},{y} · Öffnung nur {rand} mm"
                );
            }
        }
    }
    let mut f = beispiel();
    let n = f.rechnen().unwrap();
    assert!(!n.plan.staebe.is_empty());
    assert!(n.nachweis.je_element.contains_key(&0));
    f.ringe_mm[1][0][0] = 2001.;
    assert!(f.rechnen().is_err());
    f.ringe_mm[1][0][0] = -1.;
    assert!(f.vorbereiten().is_err());
}
#[test]
fn tensor_und_vorzeichen() {
    let v = [11., 22., 3., 4., 5., 6., 7., 8.];
    assert_eq!(drehen(v, 0., 1., 1.), [22., 11., -3., 5., 4., -6., 8., -7.]);
    assert_eq!(
        drehen(v, 1., 0., -1.),
        [11., 22., -3., -4., -5., 6., -7., 8.]
    );
    let (s, c) = 0.37_f64.sin_cos();
    let w = drehen(drehen(v, c, s, 1.), c, -s, 1.);
    for i in 0..8 {
        assert!(gleich(v[i], w[i]));
    }
}

#[test]
#[ignore = "Übergabe aus dem STRUCT-Integrationsfall mit REBAR_PLATTE_ORDNER"]
fn plan_struct_rebar() {
    let root = std::env::var_os("REBAR_PLATTE_ORDNER").expect("Ausgabe des STRUCT-Prüffalls");
    for land in ["DE", "AT"] {
        let dir = Path::new(&root).join(land);
        let p = Plan::oeffnen(&dir.join("Platte.kplan"), &AtomicBool::new(false)).unwrap();
        let data = std::fs::read(dir.join("Bericht.json")).unwrap();
        let mut r = import::lesen(&data, &p).unwrap();
        assert!(r.offen.is_empty());
        assert_eq!(r.felder.len(), 1);
        let mut f = r.felder.remove(0);
        assert_eq!(f.land, land);
        assert_eq!(f.id, "P-01");
        assert_eq!(f.dicke_mm, 240.);
        assert_eq!(f.lasten.len(), 10 * f.netz.len());
        f.eingabe = ec2::pruefeingabe(land, false);
        f.dichte = 7850.;
        f.stahl = "Teststahl B500".into();
        f.lagerlaenge_mm = Some(12000.);
        f.betrachter = "Synthetischer Softwaretest".into();
        f.bestaetigt = f.stand();
        let e = f.rechnen().unwrap();
        assert!(gleich(e.plan.netto_m2, 19.));
        assert!(!e.nachweis.je_element.is_empty());
        assert!(e.nachweis.ohne_bedarf.is_empty());
        assert_eq!(e.nachweis.raster_mm, e.plan.abstand_mm);
        assert!(e.nachweis.fehler.iter().any(|e| e.contains("Schrägriss")));
        assert!(!e
            .nachweis
            .offen
            .iter()
            .any(|m| m.contains("Gleichgewicht nicht") || m.contains("Kräftegleichgewicht nicht")));
        println!("{land} · {} Elemente · {} Datensätze · {} Stäbe · {:.3} kg · {} offen · {} Überschreitungen", f.netz.len(),f.lasten.len(),e.plan.staebe.len(),e.plan.kg,e.offen.len(),e.nachweis.fehler.len());
        let mut falsch: serde_json::Value = serde_json::from_slice(&data).unwrap();
        falsch["results"][2]["mitte"][0][3] = serde_json::json!(900.);
        assert!(import::lesen(&serde_json::to_vec(&falsch).unwrap(), &p).is_err());
        let stand = crate::entwurf::Stand {
            flaechen: vec![f],
            ..Default::default()
        };
        let datei = dir.join("Bewehrung.json");
        if !datei.exists() {
            crate::entwurf::speichern(&datei, &p, &stand).unwrap();
        }
        let geladen = crate::entwurf::lesen(&datei, &p).unwrap();
        assert_eq!(geladen, stand);
        for ext in ["html", "csv", "json", "dxf"] {
            let path = dir.join(format!("Flaechenplan.{ext}"));
            if !path.exists() {
                ausgabe::speichern(&path, &p, &[(&geladen.flaechen[0], &e)]).unwrap();
            }
        }
        let mut neu = geladen.clone();
        let f = &mut neu.flaechen[0];
        let v = varianten::suchen(
            f,
            [true, true, false, false],
            10.,
            45.,
            &AtomicBool::new(false),
        )
        .unwrap();
        println!(
            "{land} {:?}",
            v.ergebnisse
                .iter()
                .map(|z| (z.raster, z.kg, z.fehler.len(), z.unvollstaendig))
                .collect::<Vec<_>>()
        );
        let beste = v
            .ergebnisse
            .iter()
            .find(|q| q.unvollstaendig == 0 && q.fehler.is_empty())
            .unwrap();
        f.rastergrenze = Some(beste.raster);
        assert!(f.rechnen().is_err());
        f.bestaetigt = f.stand();
        let verbessert = f.rechnen().unwrap();
        let mut mit = f.clone();
        mit.randstahl = Some(randstahl::pruefeingabe(&mit, &verbessert.plan));
        let rand =
            randstahl::rechnen(mit.randstahl.as_ref().unwrap(), &mit, &verbessert.plan).unwrap();
        assert!(rand.fehler.is_empty() && !rand.staebe.is_empty());
        let geo = geometrie::deckung(&mit, &verbessert.plan, Some(&rand)).unwrap();
        mit.deckung = Some(geo.beispiel(&mit.land, &mit.region, &mit.id));
        assert!(mit.rechnen().is_err());
        mit.bestaetigt = mit.stand();
        let geprueft = mit.rechnen().unwrap();
        let d = geprueft.deckung.as_ref().unwrap();
        assert_eq!(d.seiten.len(), 4);
        assert!(gleich(d.seiten["Unterseite"].ist_mm, 35.));
        assert!(d.seiten["Öffnung 1"].ist_mm >= 35. - 1e-6);
        assert!(d.seiten["Außenrand"].ist_mm >= 35. - 1e-6);
        let pfad = dir.join("Deckung");
        std::fs::create_dir_all(&pfad).unwrap();
        assert!(gleich(geprueft.kg(), verbessert.plan.kg + rand.kg));
        println!("{land} · Zusatzstäbe {} · Zusatzmasse {:.3} kg · gesamt {:.3} kg · Überschreitungen {} · offen {}",rand.staebe.len(),rand.kg,geprueft.kg(),geprueft.fehlerzahl(),geprueft.offen.len());
        for ext in ["html", "csv", "json", "dxf"] {
            let dst = pfad.join(format!("Flaechenplan.{ext}"));
            if !dst.exists() {
                ausgabe::speichern(&dst, &p, &[(&mit, &geprueft)]).unwrap();
            }
        }
        let mit_deckung = crate::entwurf::Stand {
            flaechen: vec![mit],
            ..Default::default()
        };
        if !pfad.join("Bewehrung.json").exists() {
            crate::entwurf::speichern(&pfad.join("Bewehrung.json"), &p, &mit_deckung).unwrap();
        }
        assert_eq!(
            crate::entwurf::lesen(&pfad.join("Bewehrung.json"), &p).unwrap(),
            mit_deckung
        );
        assert!(verbessert.nachweis.fehler.is_empty());
        assert_eq!(verbessert.plan.abstand_mm, beste.tatsaechlich);
        assert!(gleich(verbessert.plan.kg, beste.kg) && beste.kg > e.plan.kg);
        let ziel = dir.join("Teilung");
        std::fs::create_dir_all(&ziel).unwrap();
        let datei = ziel.join("Bewehrung.json");
        if !datei.exists() {
            crate::entwurf::speichern(&datei, &p, &neu).unwrap();
        }
        assert_eq!(crate::entwurf::lesen(&datei, &p).unwrap(), neu);
        for ext in ["html", "csv", "json", "dxf"] {
            let path = ziel.join(format!("Flaechenplan.{ext}"));
            if !path.exists() {
                ausgabe::speichern(&path, &p, &[(&neu.flaechen[0], &verbessert)]).unwrap();
            }
        }
    }
}
