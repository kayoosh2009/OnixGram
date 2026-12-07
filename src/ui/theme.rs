use eframe::egui::{self, Color32, Rounding, Stroke};

pub fn apply_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();

    // Чистый OLED черный фон
    visuals.panel_fill = Color32::from_rgb(10, 10, 10);
    visuals.window_fill = Color32::from_rgb(10, 10, 10);
    visuals.faint_bg_color = Color32::from_rgb(18, 18, 18);
    visuals.extreme_bg_color = Color32::from_rgb(14, 14, 14);

    visuals.override_text_color = Some(Color32::WHITE);

    // Скругления и интерактивные кнопки
    visuals.widgets.noninteractive.rounding = Rounding::same(8.0);
    visuals.widgets.inactive.rounding = Rounding::same(8.0);
    visuals.widgets.inactive.bg_fill = Color32::from_rgb(22, 22, 22);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(45, 45, 45));

    visuals.widgets.hovered.rounding = Rounding::same(8.0);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(35, 35, 35);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);

    visuals.widgets.active.rounding = Rounding::same(8.0);
    visuals.widgets.active.bg_fill = Color32::WHITE;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::BLACK);

    ctx.set_visuals(visuals);
}