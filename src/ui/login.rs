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

fn render_digit_boxes(
    ui: &mut egui::Ui,
    digits: &mut [String],
    prefix: &str,
    box_size: Vec2,
) -> (bool, bool) {
    let mut all_filled = true;
    let mut advance_to = None;
    let mut retreat_to = None;
    let mut changed = false;

    ui.horizontal(|ui| {
        for (i, digit) in digits.iter_mut().enumerate() {
            let id = ui.make_persistent_id(format!("{}_{}", prefix, i));
            let mut val = digit.clone();

            let response = ui.add_sized(
                box_size,
                egui::TextEdit::singleline(&mut val)
                    .id(id)
                    .horizontal_align(egui::Align::Center)
                    .font(egui::FontId::proportional(20.0)),
            );

            // Фильтруем строго только цифры
            val.retain(|c| c.is_ascii_digit());

            if val.len() > 1 {
                // Если пользователь нажал цифру поверх старой
                let last_char = val.chars().last().unwrap().to_string();
                *digit = last_char;
                advance_to = Some(i + 1);
                changed = true;
            } else if val.len() == 1 {
                if digit.is_empty() {
                    advance_to = Some(i + 1);
                }
                *digit = val;
                changed = true;
            } else if val.is_empty() && !digit.is_empty() {
                // Нажат Backspace
                *digit = String::new();
                retreat_to = Some(i.saturating_sub(1));
                changed = true;
            }

            if digit.is_empty() {
                all_filled = false;
            }

            // Маленький пробел между блоками для удобства глаз
            if i == 2 || i == 5 || i == 7 {
                ui.add_space(6.0);
            }
        }
    });

    if let Some(next_idx) = advance_to {
        if next_idx < digits.len() {
            let next_id = ui.make_persistent_id(format!("{}_{}", prefix, next_idx));
            ui.ctx().memory_mut(|m| m.request_focus(next_id));
        }
    } else if let Some(prev_idx) = retreat_to {
        let prev_id = ui.make_persistent_id(format!("{}_{}", prefix, prev_idx));
        ui.ctx().memory_mut(|m| m.request_focus(prev_id));
    }

    (all_filled, changed)
}

pub fn render_phone(app: &mut OnixGramApp, ctx: &egui::Context) {
    egui::CentralPanel::default().show(ctx, |ui| {
        render_logo(ui);
        ui.add_space(30.0);

        ui.vertical_centered(|ui| {
            ui.label(RichText::new("Your Phone Number").strong().size(16.0));
            ui.label(RichText::new("Enter country code and your number").weak().size(12.0));
            ui.add_space(18.0);

            // Ряд: Код страны + Ячейки цифр
            ui.horizontal(|ui| {
                ui.add_space((ui.available_width() - 410.0).max(0.0) / 2.0);

                // Окошко кода страны
                ui.add_sized(
                    [55.0, 44.0],
                    egui::TextEdit::singleline(&mut app.country_code)
                        .horizontal_align(egui::Align::Center)
                        .font(egui::FontId::proportional(18.0)),
                );

                ui.add_space(8.0);

                // 10 раздельных клеточек под номер
                render_digit_boxes(ui, &mut app.phone_digits, "phone_digit", Vec2::new(30.0, 44.0));
            });

            ui.add_space(24.0);
            if ui.add_sized([300.0, 42.0], egui::Button::new("Next →")).clicked() {
                app.send_phone_number();
            }

            render_status(ui, &app.status_log);
        });
    });
}

pub fn render_code(app: &mut OnixGramApp, ctx: &egui::Context) {
    egui::CentralPanel::default().show(ctx, |ui| {
        render_logo(ui);
        ui.add_space(30.0);

        ui.vertical_centered(|ui| {
            ui.label(RichText::new("Verification Code").strong().size(16.0));
            ui.label(RichText::new("Enter the 5-digit code sent to Telegram").weak().size(12.0));
            ui.add_space(20.0);

            let mut auto_submit = false;

            // 5 больших кубиков под код
            ui.horizontal(|ui| {
                ui.add_space((ui.available_width() - 250.0).max(0.0) / 2.0);
                let (all_filled, changed) = render_digit_boxes(
                    ui,
                    &mut app.code_digits,
                    "auth_code_digit",
                    Vec2::new(42.0, 52.0),
                );

                // Если только что ввели 5-ю цифру — мгновенно логиним!
                if all_filled && changed {
                    auto_submit = true;
                }
            });

            if auto_submit {
                app.send_auth_code();
            }

            ui.add_space(24.0);
            if ui.add_sized([250.0, 40.0], egui::Button::new("Confirm Code")).clicked() {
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