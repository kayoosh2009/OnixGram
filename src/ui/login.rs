use eframe::egui::{self, Color32, RichText, Vec2};
use crate::OnixGramApp;

fn render_logo(ui: &mut egui::Ui) {
    ui.vertical_centered(|ui| {
        ui.add_space(35.0);
        if std::path::Path::new("assets/icons/logo.png").exists() {
            ui.add(egui::Image::new("file://assets/icons/logo.png").max_size(Vec2::new(72.0, 72.0)));
        } else {
            ui.label(RichText::new("◈").size(52.0).color(Color32::WHITE));
        }

        ui.add_space(10.0);
        ui.heading(RichText::new("OnixGram").size(24.0).strong().color(Color32::WHITE));
        ui.label(RichText::new("Private & Lightweight Messenger").weak().size(13.0));
    });
}

pub fn render_phone(app: &mut OnixGramApp, ctx: &egui::Context) {
    egui::CentralPanel::default().show(ctx, |ui| {
        render_logo(ui);
        ui.add_space(25.0);

        ui.vertical_centered(|ui| {
            ui.label(RichText::new("Your Phone Number").strong().size(17.0));
            ui.label(RichText::new("Please confirm your country code and enter your phone number").weak().size(12.0));
            ui.add_space(22.0);

            // Четкий ряд с видимыми контрастными рамками
            ui.horizontal(|ui| {
                ui.add_space((ui.available_width() - 320.0).max(0.0) / 2.0);

                // Поле кода страны с четкой границей
                egui::Frame::none()
                    .fill(Color32::from_rgb(22, 22, 22))
                    .stroke(egui::Stroke::new(1.0, Color32::from_rgb(60, 60, 60)))
                    .rounding(8.0)
                    .inner_margin(egui::Margin::symmetric(6.0, 6.0))
                    .show(ui, |ui| {
                        ui.add_sized(
                            [65.0, 30.0],
                            egui::TextEdit::singleline(&mut app.country_code)
                                .font(egui::FontId::proportional(16.0))
                                .horizontal_align(egui::Align::Center),
                        );
                    });

                ui.add_space(8.0);

                // Поле номера телефона с четкой границей
                egui::Frame::none()
                    .fill(Color32::from_rgb(22, 22, 22))
                    .stroke(egui::Stroke::new(1.0, Color32::from_rgb(60, 60, 60)))
                    .rounding(8.0)
                    .inner_margin(egui::Margin::symmetric(10.0, 6.0))
                    .show(ui, |ui| {
                        ui.add_sized(
                            [225.0, 30.0],
                            egui::TextEdit::singleline(&mut app.phone_number)
                                .font(egui::FontId::proportional(16.0))
                                .hint_text("Phone number"),
                        );
                    });
            });

            ui.add_space(24.0);
            let next_btn = egui::Button::new(RichText::new("Next").strong().size(15.0).color(Color32::BLACK))
                .fill(Color32::WHITE)
                .rounding(8.0);

            if ui.add_sized([320.0, 42.0], next_btn).clicked() {
                app.send_phone_number();
            }

            render_status(ui, &app.status_log);
        });
    });
}

pub fn render_code(app: &mut OnixGramApp, ctx: &egui::Context) {
    egui::CentralPanel::default().show(ctx, |ui| {
        render_logo(ui);
        ui.add_space(25.0);

        ui.vertical_centered(|ui| {
            ui.label(RichText::new("Check Your Telegram").strong().size(17.0));
            ui.label(RichText::new("We've sent the code to your other device").weak().size(12.0));
            ui.add_space(24.0);

            // Обрабатываем ввод 5 цифр
            let chars: Vec<char> = app.auth_code.chars().collect();

            // Рисуем 5 красивых кубиков Telegram с яркой подсветкой
            ui.horizontal(|ui| {
                ui.add_space((ui.available_width() - (5.0 * 52.0 + 4.0 * 8.0)).max(0.0) / 2.0);

                for i in 0..5 {
                    let ch_text = chars.get(i).map(|c| c.to_string()).unwrap_or_default();
                    let is_active = chars.len() == i;

                    let stroke_color = if is_active {
                        Color32::WHITE
                    } else if !ch_text.is_empty() {
                        Color32::from_rgb(120, 120, 120)
                    } else {
                        Color32::from_rgb(45, 45, 45)
                    };

                    egui::Frame::none()
                        .fill(Color32::from_rgb(20, 20, 20))
                        .stroke(egui::Stroke::new(1.5, stroke_color))
                        .rounding(10.0)
                        .show(ui, |ui| {
                            ui.allocate_ui(Vec2::new(52.0, 60.0), |ui| {
                                ui.vertical_centered(|ui| {
                                    ui.add_space(14.0);
                                    ui.label(RichText::new(ch_text).strong().size(26.0).color(Color32::WHITE));
                                });
                            });
                        });

                    if i < 4 {
                        ui.add_space(8.0);
                    }
                }
            });

            // Невидимое поле, которое ловит клавиатуру и исключает вылеты AccessKit
            ui.add_space(12.0);
            let prev_len = app.auth_code.len();
            ui.add(
                egui::TextEdit::singleline(&mut app.auth_code)
                    .hint_text("Type 5-digit code here")
                    .horizontal_align(egui::Align::Center)
            );

            // Ограничиваем 5 цифрами и авто-отправляем при заполнении
            app.auth_code.retain(|c| c.is_ascii_digit());
            if app.auth_code.len() > 5 {
                app.auth_code.truncate(5);
            }

            if prev_len < 5 && app.auth_code.len() == 5 {
                app.send_auth_code();
            }

            ui.add_space(20.0);
            let confirm_btn = egui::Button::new(RichText::new("Confirm").strong().size(15.0).color(Color32::BLACK))
                .fill(Color32::WHITE)
                .rounding(8.0);

            if ui.add_sized([290.0, 40.0], confirm_btn).clicked() {
                app.send_auth_code();
            }

            render_status(ui, &app.status_log);
        });
    });
}

pub fn render_password(app: &mut OnixGramApp, ctx: &egui::Context) {
    egui::CentralPanel::default().show(ctx, |ui| {
        render_logo(ui);
        ui.add_space(35.0);

        ui.vertical_centered(|ui| {
            ui.set_max_width(320.0);
            ui.label(RichText::new("Two-Step Verification").strong().size(15.0));

            if !app.password_hint.is_empty() {
                ui.add_space(6.0);
                ui.label(
                    RichText::new(format!("Hint: \"{}\"", app.password_hint))
                        .italics()
                        .color(Color32::LIGHT_GRAY)
                        .size(13.0),
                );
            }

            ui.add_space(8.0);
            ui.add_sized(
                [320.0, 38.0],
                egui::TextEdit::singleline(&mut app.password_2fa).password(true).hint_text("Enter 2FA password"),
            );

            ui.add_space(14.0);
            if ui.add_sized([320.0, 40.0], egui::Button::new("Sign In")).clicked() {
                app.send_password_2fa();
            }

            render_status(ui, &app.status_log);
        });
    });
}

fn render_status(ui: &mut egui::Ui, status: &str) {
    ui.add_space(25.0);
    ui.label(RichText::new(format!("Status: {}", status)).weak().size(11.0));
}