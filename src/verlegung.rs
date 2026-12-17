//! Dieselben Achsen für Modell, Schnitt, Listenzeile und Auswahl.
use crate::{
    anzeige::*,
    design::*,
    fach::{Feld, Layout, Vorgabe},
};
use eframe::egui::*;

#[derive(Default)]
pub struct Ansicht {
    tab: usize,
    auswahl: Option<i32>,
    entwurf: bool,
    winkel: f32,
    fix: i32,
}
impl Ansicht {
    pub fn zeige_entwurf(&mut self) {
        self.entwurf = true;
    }
    pub fn zeigen(&mut self, ui: &mut Ui, f: &mut Feld) -> bool {
        let q = &f.quelle;
        let s = &q.structure;
        let t = &q.plan;
        ui.horizontal_wrapped(|ui| {
            for (i, name) in ["Modell", "Schnitt", "Auszug", "Vorgabe"]
                .iter()
                .enumerate()
            {
                ui.selectable_value(&mut self.tab, i, *name);
            }
            ui.separator();
            ui.selectable_value(&mut self.entwurf, false, "Vorschau");
            ui.selectable_value(&mut self.entwurf, true, "Entwurf");
        });
        let mut export = false;
        if q.manuell() {
            ui.label(txt("Eigene Vorgabe · ohne Tragwerksfreigabe"));
        } else if !f.freigegeben() {
            ui.colored_label(WARNUNG, "STRUCT-Freigabe offen · nur lokaler Detailentwurf");
        }
        if q.fixture_only {
            ui.label(txt(
                "Testdaten · PLAN-Geometrie mit ergänzter Beispieldeckung und STRUCT-Testwerten",
            ));
        }
        ui.add_space(6.);
        let v = if self.entwurf { &f.entwurf } else { &f.eingabe };
        let alt = f.layout(&f.entwurf).expect("geprüfter Entwurf");
        let vorher = f.layout(&s.initial).expect("geprüfte Ausgangslage");
        let status = if self.entwurf {
            "Ausgangsstand"
        } else {
            "Vorschau"
        };
        match f.layout(v) {
            Err(e) => {
                ui.colored_label(RED, e);
            }
            Ok(z) => {
                werte(
                    ui,
                    &[
                        ("Feld", format!("{} mm", v.end - v.start)),
                        ("Abstände", (z.achsen.len() - 1).to_string()),
                        ("Entwurf", format!("{} Stück", alt.achsen.len())),
                        (
                            status,
                            format!(
                                "{} Stück",
                                if self.entwurf {
                                    vorher.achsen.len()
                                } else {
                                    z.achsen.len()
                                }
                            ),
                        ),
                    ],
                );
                for k in &z.konflikte {
                    ui.colored_label(RED, k);
                }
                if self.auswahl.is_some_and(|x| !z.achsen.contains(&x)) {
                    self.auswahl = None
                }
                match self.tab {
                    0 | 1 => self.zeichnen(ui, f, v, &z, &vorher),
                    2 => {
                        let [a, b, c, d] = z.rechteck;
                        ui.label(format!(
                            "Achsenmaß {} × {} mm · R {} · Haken {}",
                            c - a,
                            d - b,
                            v.radius.map(|x| x.to_string()).unwrap_or("offen".into()),
                            v.hook.as_deref().unwrap_or("offen")
                        ));
                        if let Some(len) = v.laenge(&z) {
                            ui.label(format!("Rechnerische Achslänge einschließlich Zugabe · {len:.2} mm pro Bügel · {:.2} m im Feld",len*z.achsen.len() as f64/1000.));
                        } else {
                            ui.colored_label(
                                WARNUNG,
                                "Länge offen. Radius, Hakenform und Nettozugabe prüfen.",
                            );
                        }

                        band(
                            ui,
                            "Positionen und Formen · Vergleich mit dem Ausgangsstand",
                        );
                        let added = z
                            .achsen
                            .iter()
                            .filter(|x| !vorher.achsen.contains(x))
                            .count();
                        let removed = vorher
                            .achsen
                            .iter()
                            .filter(|x| !z.achsen.contains(x))
                            .count();
                        if ui
                            .selectable_label(
                                true,
                                format!(
                                    "{}   Feld   Ø {} mm    {} → {} Stück    ·    +{} / −{}",
                                    s.mark,
                                    v.diameter,
                                    vorher.achsen.len(),
                                    z.achsen.len(),
                                    added,
                                    removed
                                ),
                            )
                            .clicked()
                        {
                            self.auswahl = None;
                            self.tab = 0
                        }
                        ui.label(format!(
                            "{} Auflagerbügel gesperrt · unverändert   {:?}",
                            s.supports_mm.len(),
                            s.supports_mm
                        ));
                        ui.label(format!(
                            "Form {} · {} · {} feste Innenachsen",
                            if f.form_id(v, &z) == f.form_id(&s.initial, &vorher) {
                                "unverändert"
                            } else {
                                "geändert"
                            },
                            v.steel,
                            v.locks.len()
                        ));
                        ui.label(txt("Achsen in mm · Eine Position im Schnitt öffnen"));
                        ScrollArea::vertical()
                            .id_salt("positionen")
                            .max_height(155.)
                            .show(ui, |ui| {
                                ui.horizontal_wrapped(|ui| {
                                    for &x in &z.achsen {
                                        let tag =
                                            if v.locks.contains(&x) || x == v.start || x == v.end {
                                                "fest "
                                            } else if !vorher.achsen.contains(&x) {
                                                "+ "
                                            } else {
                                                ""
                                            };
                                        if ui
                                            .selectable_label(
                                                self.auswahl == Some(x),
                                                format!("{tag}{x}"),
                                            )
                                            .on_hover_text(f.id(x, false))
                                            .clicked()
                                        {
                                            self.auswahl = Some(x);
                                            self.tab = 1
                                        }
                                    }
                                });
                            });
                        ui.label(format!(
                            "Entfallen · {:?}",
                            vorher
                                .achsen
                                .iter()
                                .filter(|x| !z.achsen.contains(x))
                                .collect::<Vec<_>>()
                        ));
                        if ui
                            .add_enabled(
                                f.freigegeben() && f.eingabe == f.entwurf && z.konflikte.is_empty(),
                                Button::new("PLAN-Prüfentwurf speichern …"),
                            )
                            .clicked()
                        {
                            export = true
                        }
                    }
                    _ => {}
                }
                if let Some(x) = self.auswahl {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(f.id(x, false));
                        if ui.button("Alle Feldbügel").clicked() {
                            self.auswahl = None
                        }
                        if ui.button("Als Fixpunkt vormerken").clicked() {
                            self.fix = x;
                            self.tab = 3
                        }
                    });
                }
                if v.radius.is_none() {
                    ui.colored_label(WARNUNG, "Biegeachsenradius offen. Ecken schematisch.");
                }
                if v.hook.as_ref().is_none_or(|h| h.trim().is_empty()) {
                    ui.colored_label(
                        WARNUNG,
                        "Hakenform offen. Keine Schnittlänge oder Fertigungsliste.",
                    );
                }
            }
        }
        if self.tab == 3 {
            if !t.exclusions_mm.is_empty() {
                ui.label(format!("Sperrbereiche in mm · {:?}", t.exclusions_mm));
            }
            band(ui, "Träger und Vorgabe");
            ui.label(format!(
                "{} · {} × {} mm · Länge {} mm",
                t.member_id,
                t.section_mm[0],
                t.section_mm[1],
                q.laenge()
            ));
            ui.label(format!(
                "Lokale Achse {:?} mm · Deckung links, rechts, oben, unten, Anfang, Ende {:?} mm",
                t.axis_mm, t.cover_mm
            ));
            if !q.manuell() {
                ui.label(format!(
                    "PLAN {} · Objektversion {} · STRUCT {} · {}",
                    t.release,
                    t.object_version,
                    s.design_revision,
                    s.release.as_deref().unwrap_or("Freigabe offen")
                ));
            } else {
                ui.label(format!("Eigene Vorgabe · {}", s.design_revision));
            }
            ui.label(format!(
                "Längsstäbe (Kennung, x, y ab Oberkante, Ø) in mm · {:?}",
                s.longitudinal_mm
            ));
            ui.label(txt(format!(
                "{} · {} · {}",
                q.request.model_id, q.request.operation_id, q.request.snapshot_hash
            )));
        }
        ui.separator();
        let old = f.eingabe.clone();
        let e = &mut f.eingabe;
        ui.horizontal_wrapped(|ui| {
            ui.label("Start");
            mm(ui, &mut e.start);
            ui.label("Ende");
            mm(ui, &mut e.end);
            ui.selectable_value(&mut e.maximum, false, "Exakt");
            ui.selectable_value(&mut e.maximum, true, "Höchstens");
            ui.add(
                TextEdit::singleline(&mut e.spacing)
                    .desired_width(80.)
                    .char_limit(24),
            );
        });
        if self.tab == 3 {
            ui.horizontal_wrapped(|ui| {
                ui.label("Ø");
                mm(ui, &mut e.diameter);
                ui.label("Seitlich");
                mm(ui, &mut e.shift);
                ui.label("Stahl");
                ui.add(
                    TextEdit::singleline(&mut e.steel)
                        .desired_width(80.)
                        .char_limit(40),
                );
            });
            ui.horizontal_wrapped(|ui| {
                let mut radius = e.radius.is_some();
                if ui.checkbox(&mut radius, "Biegeachsenradius").changed() {
                    e.radius = radius.then_some(0)
                }
                if let Some(n) = &mut e.radius {
                    mm(ui, n)
                }
                let mut hook = e.hook.clone().unwrap_or_default();
                if ui
                    .add(
                        TextEdit::singleline(&mut hook)
                            .desired_width(160.)
                            .hint_text("Hakenform offen")
                            .char_limit(100),
                    )
                    .changed()
                {
                    e.hook = (!hook.trim().is_empty()).then_some(hook)
                }
            });
            ui.horizontal_wrapped(|ui| {
                let mut known = e.zugabe.is_some();
                if ui
                    .checkbox(&mut known, "Nettozugabe beider Haken")
                    .changed()
                {
                    e.zugabe = known.then_some(0)
                }
                if let Some(n) = &mut e.zugabe {
                    mm(ui, n)
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.label("Innenachse");
                mm(ui, &mut self.fix);
                if ui.button("Fixieren").clicked() && !e.locks.contains(&self.fix) {
                    e.locks.push(self.fix);
                    e.locks.sort()
                }
                e.locks.retain(|x| {
                    !ui.button(format!("{x} mm ×"))
                        .on_hover_text("Fixierung lösen")
                        .clicked()
                });
            });
        }
        ui.horizontal_wrapped(|ui| {
            if ui.button("Vorschau verwerfen").clicked() {
                *e = f.entwurf.clone()
            }
            if ui
                .button(if q.manuell() {
                    "Lokale Vorgabe"
                } else {
                    "STRUCT-Vorgabe"
                })
                .clicked()
            {
                *e = s.proposal.clone()
            }
            if let Some(alt) = &f.vorher {
                if ui.button("Vorigen Stand vorschlagen").clicked() {
                    *e = alt.clone()
                }
            }
        });
        if *e != old {
            self.entwurf = false
        }
        export
    }
    fn zeichnen(&mut self, ui: &mut Ui, f: &Feld, v: &Vorgabe, z: &Layout, alt: &Layout) {
        let q = &f.quelle;
        let s = &q.structure;
        let [w, h] = q.plan.section_mm.map(|n| n as f32);
        let schnitt = self.tab == 1;
        ui.horizontal_wrapped(|ui| {
            ui.label(bold(
                format!(
                    "{} · Ø {} mm · {}–{} mm",
                    s.mark, v.diameter, v.start, v.end
                ),
                14.,
            ));
            if !schnitt {
                ui.add(
                    Slider::new(&mut self.winkel, -1.0..=1.0)
                        .show_value(false)
                        .text("Perspektive"),
                );
            }
        });
        let (p, r, resp) = flaeche(ui, flaechenhoehe(ui), false);
        if resp.dragged() && !schnitt {
            self.winkel = (self.winkel + resp.drag_delta().x / 200.).clamp(-1., 1.)
        }
        let len = q.laenge() as f32;
        let depth = 0.65 + self.winkel * 0.3;
        let scale = if schnitt {
            ((r.height() - 30.) / h).min(r.width() / w)
        } else {
            (r.width() / (len + w)).min((r.height() - 35.) / (h + w * 0.5 + len * 0.12))
        };
        let at = |a: i32, x: f32, y: f32| {
            let (x, y) = (x - w / 2., y - h / 2.);
            let a = a as f32 - len / 2.;
            r.center()
                + scale
                    * if schnitt {
                        vec2(x, y)
                    } else {
                        vec2(a + x * depth, y - x * 0.48 - a * 0.12)
                    }
        };
        let draw = |a: i32, rect: [f32; 4], radius: f32, color: Color32, d: f32| {
            let [l, t, b, u] = rect;
            let mut pts = vec![];
            for (i, (x, y)) in [
                (b - radius, u - radius),
                (l + radius, u - radius),
                (l + radius, t + radius),
                (b - radius, t + radius),
            ]
            .into_iter()
            .enumerate()
            {
                for k in 0..=6 {
                    let vec =
                        Vec2::angled((i * 6 + k) as f32 * std::f32::consts::PI / 12.) * radius;
                    pts.push(at(a, x + vec.x, y + vec.y))
                }
            }
            p.add(Shape::closed_line(
                pts,
                Stroke::new((scale * d).max(1.25), color),
            ));
        };
        let selected = self.auswahl.unwrap_or(z.achsen[0]);
        for a in if schnitt {
            vec![selected]
        } else {
            vec![0, q.laenge()]
        } {
            draw(a, [0., 0., w, h], 0., EDGE, 1.)
        }
        if !schnitt {
            for (id, von, bis) in &q.plan.exclusions_mm {
                let pts = vec![
                    at(*von, 0., 0.),
                    at(*bis, 0., 0.),
                    at(*bis, 0., h),
                    at(*von, 0., h),
                ];
                p.add(Shape::convex_polygon(
                    pts,
                    RED.linear_multiply(0.13),
                    Stroke::new(1_f32, RED),
                ));
                p.text(at(*von, 0., 0.), Align2::LEFT_BOTTOM, id, sem(11.), RED);
            }
        }
        for (id, x, y, d) in &s.longitudinal_mm {
            let col = if z.konflikte.iter().any(|k| k.contains(&format!("↔ {id} ·"))) {
                RED
            } else {
                NAVY
            };
            let pt = |a| at(a, *x as f32, *y as f32);
            if schnitt {
                p.circle_filled(pt(selected), *d as f32 * scale / 2., col);
                p.text(
                    pt(selected) + vec2(0., if *y as f32 > h / 2. { -10. } else { 10. }),
                    Align2::CENTER_CENTER,
                    id,
                    sem(11.),
                    col,
                );
            } else {
                p.line_segment(
                    [pt(0), pt(q.laenge())],
                    Stroke::new((scale * *d as f32).max(1.5), col),
                );
            }
        }
        if !schnitt {
            for &a in &s.supports_mm {
                draw(
                    a,
                    alt.rechteck,
                    s.initial.radius.unwrap_or(0) as f32,
                    SUB,
                    s.initial.diameter as f32,
                )
            }
        }
        for &a in &z.achsen {
            if schnitt && a != selected {
                continue;
            }
            let col = if !z.konflikte.is_empty() {
                RED
            } else if self.auswahl == Some(a) || v.locks.contains(&a) {
                WARNUNG
            } else {
                TEAL
            };
            draw(
                a,
                z.rechteck,
                v.radius.unwrap_or(0) as f32,
                col,
                v.diameter as f32,
            );
        }
        if !schnitt && resp.clicked() {
            if let Some(pt) = resp.interact_pointer_pos() {
                self.auswahl = z
                    .achsen
                    .iter()
                    .min_by_key(|&&a| ((at(a, w / 2., h / 2.).x - pt.x).abs() * 100.) as i32)
                    .copied()
            }
        }
        p.text(
            r.center_bottom(),
            Align2::CENTER_BOTTOM,
            if schnitt {
                format!("{w} × {h} mm · Achse {selected} mm")
            } else {
                format!(
                    "{} Feldbügel · {} Auflagerbügel",
                    z.achsen.len(),
                    s.supports_mm.len()
                )
            },
            sem(12.),
            INK,
        );
    }
}
fn mm(ui: &mut Ui, n: &mut i32) {
    ui.add(DragValue::new(n).suffix(" mm"));
}
