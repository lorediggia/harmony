use crate::theme::{hover, ink, text, BG};
use crate::theory::{Palette, Theory, CHROMATIC, NOTE_NAMES};
use eframe::egui::{lerp, pos2, vec2, Color32, Rect, Rounding, ScrollArea, Sense, Stroke, Ui};

const KEY_RATIO: f32 = 5.8;

#[derive(Clone, Copy, serde::Deserialize, serde::Serialize)]
pub struct View {
    pub zoom: f32,
    pub center: f32,
}

pub fn keyboard(ui: &mut Ui, view: &mut View, theory: &Theory, palette: &Palette) -> Option<f32> {
    let area = ui.available_rect_before_wrap();
    if ui.rect_contains_pointer(area) {
        view.zoom = (view.zoom + ui.input(|i| i.zoom_delta()).ln()).clamp(0.0, 1.0);
    }
    let fit = area.width() / 52.0;
    let w = lerp(fit..=fit.max((area.height() - 16.0) / KEY_RATIO), view.zoom);
    let width = w * 52.0;

    let scroll = ScrollArea::horizontal()
        .horizontal_scroll_offset((view.center * width - area.width() / 2.0).max(0.0))
        .show(ui, |ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(width, area.height()), Sense::hover());
            keys(ui, rect, w, theory, palette)
        });
    view.center = (scroll.state.offset.x + area.width() / 2.0) / width;
    scroll.inner
}

fn keys(ui: &mut Ui, area: Rect, w: f32, theory: &Theory, palette: &Palette) -> Option<f32> {
    let h = w * KEY_RATIO;
    let top = area.center().y - h / 2.0;
    let notes = theory.notes();
    let mut clicked = None;

    for black in [false, true] {
        let mut x = area.left();
        for key in 0..88 {
            let note = (key + 9) % 12;
            let is_black = NOTE_NAMES[note].ends_with('#');
            let left = x;
            if !is_black {
                x += w;
            }
            if is_black != black {
                continue;
            }

            let (rect, natural, off) = if black {
                let size = vec2(w * 0.6, h * 0.63);
                (Rect::from_min_size(pos2(left - size.x / 2.0, top), size), Color32::from_gray(28), Color32::from_gray(18))
            } else {
                (Rect::from_min_size(pos2(left, top), vec2(w, h)), Color32::from_gray(235), Color32::from_gray(52))
            };
            let lit = theory.scale != CHROMATIC && notes.contains(&note);
            let color = if lit { palette[note] } else if theory.scale == CHROMATIC { natural } else { off };

            let resp = ui.interact(rect, ui.id().with(key), Sense::click());
            let color = hover(color, &resp);
            let rounding = Rounding { sw: 4.0, se: 4.0, ..Rounding::ZERO };
            ui.painter().rect(rect, rounding, color, Stroke::new(1.5, BG));
            if lit {
                text(ui.painter(), rect.center_bottom() - vec2(0.0, 14.0), NOTE_NAMES[note], (w * 0.4).min(14.0), ink(color));
            }
            if resp.clicked() {
                clicked = Some(27.5 * 2f32.powf(key as f32 / 12.0));
            }
        }
    }
    clicked
}
