//! Lokale prüfbare Listen. Ausschließlich aus übernommenen Positionen erzeugen.
use crate::{
    entwurf::Stand,
    fach::{Feld, Layout, Vorgabe},
    plan::Plan,
};
use std::{fmt::Write as _, fs, io::Write as _, path::Path};

impl Vorgabe {
    pub fn laenge(&self, z: &Layout) -> Option<f64> {
        self.mass(z.rechteck)
    }
    pub fn mass(&self, rect: [f32; 4]) -> Option<f64> {
        if self.haken.is_some() {
            return self.kurve(rect).ok().map(|k| k.laenge());
        }
        self.hook.as_ref().filter(|h| !h.trim().is_empty())?;
        let [a, b, c, d] = rect;
        let r = self.radius? as f64;
        let gerade = 2. * (f64::from(c - a + d - b) - 4. * r);
        Some(gerade + std::f64::consts::TAU * r + self.zugabe? as f64)
    }
}
pub(crate) fn html(s: &str) -> String {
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
    let v = &f.entwurf;
    let len = q.laenge();
    let mut svg = String::new();
    let max_h = q
        .plan
        .sections_mm
        .iter()
        .map(|n| n[2])
        .chain([q.plan.section_mm[1]])
        .max()
        .unwrap();
    let m = 880. / len as f64;
    let scale = m.min(195. / max_h as f64);
    let at = |x: i32| 60. + x as f64 * m;
    let mut stations = vec![0];
    stations.extend(q.plan.sections_mm.iter().map(|n| n[0]));
    stations.push(len);
    let contour = stations
        .iter()
        .rev()
        .map(|&x| format!("{} {}", at(x), 65. + q.schnitt(x)[1] as f64 * scale))
        .collect::<Vec<_>>()
        .join(" L");
    write!(svg,"<h3>Längsansicht · abgewickelt · ohne Maßstab</h3><svg viewBox='0 0 1000 325' width='100%' font-size='14'><path d='M60 65 H940 L{contour} Z' fill='#f4f6f7' stroke='#26394b'/>").unwrap();
    for (_, _, y, d) in &q.structure.longitudinal_mm {
        write!(
            svg,
            "<path d='M60 {} H940' stroke='#112033' stroke-width='{}'/>",
            65. + *y as f64 * scale,
            (*d as f64 * scale).max(1.)
        )
        .unwrap();
    }
    for (&x, &(i, r)) in &z.stellen {
        let (_, lager, form) = f.bereich(v, i);
        write!(
            svg,
            "<path d='M{} {} V{}' stroke='{}' stroke-width='{}'/>",
            at(x),
            65. + r[1] as f64 * scale,
            65. + r[3] as f64 * scale,
            if lager { "#141e2e" } else { "#00788c" },
            (form.diameter as f64 * m).max(0.8)
        )
        .unwrap();
    }
    let mut labels = vec![];
    let mut cuts = String::new();
    for i in 0..=v.zones.len() {
        let (name, support, form) = f.bereich(v, i);
        let x = form.start;
        let end = form.end;
        let l = at(x);
        let r = at(end);
        let [w, h] = q.schnitt(x);
        let (actual, [a, b, c, d]) = z.stellen[&x];
        let (_, _, section) = f.bereich(v, actual);
        let no = i + 1;
        write!(
            svg,
            "<path d='M{l} 38 V60 M{l} 50 H{r} M{r} 38 V60' stroke='#192f42' fill='none'/>"
        )
        .unwrap();
        if r - l > 76. {
            write!(
                svg,
                "<text x='{}' y='46' text-anchor='middle'>{}</text>",
                (r + l) / 2.,
                end - x
            )
            .unwrap()
        }
        if labels.iter().all(|n: &f64| (*n - l).abs() > 34.) {
            write!(
                svg,
                "<text x='{l}' y='28' text-anchor='middle'>S{no}</text>"
            )
            .unwrap();
            labels.push(l);
        }
        let count = z.stellen.range(x..=end).count();
        write!(cuts,"<div class='cut'><b>S{no} · {} · {} · {}</b><br>Station {x}–{end} · Länge {} mm<br>{count} Achsen inkl. Rand · Ø {} · {} {}<br>Schnitt bei {x} · {w} × {h} mm<svg viewBox='-20 -20 {} {}' width='100%' height='125'><rect width='{w}' height='{h}' fill='none' stroke='#123' stroke-width='2'/><rect x='{a}' y='{b}' width='{}' height='{}' rx='{}' fill='none' stroke='#00788c' stroke-width='{}'/>",html(name),if support{"Auflager"}else{"Feld"},html(&q.structure.mark),end-x,form.diameter,if form.maximum{"≤"}else{"="},html(&form.spacing),w+40,h+40,c-a,d-b,section.radius.unwrap_or(0),section.diameter).unwrap();
        if let Ok(k) = section.kurve([a, b, c, d]) {
            let start = cuts.rfind("<rect x=").unwrap();
            cuts.truncate(start);
            write!(
                cuts,
                "<path d='{}' fill='none' stroke='#00788c' stroke-width='{}'/>",
                k.svg(),
                section.diameter
            )
            .unwrap();
        }
        for (_, xx, yy, diam) in &q.structure.longitudinal_mm {
            write!(
                cuts,
                "<circle cx='{xx}' cy='{yy}' r='{}' fill='#112033'/>",
                *diam as f64 / 2.
            )
            .unwrap()
        }
        cuts += "</svg></div>";
    }
    write!(svg,"<path d='M60 270 V300 M60 285 H940 M940 270 V300' stroke='#123' fill='none'/><text x='500' y='310' text-anchor='middle'>Achslänge {len} mm</text></svg><div class='cuts'>{cuts}</div>").unwrap();
    svg
}
pub fn dokument(p: &Plan, s: &Stand, alle: bool, csv: bool) -> Result<String, String> {
    s.fach.aktuell(p)?;
    if s.fach.formular.is_some() || s.fach.feld.is_none() {
        return Err("Trägereingabe zuerst abschließen.".into());
    }
    let mut out = if csv {
        String::from("\u{feff}Projekt;Revision;Träger;Vorgabestand;Marke;Bereich;Kennung;Achse_mm;Fest;Stahl;Durchmesser_mm;Breite_Achse_mm;Höhe_Achse_mm;Radius_mm;Haken;Nettozugabe_mm;Geraden_mm;Boegen_mm;Verankerung_mm;Einzellänge_mm;Form;Status;Geschoss;Geschosstoken;FFB_mm;Z_Anfang_mm;Z_Ende_mm;Z_Quelle;Position_Z_mm;Position_ab_FFB_mm\r\n")
    } else {
        format!("<!doctype html><html lang='de'><meta charset='utf-8'><title>Verlegeplan und Biegeliste</title><style>body{{font:14px system-ui;color:#112033;max-width:1020px;margin:3em auto}}h1,h2{{color:#00788c}}table{{border-collapse:collapse;width:100%}}td,th{{border-bottom:1px solid #ccd6dd;text-align:left;padding:6px;overflow-wrap:anywhere}}th{{background:#eff4f8}}p{{overflow-wrap:anywhere}}@media print{{section+section{{break-before:page}}tr{{break-inside:avoid}}}}</style><h1>{} · Verlegeplan und Biegeliste</h1><p>{} · {} · {} · Maße in mm</p><p>{}</p>",html(&p.name),html(&p.bezug.projekt_id),html(&p.bezug.revision),html(&p.bezug.digest),html(&s.notiz))
    };
    if !csv {
        out+="<style>@page{size:A3 landscape;margin:14mm}body{max-width:1450px;margin:18px auto;padding:0 12px;color:#152b3c}h1{border-bottom:3px solid #00788c;padding-bottom:8px;font-size:23px}.kopf div{font-size:12px;background:#f5f9fa}.kopf div:first-child{background:#152b3c;color:white}.kopf{border:2px solid #152b3c}.cut{font-size:13px;border-top:3px solid #00788c!important}section>svg{max-height:300px} @media print{body{font-size:11px;margin:0;padding:0}.kopf div{font-size:10px;padding:3px!important}.cuts,.kopf{gap:3px!important}section>svg{height:245px}h1,h2,h3,p{margin:6px 0}.cut svg{height:95px}.cut{font-size:11px}.kopf div:first-child{color:#152b3c;background:white}table{font-size:11px}}section+section{break-before:page}.cuts,.kopf{display:grid;grid-template-columns:repeat(3,1fr);gap:8px}.kopf div,.cut{border:1px solid #879aaa;padding:7px;break-inside:avoid}.kopf div{overflow-wrap:anywhere}svg{display:block}h3{break-after:avoid}</style>";
    }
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
        s.blatt.sperre(f, v)?;
        let payload = f.payload().map_err(|e| format!("{} · {e}", t.member_id))?;
        let z = f.layout(v)?;
        let lage = p.lage(f);
        let status = if q.fixture_only {
            "TESTDATEN · keine Freigabe"
        } else if f.freigegeben() {
            "Prüfentwurf · STRUCT-Referenz vorhanden"
        } else {
            "Lokaler Entwurf · keine Tragwerksfreigabe"
        };
        if !csv {
            let zeichnung = if s.blatt.massstab.trim().is_empty() {
                bild(f, &z)
            } else {
                crate::druck::blaetter(p, s, f, &z, &payload)?
            };
            write!(
                out,
                "<section><div class='kopf'><div><b>{}</b> · {}</div><div>{}</div><div>{}</div>",
                html(&p.name),
                html(&t.member_id),
                html(s.blatt.bezug()),
                status
            )
            .unwrap();
            for (name, value) in s.blatt.daten() {
                write!(
                    out,
                    "<div>{name} · <b>{}</b></div>",
                    if value.trim().is_empty() {
                        "offen".into()
                    } else {
                        html(value)
                    }
                )
                .unwrap()
            }
            out += "</div>";
            if let Some(l) = &lage {
                write!(out, "<p>{}</p>", html(&l.text())).unwrap();
            }
            write!(out,"<h2>{} · {}</h2><strong>{status} · keine Fertigungsanweisung</strong><p>Vorgabe {} · {} · Objektversion {} · {} × {} · Achse {:?} · Deckung {:?}</p><p>Feld {}–{} · {} {} · {} Abstände · Fixierungen {:?}</p>{}<h3>Biegeformen</h3><table><tr><th>Marke</th><th>Zone</th><th>Stück</th><th>Stahl / Ø</th><th>Achsenmaß / R</th><th>Haken / Zugabe / Verankerung</th><th>Einzeln / gesamt</th></tr>",html(&t.member_id),html(&b.mark),html(&b.design_revision),html(b.release.as_deref().unwrap_or("Freigabe offen")),html(&t.object_version),t.section_mm[0],t.section_mm[1],t.axis_mm,t.cover_mm,v.start,v.end,if v.maximum{"höchstens"}else{"exakt"},html(&v.spacing),z.stellen.range(v.start..=v.end).count()-1,v.locks,zeichnung).unwrap();
        }
        let mut positions = String::new();
        let mut bars = payload["bars"].as_array().unwrap().iter();
        for row in payload["schedule"].as_array().unwrap() {
            let mark = row["mark"].as_str().unwrap();
            let zone = row["area"].as_str().unwrap();
            let form: Vorgabe =
                serde_json::from_value(row["form"].clone()).map_err(|e| e.to_string())?;
            let anker = form
                .anchorage
                .map(|[a, b]| format!("{a} / {b}"))
                .unwrap_or("offen".into());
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
            let rechteck = serde_json::from_value::<[f32; 4]>(rect.clone()).unwrap();
            let kurve = form.kurve(rechteck).ok();
            let info = if let Some(h) = &form.haken {
                format!(
                    "{} · Abstand {} · links {:?} / rechts {:?} (°, R, mm)",
                    if h.unten { "unten" } else { "oben" },
                    h.abstand,
                    h.links,
                    h.rechts
                )
            } else {
                hook.to_owned()
            };
            let bogen = kurve
                .as_ref()
                .map(|k| format!("{:.2}", k.bogen_mm))
                .unwrap_or("offen".into());
            let gerade = kurve
                .as_ref()
                .map(|k| format!("{:.2}", k.gerade_mm))
                .unwrap_or("offen".into());
            let zugabe = if kurve.is_some() {
                "entfällt".into()
            } else {
                opt(form.zugabe)
            };
            let skizze = if let Some(k) = &kurve {
                format!("<svg width='100' height='80' viewBox='0 0 {} {}'><path d='{}' fill='none' stroke='#00788c' stroke-width='{}'/></svg>Gerade {gerade} · Bogen {bogen}",rechteck[2]+20.,rechteck[3]+20.,k.svg(),form.diameter)
            } else {
                format!("<svg width='100' height='58' viewBox='0 0 100 58'><rect x='14' y='7' width='72' height='44' rx='6' fill='none' stroke='#112033' stroke-width='2'/><text x='50' y='25' text-anchor='middle' font-size='12'>{}</text><text x='50' y='40' text-anchor='middle' font-size='12'>↕ {}</text></svg>",groesse(0),groesse(1))
            };
            let length = |n: u64| {
                row["cutLength"]
                    .as_f64()
                    .map(|x| format!("{:.2}", x * n as f64))
                    .unwrap_or("offen".into())
            };
            if !csv {
                write!(out,"<tr><td>{}</td><td>{}</td><td>{count}</td><td>{} / {}</td><td>{} × {} / {}{skizze}</td><td>{} / {} / {anker}</td><td>{} / {}</td></tr>",html(mark),html(zone),html(&form.steel),form.diameter,groesse(0),groesse(1),opt(form.radius),html(&info),zugabe,length(1),length(count)).unwrap();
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
                        mark.into(),
                        zone.into(),
                        id.into(),
                        x,
                        lock.into(),
                        form.steel.clone(),
                        form.diameter.to_string(),
                        groesse(0),
                        groesse(1),
                        opt(form.radius),
                        info.clone(),
                        zugabe.clone(),
                        gerade.clone(),
                        bogen.clone(),
                        anker.clone(),
                        length(1),
                        row["shapeHash"].as_str().unwrap().into(),
                        status.into(),
                        lage.as_ref().map(|l| l.name.to_owned()).unwrap_or_default(),
                        lage.as_ref()
                            .and_then(|l| l.storey.token.clone())
                            .unwrap_or_default(),
                        lage.as_ref()
                            .and_then(|l| l.storey.ffb_mm)
                            .map(|n| n.to_string())
                            .unwrap_or_default(),
                        t.axis_mm[0][2].to_string(),
                        t.axis_mm[1][2].to_string(),
                        lage.as_ref()
                            .map_or(
                                if q.fixture_only {
                                    "Test"
                                } else {
                                    "Z manuell absolut"
                                },
                                |l| l.source,
                            )
                            .to_owned(),
                        format!("{:.3}", bar["anchorMm"][2].as_f64().unwrap()),
                        lage.as_ref()
                            .and_then(|l| l.storey.ffb_mm)
                            .map(|n| {
                                format!("{:.3}", bar["anchorMm"][2].as_f64().unwrap() - n as f64)
                            })
                            .unwrap_or_default(),
                    ];
                    out += &cells.iter().map(|s| zelle(s)).collect::<Vec<_>>().join(";");
                    out += "\r\n";
                } else {
                    write!(
                        positions,
                        "<tr><td>{}</td><td>{}</td><td>{x}</td><td>{lock}</td></tr>",
                        html(&format!("{id} · {mark}")),
                        html(zone)
                    )
                    .unwrap()
                }
            }
        }
        if !csv {
            out+="</table><p>Listenskizzen ohne Maßstab. Geometrisch erfasste Haken zählen mit ihren tatsächlichen Bogen- und Geradenlängen. Pauschale Zugaben sind nur Rechenwerte ohne Hakenführung. Verankerungsvorgaben sind getrennte Angaben.</p><h3>Längsstäbe</h3>";
            for (id, x, y, d) in &b.longitudinal_mm {
                write!(out, "<p>{} · Ø {d} · X {x} · Y {y}</p>", html(id)).unwrap()
            }
            write!(out,"<h3>Bügelpositionen</h3><table><thead><tr><th>Kennung · Marke</th><th>Zone</th><th>Achse</th><th>Bindung</th></tr></thead>{positions}</table></section>").unwrap();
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
