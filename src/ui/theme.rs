use eframe::egui::{self, Color32, Rounding, Stroke};

pub fn apply_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();

    // Глубокий темный фон Telegram Desktop
    visuals.panel_fill = Color32::from_rgb(14, 18, 22);
    visuals.window_fill = Color32::from_rgb(14, 18, 22);
    visuals.faint_bg_color = Color32::from_rgb(21, 26, 33);
    visuals.extreme_bg_color = Color32::from_rgb(10, 13, 16);

    visuals.override_text_color = Some(Color32::from_rgb(245, 245, 245));

    // Скругления и кнопки Telegram Blue
    visuals.widgets.noninteractive.rounding = Rounding::same(8.0);
    
    visuals.widgets.inactive.rounding = Rounding::same(8.0);
    visuals.widgets.inactive.bg_fill = Color32::from_rgb(24, 30, 37);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(38, 46, 56));

    visuals.widgets.hovered.rounding = Rounding::same(8.0);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(34, 43, 54);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(42, 171, 238));

    visuals.widgets.active.rounding = Rounding::same(8.0);
    visuals.widgets.active.bg_fill = Color32::from_rgb(42, 171, 238);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);

    ctx.set_visuals(visuals);
}