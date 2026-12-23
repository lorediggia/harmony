use crate::theme::{self, text, LINE, MUTED, SURFACE, TEXT};
use crate::theory::*;
use eframe::egui::{vec2, Align, ComboBox, CursorIcon, Layout, RichText, Sense, Slider, Stroke, Ui, Vec2};
use std::f32::consts::TAU;

pub fn header(ui: &mut Ui, guitar: &mut bool, zoom: &mut f32, theory: &mut Theory, show_palette: &mut bool) {
    ui.horizontal(|ui| {
        ui.label(RichText::new("Harmony").size(20.0));
        ui.add_space(12.0);
        ui.selectable_value(guitar, false, "Piano");
        ui.selectable_value(guitar, true, "Guitar");
        ui.add_space(12.0);

        let (mut root, mut scale) = (theory.root, theory.scale);
        combo(ui, "Root", 64.0, NOTE_NAMES[root], |ui| {
            for (i, name) in NOTE_NAMES.iter().enumerate() {
                ui.selectable_value(&mut root, i, *name);
            }
        });
        combo(ui, "Scale", 190.0, SCALES[scale].0, |ui| {
            for (i, (name, _)) in SCALES.iter().enumerate() {
                ui.selectable_value(&mut scale, i, *name);
            }
        });
        if (root, scale) != (theory.root, theory.scale) {
            theory.set_key(root, scale);
        }
        combo(ui, "Chord", 220.0, CHORDS[theory.chord].1, |ui| {
            let mut section = "";
            for (i, (group, name, _)) in CHORDS.iter().enumerate() {
                if *group != section {
                    section = group;
                    ui.label(RichText::new(section).color(MUTED).small());
                }
                ui.selectable_value(&mut theory.chord, i, *name);
            }
        });

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.toggle_value(show_palette, "Colors");
            if !*guitar {
                ui.spacing_mut().slider_width = 90.0;
                ui.add(Slider::new(zoom, 0.0..=1.0).show_value(false));
                ui.label(RichText::new("Zoom").color(MUTED));
            }
        });
    });
}

fn combo(ui: &mut Ui, label: &str, width: f32, selected: &str, options: impl FnOnce(&mut Ui)) {
    ui.label(RichText::new(label).color(MUTED));
    ComboBox::from_id_source(label).width(width).height(420.0).selected_text(selected).show_ui(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        options(ui)
    });
}

pub fn palette(ui: &mut Ui, palette: &mut Palette) {
    ui.horizontal(|ui| {
        for (color, name) in palette.iter_mut().zip(NOTE_NAMES) {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.label(RichText::new(name).color(MUTED));
            ui.color_edit_button_srgba(color);
            ui.add_space(6.0);
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.button("Reset").clicked() {
                *palette = DEFAULT_PALETTE;
            }
        });
    });
}

pub fn circle_of_fifths(ui: &mut Ui, theory: &mut Theory, palette: &Palette) {
    let (resp, p) = ui.allocate_painter(Vec2::splat(300.0), Sense::click());
    let center = resp.rect.center();
    let rings = [(MAJOR, 0, "", 106.0, 19.0, 14.0), (MINOR, 9, "m", 62.0, 15.0, 11.0)];

    for (.., radius, _, _) in rings {
        p.circle_stroke(center, radius, Stroke::new(1.0, LINE));
    }
    text(&p, center, NOTE_NAMES[theory.root], 24.0, TEXT);

    for (i, note) in CIRCLE_OF_FIFTHS.into_iter().enumerate() {
        let dir = Vec2::angled(i as f32 * TAU / 12.0 - TAU / 4.0);
        text(&p, center + dir * 140.0, ACCIDENTALS[i], 12.0, MUTED);

        for (scale, offset, suffix, ring, radius, size) in rings {
            let root = (note + offset) % 12;
            let pos = center + dir * ring;
            let selected = (theory.root, theory.scale) == (root, scale);
            let hovered = resp.hover_pos().is_some_and(|m| m.distance(pos) < radius);
            let fill = if selected { palette[root] } else if hovered { LINE } else { SURFACE };
            p.circle(pos, radius, fill, Stroke::new(1.0, LINE));
            text(&p, pos, format!("{}{suffix}", NOTE_NAMES[root]), size, theme::ink(fill));
            if hovered {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                if resp.clicked() {
                    theory.set_key(root, scale);
                }
            }
        }
    }
}

pub fn degrees(ui: &mut Ui, theory: &mut Theory, palette: &Palette) {
    if theory.scale == CHROMATIC {
        ui.label(RichText::new("Select a scale to see its chords.").color(MUTED));
        return;
    }
    let scale = theory.scale_notes();
    let n = scale.len();
    let width = ((ui.available_width() - 12.0 * (n - 1) as f32) / n as f32).min(150.0);

    ui.horizontal(|ui| {
        for (degree, &note) in scale.iter().enumerate() {
            let interval = |step| (scale[(degree + step) % n] + 12 - note) % 12;
            let (numeral, quality) = degree_label(degree, interval(2), interval(4));
            let name = format!("{}{quality}", NOTE_NAMES[note]);
            let active = theory.degree == Some(degree);
            let fill = if active { palette[note] } else { SURFACE };

            let resp = theme::card(ui, vec2(width, 72.0), fill, &name);
            let (center, ink) = (resp.rect.center(), theme::ink(fill));
            text(ui.painter(), center - vec2(0.0, 14.0), numeral, 13.0, if active { ink } else { MUTED });
            text(ui.painter(), center + vec2(0.0, 10.0), name, 18.0, ink);
            if resp.clicked() {
                theory.degree = (!active).then_some(degree);
            }
        }
    });
}
