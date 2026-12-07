mod tdlib;

use eframe::egui;

use serde_json::json;
use tdlib::TelegramBridge;

struct OnixGramApp {
    phone_number: String,
    auth_code: String,
    status_log: String,
    bridge: Option<TelegramBridge>,
    // Вставь сюда свои ключи с сайта my.telegram.org!
    api_id: i32,
    api_hash: String,
}

impl Default for OnixGramApp {
    fn default() -> Self {
        // Подгружаем .env файл в переменные окружения
        dotenvy::dotenv().ok();

        let api_id: i32 = std::env::var("TELEGRAM_API_ID")
            .unwrap_or_default()
            .parse()
            .unwrap_or(0);

        let api_hash = std::env::var("TELEGRAM_API_HASH").unwrap_or_default();

        let bridge = match TelegramBridge::start() {
            Ok(b) => Some(b),
            Err(e) => {
                eprintln!("Ошибка запуска TDLib: {}", e);
                None
            }
        };

        let status_log = if api_id == 0 || api_hash.is_empty() {
            "Внимание: TELEGRAM_API_ID или TELEGRAM_API_HASH не заданы в .env!".to_string()
        } else if bridge.is_some() {
            "TDLib запущен, ключи успешно загружены из .env!".to_string()
        } else {
            "Не удалось запустить TDLib".to_string()
        };

        Self {
            phone_number: String::new(),
            auth_code: String::new(),
            status_log,
            bridge,
            api_id,
            api_hash,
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

            // Вычитываем все входящие ответы от Telegram
            if let Some(bridge) = &self.bridge {
                while let Ok(event) = bridge.rx_event.try_recv() {
                    if let Ok(v) = serde_json::from_str::<serde_json::Value>(&event) {
                        let event_type = v["@type"].as_str().unwrap_or("");
                        
                        // Telegram ждет параметры приложения? Отправляем!
                        if event_type == "updateAuthorizationState" {
                            let state = v["authorization_state"]["@type"].as_str().unwrap_or("");
                            if state == "authorizationStateWaitTdlibParameters" {
                                let init_params = json!({
                                    "@type": "setTdlibParameters",
                                    "database_directory": "tdlib_db",
                                    "use_message_database": true,
                                    "use_secret_chats": false,
                                    "api_id": self.api_id,
                                    "api_hash": self.api_hash,
                                    "system_language_code": "ru",
                                    "device_model": "Desktop PC",
                                    "application_version": "0.1.0"
                                });
                                let _ = bridge.tx_cmd.send(init_params.to_string());
                                self.status_log = "Параметры отправлены, ждем телефон...".to_string();
                            } else if state == "authorizationStateWaitPhoneNumber" {
                                self.status_log = "Готов к вводу номера телефона".to_string();
                            } else if state == "authorizationStateWaitCode" {
                                self.status_log = "Код выслан в твой Telegram!".to_string();
                            } else if state == "authorizationStateReady" {
                                self.status_log = "Успешная авторизация! Добро пожаловать!".to_string();
                            }
                        }
                    }
                }
            }

            ui.label("Номер телефона (с кодом страны):");
            ui.add_sized(
                [ui.available_width(), 32.0],
                egui::TextEdit::singleline(&mut self.phone_number).hint_text("+79991234567"),
            );

            ui.add_space(8.0);
            if ui.add_sized([ui.available_width(), 36.0], egui::Button::new("Получить код подтверждения")).clicked() {
                if let Some(bridge) = &self.bridge {
                    let req = json!({
                        "@type": "setAuthenticationPhoneNumber",
                        "phone_number": self.phone_number
                    });
                    let _ = bridge.tx_cmd.send(req.to_string());
                    self.status_log = format!("Отправлен номер {}", self.phone_number);
                }
            }

            ui.add_space(20.0);
            ui.label("Код из Telegram:");
            ui.add_sized(
                [ui.available_width(), 32.0],
                egui::TextEdit::singleline(&mut self.auth_code).hint_text("12345"),
            );

            ui.add_space(8.0);
            if ui.add_sized([ui.available_width(), 36.0], egui::Button::new("Войти в аккаунт")).clicked() {
                if let Some(bridge) = &self.bridge {
                    let req = json!({
                        "@type": "checkAuthenticationCode",
                        "code": self.auth_code
                    });
                    let _ = bridge.tx_cmd.send(req.to_string());
                    self.status_log = "Проверка кода...".to_string();
                }
            }

            ui.add_space(20.0);
            ui.separator();
            ui.add_space(10.0);

            ui.label(egui::RichText::new(format!("Статус: {}", self.status_log)).weak().size(12.0));
        });

        // Заставляем UI постоянно перерисовываться, чтобы не пропускать ответы
        ctx.request_repaint();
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