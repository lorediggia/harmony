use crate::theme::{card, hover, ink, text, BG, LINE, MUTED, PANEL, SURFACE, TEXT};
use crate::theory::{Palette, Theory, CHROMATIC, NOTE_NAMES};
use crate::voicings::{lowest_fret, Voicing, OPEN_FREQS, OPEN_NOTES};
use eframe::egui::{pos2, vec2, Rect, RichText, ScrollArea, Sense, Stroke, Ui};

const FRETS: usize = 24;

pub fn fretboard(ui: &mut Ui, theory: &Theory, voicing: Option<&Voicing>, palette: &Palette) -> Option<f32> {
    let area = ui.available_rect_before_wrap();
    let gap = (area.height() / 7.0).clamp(24.0, 46.0);
    let nut = area.left() + 36.0;
    let board = Rect::from_center_size(area.center(), vec2(0.0, gap * 5.0));
    let (top, bottom) = (board.top(), board.bottom());
    let fret_x = |fret: usize| nut + (area.right() - nut) / 0.75 * (1.0 - 2f32.powf(-(fret as f32) / 12.0));
    let string_y = |string: usize| bottom - string as f32 * gap;
    let p = ui.painter();

    p.rect_filled(Rect::from_x_y_ranges(nut..=area.right(), top - gap / 2.0..=bottom + gap / 2.0), 6.0, PANEL);
    for fret in 1..=FRETS {
        p.vline(fret_x(fret), top..=bottom, Stroke::new(1.5, LINE));
        let x = (fret_x(fret - 1) + fret_x(fret)) / 2.0;
        let inlays: &[f32] = match fret % 12 {
            0 => &[1.5, 3.5],
            3 | 5 | 7 | 9 => &[2.5],
            _ => continue,
        };
        for row in inlays {
            p.circle_filled(pos2(x, top + row * gap), 6.0, LINE);
        }
        text(p, pos2(x, bottom + gap / 2.0 + 14.0), fret, 11.0, MUTED);
    }
    p.vline(nut, top..=bottom, Stroke::new(5.0, MUTED));
    for string in 0..6 {
        p.hline(nut - 30.0..=area.right(), string_y(string), Stroke::new(3.5 - string as f32 * 0.5, MUTED.gamma_multiply(0.6)));
    }

    let notes = theory.notes();
    let mut clicked = None;
    for string in 0..6 {
        for fret in 0..=FRETS {
            let note = (OPEN_NOTES[string] + fret) % 12;
            if !voicing.map_or(notes.contains(&note), |v| v[string] == Some(fret as u8)) {
                continue;
            }
            let (x, width) = match fret {
                0 => (nut - 20.0, 24.0),
                _ => ((fret_x(fret - 1) + fret_x(fret)) / 2.0, fret_x(fret) - fret_x(fret - 1)),
            };
            let pos = pos2(x, string_y(string));
            let resp = ui.interact(Rect::from_center_size(pos, vec2(width, gap * 0.8)), ui.id().with((string, fret)), Sense::click());
            let color = hover(if theory.scale == CHROMATIC { LINE } else { palette[note] }, &resp);
            let radius = (width / 2.0 - 1.0).min(13.0);
            ui.painter().circle(pos, radius, color, Stroke::new(1.0, BG));
            text(ui.painter(), pos, NOTE_NAMES[note], radius * 0.9, ink(color));
            if resp.clicked() {
                clicked = Some(OPEN_FREQS[string] * 2f32.powf(fret as f32 / 12.0));
            }
        }
    }
    clicked
}

pub fn voicing_list(ui: &mut Ui, voicings: &[Voicing], selected: &mut Option<usize>, palette: &Palette) {
    if voicings.is_empty() {
        ui.label(RichText::new("No voicing found.").color(MUTED));
        return;
    }
    ScrollArea::horizontal().show(ui, |ui| {
        ui.horizontal(|ui| {
            for (i, voicing) in voicings.iter().enumerate() {
                let active = *selected == Some(i);
                if diagram(ui, voicing, active, palette) {
                    *selected = (!active).then_some(i);
                }
            }
        });
    });
}

fn diagram(ui: &mut Ui, voicing: &Voicing, active: bool, palette: &Palette) -> bool {
    const ROWS: u8 = 5;
    let low = lowest_fret(voicing);
    let title = if low == 0 { "Open".into() } else { format!("Fret {low}") };
    let resp = card(ui, vec2(132.0, 190.0), if active { LINE } else { SURFACE }, &title);
    let p = ui.painter();
    text(p, resp.rect.center_top() + vec2(0.0, 18.0), title, 13.0, TEXT);

    let grid = Rect::from_min_max(resp.rect.min + vec2(21.0, 54.0), resp.rect.max - vec2(21.0, 14.0));
    let (dx, dy) = (grid.width() / 5.0, grid.height() / ROWS as f32);
    let line = Stroke::new(1.0, MUTED.gamma_multiply(0.6));
    for row in 0..=ROWS {
        p.hline(grid.x_range(), grid.top() + row as f32 * dy, line);
    }
    if low <= 1 {
        p.hline(grid.x_range(), grid.top(), Stroke::new(3.0, TEXT));
    }
    for (string, fret) in voicing.iter().enumerate() {
        let x = grid.left() + string as f32 * dx;
        p.vline(x, grid.y_range(), line);
        let above = pos2(x, grid.top() - 11.0);
        match *fret {
            None => text(p, above, "×", 14.0, MUTED),
            Some(0) => drop(p.circle_stroke(above, 4.0, Stroke::new(1.2, TEXT))),
            Some(fret) => {
                let y = grid.top() + ((fret - low.max(1)) as f32 + 0.5) * dy;
                p.circle_filled(pos2(x, y), 7.0, palette[(OPEN_NOTES[string] + fret as usize) % 12]);
            }
        }
    }
    resp.clicked()
}
