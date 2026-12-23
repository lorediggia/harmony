use eframe::egui::{self, vec2, Align2, Color32, FontId, Painter, Pos2, Response, Rounding, Sense, Stroke, Ui, Vec2};

pub const BG: Color32 = Color32::from_rgb(12, 12, 15);
pub const PANEL: Color32 = Color32::from_rgb(19, 19, 23);
pub const SURFACE: Color32 = Color32::from_rgb(30, 30, 36);
pub const LINE: Color32 = Color32::from_rgb(58, 58, 68);
pub const MUTED: Color32 = Color32::from_rgb(140, 140, 152);
pub const TEXT: Color32 = Color32::from_rgb(232, 232, 238);

pub fn apply(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = vec2(12.0, 12.0);
    style.spacing.button_padding = vec2(12.0, 7.0);
    style.spacing.interact_size.y = 32.0;
    style.always_scroll_the_only_direction = true;
    for font in style.text_styles.values_mut() {
        font.size = font.size.max(14.0);
    }

    let v = &mut style.visuals;
    *v = egui::Visuals::dark();
    v.override_text_color = Some(TEXT);
    v.window_fill = PANEL;
    v.window_stroke = Stroke::new(1.0, LINE);
    v.menu_rounding = Rounding::same(8.0);
    v.selection.bg_fill = LINE;
    let w = &mut v.widgets;
    for (state, fill) in [(&mut w.inactive, SURFACE), (&mut w.hovered, LINE), (&mut w.active, LINE), (&mut w.open, LINE)] {
        state.weak_bg_fill = fill;
        state.bg_stroke = Stroke::NONE;
        state.rounding = Rounding::same(8.0);
        state.expansion = 0.0;
    }
    ctx.set_style(style);
}

pub fn fit_to_window(ctx: &egui::Context) {
    let window = ctx.screen_rect().size() * ctx.zoom_factor();
    let zoom = (window.x / 1120.0).min(window.y / 720.0).clamp(0.6, 1.5);
    ctx.set_zoom_factor((zoom * 20.0).floor() / 20.0);
}

pub fn ink(bg: Color32) -> Color32 {
    let luma = 0.299 * bg.r() as f32 + 0.587 * bg.g() as f32 + 0.114 * bg.b() as f32;
    if luma > 130.0 { Color32::BLACK } else { Color32::WHITE }
}

pub fn hover(color: Color32, resp: &Response) -> Color32 {
    let add = if resp.hovered() { 35 } else { 0 };
    Color32::from_rgb(color.r().saturating_add(add), color.g().saturating_add(add), color.b().saturating_add(add))
}

pub fn text(p: &Painter, pos: Pos2, text: impl ToString, size: f32, color: Color32) {
    p.text(pos, Align2::CENTER_CENTER, text, FontId::proportional(size), color);
}

pub fn card(ui: &mut Ui, size: Vec2, fill: Color32, label: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, label));
    ui.painter().rect_filled(rect, 10.0, hover(fill, &resp));
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}
