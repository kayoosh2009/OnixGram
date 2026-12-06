mod tdlib;

use eframe::egui;

struct OnixGramApp {
    phone_number: String,
    auth_code: String,
    status_log: String,
}

impl Default for OnixGramApp {
    fn default() -> Self {
        Self {
            phone_number: String::new(),
            auth_code: String::new(),
            status_log: "Добро пожаловать в OnixGram (Rust core)".to_string(),
        }
    }
}

impl eframe::App for OnixGramApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Наводим сочный современный стиль
        let mut visuals = egui::Visuals::dark();
        visuals.window_rounding = 12.0.into();
        visuals.widgets.noninteractive.rounding = 8.0.into();
        visuals.widgets.inactive.rounding = 8.0.into();
        visuals.widgets.hovered.rounding = 8.0.into();
        visuals.widgets.active.rounding = 8.0.into();
        ctx.set_visuals(visuals);

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(20.0);
                ui.heading(egui::RichText::new("OnixGram").size(24.0).strong());
                ui.label(egui::RichText::new("Чистый клиент без цензуры и рекламы").weak());
            });

            ui.add_space(20.0);
            ui.separator();
            ui.add_space(15.0);

            ui.label("Номер телефона (с кодом страны):");
            let phone_input = ui.add_sized(
                [ui.available_width(), 32.0],
                egui::TextEdit::singleline(&mut self.phone_number).hint_text("+79991234567"),
            );

            ui.add_space(8.0);
            if ui.add_sized([ui.available_width(), 36.0], egui::Button::new("Получить код подтверждения")).clicked() {
                self.status_log = format!("Запрос кода для {}", self.phone_number);
            }

            ui.add_space(20.0);
            ui.label("Код из Telegram:");
            ui.add_sized(
                [ui.available_width(), 32.0],
                egui::TextEdit::singleline(&mut self.auth_code).hint_text("12345"),
            );

            ui.add_space(8.0);
            if ui.add_sized([ui.available_width(), 36.0], egui::Button::new("Войти в аккаунт")).clicked() {
                self.status_log = "Отправка кода авторизации...".to_string();
            }

            ui.add_space(20.0);
            ui.separator();
            ui.add_space(10.0);

            ui.label(egui::RichText::new(format!("Статус: {}", self.status_log)).weak().size(12.0));
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([400.0, 500.0])
            .with_title("OnixGram"),
        ..Default::default()
    };

    eframe::run_native(
        "OnixGram",
        options,
        Box::new(|_cc| Box::new(OnixGramApp::default())),
    )
}