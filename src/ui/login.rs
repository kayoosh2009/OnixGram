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
        ui.add_space(35.0);
        
        ui.vertical_centered(|ui| {
            ui.set_max_width(320.0);
            ui.label(RichText::new("Your Phone Number").strong().size(14.0));
            ui.add_space(6.0);
            ui.add_sized(
                [320.0, 38.0],
                egui::TextEdit::singleline(&mut app.phone_number).hint_text("+1234567890"),
            );

            ui.add_space(14.0);
            if ui.add_sized([320.0, 40.0], egui::Button::new("Next →")).clicked() {
                app.send_phone_number();
            }

            render_status(ui, &app.status_log);
        });
    });
}

pub fn render_code(app: &mut OnixGramApp, ctx: &egui::Context) {
    egui::CentralPanel::default().show(ctx, |ui| {
        render_logo(ui);
        ui.add_space(35.0);

        ui.vertical_centered(|ui| {
            ui.set_max_width(320.0);
            ui.label(RichText::new("Verification Code").strong().size(14.0));
            ui.label(RichText::new("Sent to your Telegram account").weak().size(12.0));
            ui.add_space(8.0);

            ui.add_sized(
                [320.0, 40.0],
                egui::TextEdit::singleline(&mut app.auth_code).hint_text("12345"),
            );

            ui.add_space(14.0);
            if ui.add_sized([320.0, 40.0], egui::Button::new("Confirm Code")).clicked() {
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