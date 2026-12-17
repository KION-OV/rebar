//! Geometrische Bügelteilung zwischen zwei gesetzten Endachsen. Alle Längen in mm.
use crate::{anzeige::*, design::*, plan::Plan};
use eframe::egui::*;
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Fach {
    abstand: u32,
    laenge: u32,
    teilung: u32,
}
impl Default for Fach {
    fn default() -> Self {
        Self {
            abstand: 150,
            laenge: 3600,
            teilung: 20,
        }
    }
}
impl Fach {
    fn soll(&self) -> u32 {
        self.laenge.div_ceil(self.abstand)
    }
    fn ist(&self) -> f64 {
        self.laenge as f64 / self.teilung as f64
    }
    fn achse(&self, i: u32) -> f64 {
        self.laenge as f64 * i as f64 / self.teilung as f64
    }
    pub fn gueltig(&self) -> bool {
        (60..=400).contains(&self.abstand)
            && (600..=9000).contains(&self.laenge)
            && (1..=150).contains(&self.teilung)
    }
    pub fn vorschlag(&self) -> Self {
        Self {
            teilung: self.soll(),
            ..self.clone()
        }
    }
    pub fn empfehlung(&self) -> String {
        let n = self.soll();
        format!("Bei maximal {} mm zwischen den Achsen erhalte ich {n} gleich große Felder. Beide Endbügel zählen mit. Damit ergibt sich eine Stückzahl von {}.",self.abstand,n+1)
    }
    pub fn fakten(&self) -> Vec<(&'static str, String)> {
        vec![
            ("Bezug", "UZ-04".into()),
            ("Endachsen", format!("0 / {} mm", self.laenge)),
            ("Felder", self.teilung.to_string()),
            ("Vorschlag", format!("{} Bügel", self.soll() + 1)),
        ]
    }
    pub fn zeigen(&mut self, ui: &mut Ui, _: &Plan) {
        let eng = self.teilung < self.soll();
        werte(
            ui,
            &[
                ("Achslänge", format!("{} mm", zahl(self.laenge as f64, 0))),
                ("Teilung", format!("{} mm", zahl(self.ist(), 2))),
                ("Im Entwurf", format!("{} Stück", self.teilung + 1)),
                ("Ziel", format!("{} Stück", self.soll() + 1)),
            ],
        );
        band(ui, "Ansicht UZ-04 · Bügelpositionen");
        let (p, r, _) = flaeche(ui, flaechenhoehe(ui), false);
        let x0 = r.left() + 24.;
        let x1 = r.right() - 24.;
        let s = (x1 - x0) / self.laenge as f32;
        for (row, n, col, name) in [
            (0, self.teilung, if eng { WARNUNG } else { NAVY }, "Entwurf"),
            (1, self.soll(), TEAL, "Vorschlag"),
        ] {
            let h = r.height() * 0.22;
            let y = r.top() + r.height() * (0.23 + row as f32 * 0.48);
            let d = Rect::from_min_max(pos2(x0 - 8., y - h / 2.), pos2(x1 + 8., y + h / 2.));
            p.rect_filled(d, 2, Color32::from_rgb(227, 234, 240));
            p.rect_stroke(d, 2, Stroke::new(1_f32, SUB), StrokeKind::Inside);
            for yy in [d.top() + 6., d.bottom() - 6.] {
                p.line_segment(
                    [pos2(d.left() + 4., yy), pos2(d.right() - 4., yy)],
                    Stroke::new(1.7_f32, SUB),
                );
            }
            for i in 0..=n {
                let x = x0
                    + if row == 0 {
                        self.achse(i) as f32 * s
                    } else {
                        (x1 - x0) * i as f32 / n as f32
                    };
                p.line_segment(
                    [pos2(x, d.top() + 2.), pos2(x, d.bottom() - 2.)],
                    Stroke::new(2_f32, col),
                );
            }
            p.text(
                pos2(x0, d.top() - 5.),
                Align2::LEFT_BOTTOM,
                format!("{name} · {} Stück", n + 1),
                sem(12.),
                col,
            );
            p.text(
                pos2(x1, d.top() - 5.),
                Align2::RIGHT_BOTTOM,
                format!("{} × {} mm", n, zahl(self.laenge as f64 / n as f64, 2)),
                sem(12.),
                col,
            );
        }
        let y = r.bottom() - 14.;
        p.line_segment([pos2(x0, y), pos2(x1, y)], Stroke::new(1_f32, INK));
        for x in [x0, x1] {
            p.line_segment(
                [pos2(x - 3., y + 4.), pos2(x + 3., y - 4.)],
                Stroke::new(1_f32, INK),
            );
        }
        let a = pos2((x0 + x1) / 2., y);
        p.rect_filled(Rect::from_center_size(a, vec2(98., 18.)), 0, PAPER);
        p.text(
            a,
            Align2::CENTER_CENTER,
            format!("{} mm", self.laenge),
            sem(12.),
            INK,
        );
        ui.horizontal_wrapped(|ui| {
            ui.label("Achslänge");
            ui.add(
                DragValue::new(&mut self.laenge)
                    .range(600..=9000)
                    .speed(10)
                    .suffix(" mm"),
            );
            ui.label("Vorgabe ≤");
            ui.add(
                DragValue::new(&mut self.abstand)
                    .range(60..=400)
                    .speed(5)
                    .suffix(" mm"),
            );
            ui.label("Felder");
            ui.add(DragValue::new(&mut self.teilung).range(1..=150));
        });
        if eng {
            ui.colored_label(
                WARNUNG,
                "Der aktuelle Achsabstand überschreitet die Vorgabe im Beispiel.",
            );
        } else {
            ui.colored_label(GUT, "Die Teilung hält den gewählten Höchstabstand ein.");
        }
    }
}
pub fn pruefe(p: &Plan) -> String {
    format!("PLAN liefert {} Wände und {} Linien. Bauteilachsen, Deckung und Bewehrungsbedarf müssen vor einer Stahlliste mit der Fachplanung abgeglichen werden.",p.anzahl("Wand"),p.anzahl("Linie"))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn beide_endbuegel() {
        let mut f = Fach::default();
        assert_eq!(f.soll(), 24);
        let a = f.vorschlag();
        assert_eq!(a.teilung + 1, 25);
        assert_eq!(a.achse(a.teilung), 3600.);
        f.laenge += 1;
        assert_eq!(f.soll(), 25);
        assert!(f.vorschlag().ist() <= f.abstand as f64);
        f.laenge = 9000;
        f.abstand = 60;
        assert!(f.vorschlag().gueltig());
        f.teilung = 0;
        assert!(!f.gueltig());
    }
}
