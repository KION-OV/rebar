//! Lokale prüfbare Listen. Ausschließlich aus übernommenen Positionen erzeugen.
use crate::{
    entwurf::Stand,
    fach::{Feld, Layout, Vorgabe},
    plan::Plan,
};
use std::{fmt::Write as _, fs, io::Write as _, path::Path};

impl Vorgabe {
    pub fn laenge(&self, z: &Layout) -> Option<f64> {
        self.hook.as_ref().filter(|h| !h.trim().is_empty())?;
        let [a, b, c, d] = z.rechteck;
        let r = self.radius? as f64;
        let gerade = 2. * (f64::from(c - a + d - b) - 4. * r);
        Some(gerade + std::f64::consts::TAU * r + self.zugabe? as f64)
    }
}
fn html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
fn zelle(s: &str) -> String {
    let safe =
        if s.trim_start().starts_with(['=', '+', '-', '@']) || s.starts_with(['\t', '\r', '\n']) {
            "'"
        } else {
            ""
        };
    format!("\"{safe}{}\"", s.replace('"', "\"\""))
}
fn bild(f: &Feld, z: &Layout) -> String {
    let q = &f.quelle;
    let [w, h] = q.plan.section_mm;
    let [x, y, a, b] = z.rechteck;
    let v = &f.entwurf;
    let mut svg=format!("<svg viewBox='-10 -10 {} {}' width='25%' height='180'><rect width='{w}' height='{h}' fill='#eff4f8' stroke='#567'/><rect x='{x}' y='{y}' width='{}' height='{}' rx='{}' fill='none' stroke='#00788c' stroke-width='{}'/>",w+20,h+20,a-x,b-y,v.radius.unwrap_or(0),v.diameter);
    for (_, x, y, d) in &q.structure.longitudinal_mm {
        write!(
            svg,
            "<circle cx='{x}' cy='{y}' r='{}' fill='#112033'/>",
            *d as f32 / 2.
        )
        .unwrap();
    }
    write!(svg,"</svg><svg viewBox='-10 -10 {} {}' width='74%' height='180'><rect width='{}' height='{h}' fill='#eff4f8' stroke='#567'/>",q.laenge()+20,h+20,q.laenge()).unwrap();
    let alt = f.layout(&q.structure.initial).unwrap();
    for (achsen, l, d, c) in [
        (&z.achsen, z, v.diameter, "#00788c"),
        (
            &q.structure.supports_mm,
            &alt,
            q.structure.initial.diameter,
            "#112033",
        ),
    ] {
        for x in achsen {
            write!(
                svg,
                "<path d='M{x} {} V{}' stroke='{c}' stroke-width='{d}'/>",
                l.rechteck[1], l.rechteck[3]
            )
            .unwrap();
        }
    }
    svg + "</svg>"
}
pub fn dokument(p: &Plan, s: &Stand, alle: bool, csv: bool) -> Result<String, String> {
    s.fach.aktuell(p)?;
    if s.fach.formular.is_some() || s.fach.feld.is_none() {
        return Err("Trägereingabe zuerst abschließen.".into());
    }
    let mut out = if csv {
        String::from("\u{feff}Projekt;Revision;Träger;Vorgabestand;Marke;Bereich;Kennung;Achse_mm;Fest;Stahl;Durchmesser_mm;Breite_Achse_mm;Höhe_Achse_mm;Radius_mm;Haken;Nettozugabe_mm;Einzellänge_mm;Form;Status\r\n")
    } else {
        format!("<!doctype html><html lang='de'><meta charset='utf-8'><title>Verlegeplan und Biegeliste</title><style>body{{font:14px system-ui;color:#112033;max-width:1020px;margin:3em auto}}h1,h2{{color:#00788c}}table{{border-collapse:collapse;width:100%}}td,th{{border-bottom:1px solid #ccd6dd;text-align:left;padding:6px;overflow-wrap:anywhere}}th{{background:#eff4f8}}p{{overflow-wrap:anywhere}}@media print{{section+section{{break-before:page}}tr{{break-inside:avoid}}}}</style><h1>{} · Verlegeplan und Biegeliste</h1><p>{} · {} · {} · Maße in mm</p><p>{}</p>",html(&p.name),html(&p.bezug.projekt_id),html(&p.bezug.revision),html(&p.bezug.digest),html(&s.notiz))
    };
    let mut felder = s
        .fach
        .alle()
        .take(if alle { usize::MAX } else { 1 })
        .collect::<Vec<_>>();
    felder.sort_by_key(|f| &f.quelle.plan.member_id);
    for f in felder {
        let q = &f.quelle;
        let t = &q.plan;
        let b = &q.structure;
        let v = &f.entwurf;
        let payload = f.payload().map_err(|e| format!("{} · {e}", t.member_id))?;
        let z = f.layout(v)?;
        let status = if q.fixture_only {
            "TESTDATEN · keine Freigabe"
        } else if f.freigegeben() {
            "Prüfentwurf · STRUCT-Referenz vorhanden"
        } else {
            "Lokaler Entwurf · keine Tragwerksfreigabe"
        };
        if !csv {
            write!(out,"<section><h2>{} · {}</h2><strong>{status} · keine Fertigungsanweisung</strong><p>Vorgabe {} · {} · Objektversion {} · {} × {} · Achse {:?} · Deckung {:?}</p><p>Feld {}–{} · {} {} · {} Abstände · Fixierungen {:?}</p>{}<h3>Biegeformen</h3><table><tr><th>Marke</th><th>Zone</th><th>Stück</th><th>Stahl / Ø</th><th>Achsenmaß / R</th><th>Haken / Zugabe</th><th>Einzeln / gesamt</th></tr>",html(&t.member_id),html(&b.mark),html(&b.design_revision),html(b.release.as_deref().unwrap_or("Freigabe offen")),html(&t.object_version),t.section_mm[0],t.section_mm[1],t.axis_mm,t.cover_mm,v.start,v.end,if v.maximum{"höchstens"}else{"exakt"},html(&v.spacing),z.achsen.len()-1,v.locks,bild(f,&z)).unwrap();
        }
        let mut positions = String::new();
        let mut bars = payload["bars"].as_array().unwrap().iter();
        for row in payload["schedule"].as_array().unwrap() {
            let lager = row["zone"] == "support";
            let zone = if lager { "Auflager" } else { "Feld" };
            let form = if lager { &b.initial } else { v };
            let count = row["count"].as_u64().unwrap();
            let rect = &row["sectionAxisMm"];
            let groesse =
                |i: usize| (rect[i + 2].as_f64().unwrap() - rect[i].as_f64().unwrap()).to_string();
            let opt = |n: Option<i32>| n.map(|x| x.to_string()).unwrap_or("offen".into());
            let hook = form
                .hook
                .as_deref()
                .filter(|x| !x.trim().is_empty())
                .unwrap_or("offen");
            let length = |n: u64| {
                row["cutLength"]
                    .as_f64()
                    .map(|x| format!("{:.2}", x * n as f64))
                    .unwrap_or("offen".into())
            };
            if !csv {
                write!(out,"<tr><td>{}</td><td>{zone}</td><td>{count}</td><td>{} / {}</td><td>{} × {} / {}</td><td>{} / {}</td><td>{} / {}</td></tr>",html(&b.mark),html(&form.steel),form.diameter,groesse(0),groesse(1),opt(form.radius),html(hook),opt(form.zugabe),length(1),length(count)).unwrap();
            }
            for bar in bars.by_ref().take(count as usize) {
                let id = bar["guid"].as_str().unwrap();
                let lock = if bar["locked"] == true {
                    "fest"
                } else {
                    "frei"
                };
                let x = bar["axisMm"].to_string();
                if csv {
                    let cells = [
                        p.bezug.projekt_id.clone(),
                        p.bezug.revision.clone(),
                        t.member_id.clone(),
                        b.design_revision.clone(),
                        b.mark.clone(),
                        zone.into(),
                        id.into(),
                        x,
                        lock.into(),
                        form.steel.clone(),
                        form.diameter.to_string(),
                        groesse(0),
                        groesse(1),
                        opt(form.radius),
                        hook.into(),
                        opt(form.zugabe),
                        length(1),
                        row["shapeHash"].as_str().unwrap().into(),
                        status.into(),
                    ];
                    out += &cells.iter().map(|s| zelle(s)).collect::<Vec<_>>().join(";");
                    out += "\r\n";
                } else {
                    write!(
                        positions,
                        "<tr><td>{}</td><td>{zone}</td><td>{x}</td><td>{lock}</td></tr>",
                        html(id)
                    )
                    .unwrap()
                }
            }
        }
        if !csv {
            out+="</table><p>Rechnerische Achslänge mit vier Viertelkreisen und angegebener Nettozugabe. Ohne Radius oder Hakenangaben bleibt die Länge offen. Haken sind im Schnitt nicht dargestellt.</p><h3>Längsstäbe</h3>";
            for (id, x, y, d) in &b.longitudinal_mm {
                write!(out, "<p>{} · Ø {d} · X {x} · Y {y}</p>", html(id)).unwrap()
            }
            write!(out,"<h3>Bügelpositionen</h3><table><thead><tr><th>Kennung</th><th>Zone</th><th>Achse</th><th>Bindung</th></tr></thead>{positions}</table></section>").unwrap();
        }
    }
    if !csv {
        out += "</html>"
    }
    Ok(out)
}
pub fn speichern(path: &Path, p: &Plan, s: &Stand, alle: bool, csv: bool) -> Result<(), String> {
    let ext = if csv { "csv" } else { "html" };
    if !path
        .extension()
        .is_some_and(|x| x.eq_ignore_ascii_case(ext))
    {
        return Err(format!("Dateiendung .{ext} erforderlich."));
    }
    let data = dokument(p, s, alle, csv)?;
    let mut file = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)
        .map_err(|e| e.to_string())?;
    file.write_all(data.as_bytes())
        .and_then(|_| file.sync_all())
        .map_err(|e| e.to_string())?;
    if fs::read(path).map_err(|e| e.to_string())? != data.as_bytes() {
        return Err("Ausgabe konnte nicht verifiziert werden.".into());
    }
    Ok(())
}
