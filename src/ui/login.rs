use eframe::egui::{self, Color32, RichText, Vec2};
use crate::OnixGramApp;

const TELEGRAM_BLUE: Color32 = Color32::from_rgb(42, 171, 238);
const CARD_BG: Color32 = Color32::from_rgb(21, 26, 33);
const BORDER_COLOR: Color32 = Color32::from_rgb(38, 46, 56);

fn render_logo(ui: &mut egui::Ui) {
    ui.add_space(10.0);
    if std::path::Path::new("assets/icons/logo.png").exists() {
        ui.add(egui::Image::new("file://assets/icons/logo.png").max_size(Vec2::new(80.0, 80.0)));
    } else {
        ui.label(RichText::new("✈").size(56.0).color(TELEGRAM_BLUE));
    }
    ui.add_space(16.0);
    ui.heading(RichText::new("OnixGram").size(24.0).strong().color(Color32::WHITE));
    ui.label(RichText::new("Sign in to continue").size(13.0).color(Color32::from_rgb(120, 132, 148)));
}

pub fn render_phone(app: &mut OnixGramApp, ctx: &egui::Context) {
    egui::CentralPanel::default().show(ctx, |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(40.0);
            render_logo(ui);
            ui.add_space(32.0);

            // Аккуратная карточка фиксированной ширины без кривых смещений
            egui::Frame::none()
                .fill(CARD_BG)
                .stroke(egui::Stroke::new(1.0, BORDER_COLOR))
                .rounding(12.0)
                .inner_margin(24.0)
                .show(ui, |ui| {
                    ui.set_width(300.0);
                    
                    ui.label(RichText::new("Your phone number").strong().size(14.0));
                    ui.add_space(10.0);

                    // Единый монолитный бар ввода номера
                    egui::Frame::none()
                        .fill(Color32::from_rgb(14, 18, 22))
                        .stroke(egui::Stroke::new(1.0, BORDER_COLOR))
                        .rounding(8.0)
                        .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                // Код страны
                                ui.add(
                                    egui::TextEdit::singleline(&mut app.country_code)
                                        .desired_width(45.0)
                                        .frame(false)
                                        .font(egui::FontId::proportional(15.0)),
                                );

                                // Тонкий стильный вертикальный разделитель
                                ui.add_space(4.0);
                                ui.separator();
                                ui.add_space(4.0);

                                // Номер телефона
                                ui.add(
                                    egui::TextEdit::singleline(&mut app.phone_number)
                                        .hint_text("999 123 45 67")
                                        .frame(false)
                                        .font(egui::FontId::proportional(15.0)),
                                );
                            });
                        });

                    ui.add_space(20.0);

                    let next_btn = egui::Button::new(
                        RichText::new("Next").strong().size(14.0).color(Color32::WHITE)
                    )
                    .fill(TELEGRAM_BLUE)
                    .rounding(8.0);

                    if ui.add_sized([300.0, 38.0], next_btn).clicked() {
                        app.send_phone_number();
                    }

                    render_status(ui, &app.status_log);
                });
        });
    });
}

pub fn render_code(app: &mut OnixGramApp, ctx: &egui::Context) {
    egui::CentralPanel::default().show(ctx, |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(40.0);
            render_logo(ui);
            ui.add_space(32.0);

            egui::Frame::none()
                .fill(CARD_BG)
                .stroke(egui::Stroke::new(1.0, BORDER_COLOR))
                .rounding(12.0)
                .inner_margin(24.0)
                .show(ui, |ui| {
                    ui.set_width(300.0);

                    ui.label(RichText::new("Enter code").strong().size(15.0));
                    ui.label(RichText::new("We sent the code to Telegram").weak().size(12.0));
                    ui.add_space(16.0);

                    // Прямой ввод кода прямо в стилизованную строку с большими цифрами
                    egui::Frame::none()
                        .fill(Color32::from_rgb(14, 18, 22))
                        .stroke(egui::Stroke::new(1.0, BORDER_COLOR))
                        .rounding(8.0)
                        .inner_margin(egui::Margin::symmetric(12.0, 10.0))
                        .show(ui, |ui| {
                            let response = ui.add(
                                egui::TextEdit::singleline(&mut app.auth_code)
                                    .hint_text("— — — — —")
                                    .frame(false)
                                    .font(egui::FontId::proportional(22.0))
                                    .horizontal_align(egui::Align::Center),
                            );

                            // Авто-фокус на поле ввода кода
                            if ui.ctx().memory(|m| m.focus()).is_none() {
                                response.request_focus();
                            }
                        });

                    // Чистим ввод и проверяем 5 цифр
                    app.auth_code.retain(|c| c.is_ascii_digit());
                    if app.auth_code.len() > 5 {
                        app.auth_code.truncate(5);
                    }

                    if app.auth_code.len() == 5 {
                        app.send_auth_code();
                    }

                    ui.add_space(20.0);

                    let confirm_btn = egui::Button::new(
                        RichText::new("Confirm").strong().size(14.0).color(Color32::WHITE)
                    )
                    .fill(TELEGRAM_BLUE)
                    .rounding(8.0);

                    if ui.add_sized([300.0, 38.0], confirm_btn).clicked() {
                        app.send_auth_code();
                    }

                    render_status(ui, &app.status_log);
                });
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