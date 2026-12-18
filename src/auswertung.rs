//! Fachliche Übersicht aus den tatsächlich geladenen Zeichenobjekten.
use crate::{
    anzeige::{band, zahl},
    design::{sem, txt, TEAL},
    plan::Plan,
};
use eframe::egui::*;
use serde::Serialize;

#[derive(Serialize, Debug)]
pub struct Zeile {
    ebene: String,
    werte: [String; 3],
}
pub const SPALTEN: [&str; 3] = ["Wände", "Wandachsen", "Maße"];
const EINHEIT: [&str; 3] = ["", " m", ""];
pub fn gruppieren(p: &Plan) -> Vec<Zeile> {
    let mut daten = vec![[0.0; 3]; p.ebenen.len()];
    for t in &p.teile {
        let delta = match t.art.as_str() {
            "Wand" => [1., t.laenge(), 0.],
            "Sonderwand · Bezugsachse" => {
                let c = t.laenge();
                let l = p
                    .koerper
                    .iter()
                    .find(|k| k.token.as_ref() == Some(&t.token))
                    .and_then(|k| k.daten["bow"].as_f64())
                    .filter(|b| c > 0. && b.abs() <= 0.49 * c)
                    .map(|b| {
                        if b.abs() < 1e-8 {
                            c
                        } else {
                            (2. * b / c).atan() * (c * c + 4. * b * b) / (2. * b)
                        }
                    });
                [1., l.unwrap_or(f64::NAN), 0.]
            }
            "Maß" => [0., 0., 1.],
            _ => [0.; 3],
        };
        for (sum, v) in daten[t.geschoss].iter_mut().zip(delta) {
            *sum += v;
        }
    }
    daten
        .into_iter()
        .zip(&p.ebenen)
        .map(|(d, e)| Zeile {
            ebene: e.clone(),
            werte: std::array::from_fn(|i| {
                if !d[i].is_finite() {
                    return "offen".into();
                }
                format!(
                    "{}{}",
                    zahl(d[i], if EINHEIT[i].is_empty() { 0 } else { 2 }),
                    EINHEIT[i]
                )
            }),
        })
        .collect()
}
pub fn zeigen(ui: &mut Ui, p: &Plan) -> Option<usize> {
    band(ui, "Bauteilbezug für die Detailplanung");
    ui.label(txt("Die Achslängen sind keine Stahllängen"));
    let mut ziel = None;
    let zeilen = gruppieren(p);
    ScrollArea::both()
        .max_height(240.)
        .id_salt("daten-pro-geschoss")
        .show(ui, |ui| {
            Grid::new("fachliste")
                .num_columns(4)
                .min_col_width(68.)
                .spacing(vec2(18., 7.))
                .striped(true)
                .show(ui, |ui| {
                    ui.label(txt("Geschoss"));
                    for s in SPALTEN {
                        ui.label(txt(s));
                    }
                    ui.end_row();
                    for (i, d) in zeilen.iter().enumerate() {
                        if ui
                            .button(RichText::new(&d.ebene).font(sem(13.)).color(TEAL))
                            .on_hover_text("Geschoss im Modell öffnen")
                            .clicked()
                        {
                            ziel = Some(i);
                        }
                        for s in &d.werte {
                            ui.label(s);
                        }
                        ui.end_row();
                    }
                });
        });
    ui.label(txt("Ein Geschoss öffnet den zugehörigen Grundriss."));
    ziel
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gruppierung_mit_leerem_geschoss() {
        let mut p = Plan::beispiel();
        p.ebenen.push("DG".to_string());
        for v in &mut p.teile {
            v.art = "Wand".into();
        }
        let rows = gruppieren(&p);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[2].ebene, "DG");
        assert!(rows[2].werte.iter().all(|s| s.starts_with('0')));
        assert_eq!(
            &rows[0].werte[0],
            &format!(
                "{}{}",
                p.teile.iter().filter(|v| v.geschoss == 0).count(),
                EINHEIT[0]
            )
        );
    }
}
