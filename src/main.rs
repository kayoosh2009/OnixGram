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
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("OnixGram 🦀");
            ui.separator();

            ui.label("Номер телефона:");
            ui.text_edit_singleline(&mut self.phone_number);

            if ui.button("Получить код").clicked() {
                self.status_log = format!("Отправляем запрос для {}", self.phone_number);
            }

            ui.add_space(10.0);
            ui.label("Код подтверждения:");
            ui.text_edit_singleline(&mut self.auth_code);

            if ui.button("Войти").clicked() {
                self.status_log = "Авторизация...".to_string();
            }

            ui.separator();
            ui.label(format!("Лог: {}", self.status_log));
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
        Box::new(|_cc| Ok(Box::new(OnixGramApp::default()))),
    )
}