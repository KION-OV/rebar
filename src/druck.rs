//! A3 quer mit einer SVG-Einheit je Papiermillimeter.
use crate::{
    ausgabe::html,
    entwurf::Stand,
    fach::{Feld, Layout},
    plan::Plan,
};
use serde_json::Value;
use std::fmt::Write;

pub fn blaetter(
    p: &Plan,
    s: &Stand,
    f: &Feld,
    z: &Layout,
    payload: &Value,
) -> Result<String, String> {
    let n = s
        .blatt
        .massstab
        .trim()
        .parse::<i32>()
        .ok()
        .filter(|n| (1..=500).contains(n))
        .ok_or("Maßstabsnenner von 1 bis 500 eingeben.")?;
    let q = &f.quelle;
    let v = &f.entwurf;
    let t = &q.plan;
    let m = n as f64;
    let len = q.laenge();
    let height = t
        .sections_mm
        .iter()
        .map(|a| a[2])
        .chain([t.section_mm[1]])
        .max()
        .unwrap();
    let width = t
        .sections_mm
        .iter()
        .map(|a| a[1])
        .chain([t.section_mm[0]])
        .max()
        .unwrap();
    if height > 155 * n || width > 306 * n {
        return Err(format!(
            "{} · Querschnitt zu groß. Maßstabsnenner mindestens {} wählen.",
            t.member_id,
            ((height + 154) / 155).max((width + 305) / 306)
        ));
    }
    let span = 338 * n;
    let mut pages = vec![];
    let mut stations = vec![0, len];
    stations.extend(t.sections_mm.iter().map(|r| r[0]));
    for i in 0..=v.zones.len() {
        let (_, _, b) = f.bereich(v, i);
        stations.extend([b.start, b.end]);
    }
    stations.sort();
    stations.dedup();
    for start in (0..len).step_by(span as usize) {
        let end = (start + span).min(len);
        let at = |x: i32| 26. + (x - start) as f64 / m;
        let right = at(end);
        let mut page=format!("<text x='10' y='27' font-size='5'>Längsansicht · abgewickelt · Station {start}–{end} mm · Gesamtlänge {len} mm</text>");
        let mut xs = vec![start, end];
        xs.extend(stations.iter().copied().filter(|x| *x > start && *x < end));
        xs.sort();
        let path = xs
            .iter()
            .rev()
            .map(|&x| format!("{} {}", at(x), 55. + q.schnitt(x)[1] as f64 / m))
            .collect::<Vec<_>>()
            .join(" L");
        write!(
            page,
            "<path d='M26 55 H{right} L{path} Z' fill='#eef3f6' stroke='#123' stroke-width='.3'/>"
        )
        .unwrap();
        for (_, _, y, d) in &q.structure.longitudinal_mm {
            write!(
                page,
                "<path d='M26 {} H{right}' stroke='#152c40' stroke-width='{}'/>",
                55. + *y as f64 / m,
                *d as f64 / m
            )
            .unwrap()
        }
        for (&x, &(i, r)) in z.stellen.range(start..=end) {
            let (_, lager, b) = f.bereich(v, i);
            let col = if lager { "#923e0b" } else { "#006b79" };
            write!(
                page,
                "<path d='M{} {} V{}' stroke='{col}' stroke-width='{}'/>",
                at(x),
                55. + r[1] as f64 / m,
                55. + r[3] as f64 / m,
                b.diameter as f64 / m
            )
            .unwrap();
        }
        let mut last = -12.;
        for pair in xs.windows(2) {
            let (a, b) = (at(pair[0]), at(pair[1]));
            write!(page,"<path d='M{a} 52 V42 M{a} 45 H{b} M{b} 42 V52' stroke='#123' stroke-width='.2' fill='none'/>").unwrap();
            if b - a > 14. {
                write!(
                    page,
                    "<text x='{}' y='43' text-anchor='middle'>{}</text>",
                    (a + b) / 2.,
                    pair[1] - pair[0]
                )
                .unwrap()
            }
            if a - last > 16. && right - a > 15. {
                write!(
                    page,
                    "<text x='{a}' y='36' text-anchor='middle'>{}</text>",
                    pair[0]
                )
                .unwrap();
                last = a
            }
        }
        write!(page,"<text x='{right}' y='36' text-anchor='middle'>{end}</text><path d='M26 217 V224 M26 221 H{right} M{right} 217 V224' fill='none' stroke='#123' stroke-width='.25'/><text x='{}' y='229' text-anchor='middle'>Blattabschnitt {} mm</text><text x='10' y='237'>Feldbügel in Petrol · Auflager in Braun · Achsmaße ab Trägeranfang · Fortsetzung nach Station</text>",(26.+right)/2.,end-start).unwrap();
        pages.push(page)
    }
    // Ein maßstäblicher Schnitt je tatsächlich vorkommender Biegeform und Bereich.
    let cols = (366 / (width / n + 75)).clamp(1, 4) as usize;
    let mut cuts = String::new();
    let mut count = 0;
    let mut bars = payload["bars"].as_array().unwrap().iter();
    for row in payload["schedule"].as_array().unwrap() {
        let qty = row["count"].as_u64().unwrap() as usize;
        let bar = bars.next().unwrap();
        if qty > 1 {
            bars.nth(qty - 2);
        }
        let x = bar["axisMm"].as_i64().unwrap() as i32;
        let (i, r) = z.stellen[&x];
        let (area, _, form) = f.bereich(v, i);
        let curve = form
            .kurve(r)
            .map_err(|e| format!("{} · {} bei {x} mm · {e}", t.member_id, area))?;
        let mark = html(row["mark"].as_str().unwrap());
        let [w, h] = q.schnitt(x);
        let (ww, hh) = (w as f64 / m, h as f64 / m);
        let col = count % cols;
        let left = 12. + col as f64 * 366. / cols as f64 + 19.;
        let hooks = form.haken.as_ref().unwrap();
        let [al, rl, ll] = hooks.links;
        let [ar, rr, lr] = hooks.rechts;
        let path = curve.svg();
        write!(cuts,"<g transform='translate({left} 52)'><text x='-14' y='-24' font-size='4.4' font-weight='bold'>S{} · {mark} · Ø {} · {qty} St.</text><text x='-14' y='-18'>Station {x} mm · {}</text><path d='M0 -2 V-10 M0 -7 H{ww} M{ww} -10 V-2 M-2 0 H-10 M-7 0 V{hh} M-10 {hh} H-2' fill='none' stroke='#123' stroke-width='.2'/><text x='{}' y='-9' text-anchor='middle'>{w}</text><text transform='translate(-9 {}) rotate(-90)' text-anchor='middle'>{h}</text><g transform='scale({})'><rect width='{w}' height='{h}' stroke='#123' stroke-width='{}' fill='none'/><path d='{path}' stroke='#006b79' stroke-width='{}' fill='none'/></g>",count+1,form.diameter,html(&area.chars().take(12).collect::<String>()),ww/2.,hh/2.,1./m,0.25*m,form.diameter).unwrap();
        for (_, a, b, d) in &q.structure.longitudinal_mm {
            write!(
                cuts,
                "<circle cx='{}' cy='{}' r='{}' fill='#123'/>",
                *a as f64 / m,
                *b as f64 / m,
                *d as f64 / (2. * m)
            )
            .unwrap()
        }
        write!(cuts,"<text x='-14' y='163'>Achse {} × {} · R {}</text><text x='-14' y='169'>L {al}° R{rl} +{ll} · R {ar}° R{rr} +{lr}</text><text x='-14' y='175'>Bogen {:.2} · Gerade {:.2}</text><text x='-14' y='181'>Einzellänge {:.2} mm</text></g>",r[2]-r[0],r[3]-r[1],form.radius.unwrap(),curve.bogen_mm,curve.gerade_mm,curve.laenge()).unwrap();
        count += 1;
        if count % cols == 0 {
            pages.push(std::mem::take(&mut cuts))
        }
    }
    if !cuts.is_empty() {
        pages.push(cuts)
    }
    let mut out=String::from("<style>.blatt{width:390mm;height:265mm;break-before:page;break-after:page;break-inside:avoid;margin:0 auto}.blatt svg{width:390mm;height:265mm;max-height:none;display:block}@media print{html,body{width:392mm;max-width:none;padding:0;margin:0}}</style>");
    let lage = p
        .lage(f)
        .map(|l| {
            format!(
                "{} · FFB {} · {} · Z {} / {} mm",
                l.name,
                l.storey.ffb_mm.map_or("offen".into(), |z| z.to_string()),
                l.source,
                l.z_mm[0],
                l.z_mm[1]
            )
        })
        .unwrap_or_else(|| format!("Z {} / {} mm", t.axis_mm[0][2], t.axis_mm[1][2]));
    let lage = html(&lage);
    for (i, content) in pages.iter().enumerate() {
        write!(out,"<div class='blatt'><svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 390 265' font-family='Arial,sans-serif' font-size='3.4' fill='#142c40'><rect x='1' y='1' width='388' height='263' stroke='#123' stroke-width='.35' fill='none'/><text x='9' y='12' font-size='5' font-weight='bold'>{} · {} · {} / {}</text><text x='295' y='12'>Blatt {} / {} · A3 quer · M 1:{n}</text><path d='M1 17 H389 M1 242 H389' stroke='#123' stroke-width='.3'/>{content}<path d='M10 250 V258 M10 254 H110 M110 250 V258' stroke='#123' stroke-width='.3'/><text x='60' y='249' text-anchor='middle'>Kontrollmaß 100 mm</text><text x='120' y='247' font-size='3'>{lage}</text><text x='120' y='252'>Druck 100 % · keine Seitenanpassung · Maße in mm · Prüfentwurf ohne Fertigungsfreigabe</text><text x='120' y='258'>{} · {} · {} · {}</text></svg></div>",html(&p.name),html(&t.member_id),html(&s.blatt.nummer),html(&s.blatt.index),i+1,pages.len(),html(&s.blatt.land),html(&s.blatt.bundesland),html(&s.blatt.datum),html(&s.blatt.zeichner)).unwrap();
    }
    Ok(out)
}
