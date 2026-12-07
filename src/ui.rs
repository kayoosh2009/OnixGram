use eframe::egui::{self, Color32, RichText, Rounding, Stroke, Vec2};
use crate::{AuthStep, OnixGramApp};

pub fn apply_custom_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    
    // Абсолютно черный благородный фон
    visuals.panel_fill = Color32::from_rgb(8, 8, 8);
    visuals.window_fill = Color32::from_rgb(8, 8, 8);
    visuals.faint_bg_color = Color32::from_rgb(18, 18, 18);
    visuals.extreme_bg_color = Color32::from_rgb(14, 14, 14);

    // Белый контрастный текст
    visuals.override_text_color = Some(Color32::WHITE);

    // Скругления и обводки кнопок
    visuals.widgets.noninteractive.rounding = Rounding::same(10.0);
    visuals.widgets.inactive.rounding = Rounding::same(10.0);
    visuals.widgets.inactive.bg_fill = Color32::from_rgb(22, 22, 22);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);

    visuals.widgets.hovered.rounding = Rounding::same(10.0);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(38, 38, 38);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);

    visuals.widgets.active.rounding = Rounding::same(10.0);
    visuals.widgets.active.bg_fill = Color32::WHITE;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::BLACK);

    ctx.set_visuals(visuals);
}

pub fn render_app(app: &mut OnixGramApp, ctx: &egui::Context) {
    apply_custom_theme(ctx);

    match app.auth_step {
        AuthStep::Phone => render_phone_screen(app, ctx),
        AuthStep::Code => render_code_screen(app, ctx),
        AuthStep::Password => render_password_screen(app, ctx),
        AuthStep::Chats => render_chats_screen(app, ctx),
    }
}

fn render_logo_header(ui: &mut egui::Ui) {
    ui.vertical_centered(|ui| {
        ui.add_space(30.0);
        
        // Пытаемся отобразить иконку из assets/icons/logo.png
        if std::path::Path::new("assets/icons/logo.png").exists() {
            ui.add(egui::Image::new("file://assets/icons/logo.png").max_size(Vec2::new(72.0, 72.0)));
        } else {
            // Стильная текстовая плашка-заглушка если иконку еще не положили
            ui.label(RichText::new("◈").size(48.0).color(Color32::WHITE));
        }

        ui.add_space(10.0);
        ui.heading(RichText::new("OnixGram").size(26.0).strong().color(Color32::WHITE));
        ui.label(RichText::new("Lightweight & Uncensored Telegram Client").weak().size(13.0));
    });
}

fn render_phone_screen(app: &mut OnixGramApp, ctx: &egui::Context) {
    egui::CentralPanel::default().show(ctx, |ui| {
        render_logo_header(ui);

        ui.add_space(35.0);
        ui.vertical_centered(|ui| {
            ui.set_max_width(320.0);

            ui.label(RichText::new("Your Phone Number").strong().size(14.0));
            ui.add_space(6.0);
            ui.add_sized(
                [320.0, 38.0],
                egui::TextEdit::singleline(&mut app.phone_number).hint_text("+1234567890"),
            );

            ui.add_space(15.0);
            if ui.add_sized([320.0, 40.0], egui::Button::new("Next →")).clicked() {
                app.send_phone_number();
            }

            render_footer_status(ui, &app.status_log);
        });
    });
}

fn render_code_screen(app: &mut OnixGramApp, ctx: &egui::Context) {
    egui::CentralPanel::default().show(ctx, |ui| {
        render_logo_header(ui);

        ui.add_space(35.0);
        ui.vertical_centered(|ui| {
            ui.set_max_width(320.0);

            ui.label(RichText::new("Verification Code").strong().size(14.0));
            ui.label(RichText::new("Check your other Telegram client").weak().size(12.0));
            ui.add_space(10.0);

            ui.add_sized(
                [320.0, 42.0],
                egui::TextEdit::singleline(&mut app.auth_code).hint_text("12345"),
            );

            ui.add_space(15.0);
            if ui.add_sized([320.0, 40.0], egui::Button::new("Confirm Code")).clicked() {
                app.send_auth_code();
            }

            render_footer_status(ui, &app.status_log);
        });
    });
}

fn render_password_screen(app: &mut OnixGramApp, ctx: &egui::Context) {
    egui::CentralPanel::default().show(ctx, |ui| {
        render_logo_header(ui);

        ui.add_space(35.0);
        ui.vertical_centered(|ui| {
            ui.set_max_width(320.0);

            ui.label(RichText::new("Two-Step Verification").strong().size(16.0));
            
            // Показываем подсказку пользователя, если Telegram её прислал
            if !app.password_hint.is_empty() {
                ui.add_space(6.0);
                ui.label(
                    RichText::new(format!("Hint: \"{}\"", app.password_hint))
                        .italics()
                        .color(Color32::LIGHT_GRAY)
                        .size(13.0)
                );
            }

            ui.add_space(12.0);
            ui.add_sized(
                [320.0, 38.0],
                egui::TextEdit::singleline(&mut app.password_2fa).password(true).hint_text("Enter password"),
            );

            ui.add_space(15.0);
            if ui.add_sized([320.0, 40.0], egui::Button::new("Sign In")).clicked() {
                app.send_password_2fa();
            }

            render_footer_status(ui, &app.status_log);
        });
    });
}

fn render_chats_screen(app: &mut OnixGramApp, ctx: &egui::Context) {
    // Боковая панель для списков чатов
    egui::SidePanel::left("chats_sidebar")
        .exact_width(280.0)
        .resizable(false)
        .show(ctx, |ui| {
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.heading(RichText::new("Chats").strong().size(20.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("⟳").clicked() {
                        app.refresh_chats();
                    }
                });
            });

            ui.add_space(10.0);
            ui.separator();
            ui.add_space(5.0);

            egui::ScrollArea::vertical().show(ui, |ui| {
                if app.chats.is_empty() {
                    ui.add_space(20.0);
                    ui.label(RichText::new("Loading chats...").weak());
                } else {
                    for chat in &app.chats {
                        ui.group(|ui| {
                            ui.set_width(ui.available_width());
                            ui.label(RichText::new(&chat.title).strong().size(14.0));
                            ui.label(RichText::new(&chat.last_message).weak().size(12.0));
                        });
                        ui.add_space(4.0);
                    }
                }
            });
        });

    // Центральная панель открытого диалога
    egui::CentralPanel::default().show(ctx, |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(80.0);
            ui.label(RichText::new("Select a chat to start messaging").weak().size(15.0));
        });
    });
}

fn render_footer_status(ui: &mut egui::Ui, status: &str) {
    ui.add_space(25.0);
    ui.label(RichText::new(format!("System: {}", status)).weak().size(11.0));
}