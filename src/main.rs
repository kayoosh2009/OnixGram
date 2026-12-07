mod tdlib;
mod ui;

use eframe::egui;
use serde_json::json;
use tdlib::TelegramBridge;

#[derive(Clone)]
pub struct ChatItem {
    pub id: i64,
    pub title: String,
    pub last_message: String,
}

#[derive(PartialEq)]
pub enum AuthStep {
    Phone,
    Code,
    Password,
    Chats,
}

pub struct OnixGramApp {
    pub phone_number: String,
    pub auth_code: String,
    pub password_2fa: String,
    pub password_hint: String,
    pub chats: Vec<ChatItem>,
    pub auth_step: AuthStep,
    pub status_log: String,
    pub bridge: Option<TelegramBridge>,
    pub api_id: i32,
    pub api_hash: String,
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
            password_2fa: String::new(),
            auth_step: AuthStep::Phone,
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

                        // Ловим любые ошибки от серверов Telegram
                        if event_type == "error" {
                            let msg = v["message"].as_str().unwrap_or("Неизвестная ошибка");
                            self.status_log = format!("Ошибка: {}", msg);
                        }
                        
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
                                self.status_log = "Инициализация...".to_string();
                            } else if state == "authorizationStateWaitPhoneNumber" {
                                self.auth_step = AuthStep::Phone;
                                self.status_log = "Введите номер телефона".to_string();
                            } else if state == "authorizationStateWaitCode" {
                                self.auth_step = AuthStep::Code;
                                self.status_log = "Код отправлен в ваш Telegram!".to_string();
                            } else if state == "authorizationStateWaitPassword" {
                                self.auth_step = AuthStep::Password;
                                self.status_log = "Требуется пароль двухфакторки (2FA)!".to_string();
                            } else if state == "authorizationStateReady" {
                                self.auth_step = AuthStep::Success;
                                self.status_log = "Вход успешно выполнен! (★ω★)".to_string();
                            }
                        }
                    }
                }
            }

            match self.auth_step {
                AuthStep::Phone => {
                    ui.label("Номер телефона (с кодом страны):");
                    ui.add_sized(
                        [ui.available_width(), 32.0],
                        egui::TextEdit::singleline(&mut self.phone_number).hint_text("+79991234567"),
                    );
                    ui.add_space(8.0);
                    if ui.add_sized([ui.available_width(), 36.0], egui::Button::new("Получить код")).clicked() {
                        if let Some(bridge) = &self.bridge {
                            let req = json!({
                                "@type": "setAuthenticationPhoneNumber",
                                "phone_number": self.phone_number
                            });
                            let _ = bridge.tx_cmd.send(req.to_string());
                            self.status_log = format!("Отправка номера {}...", self.phone_number);
                        }
                    }
                }
                AuthStep::Code => {
                    ui.label("Код подтверждения:");
                    ui.add_sized(
                        [ui.available_width(), 32.0],
                        egui::TextEdit::singleline(&mut self.auth_code).hint_text("12345"),
                    );
                    ui.add_space(8.0);
                    if ui.add_sized([ui.available_width(), 36.0], egui::Button::new("Подтвердить код")).clicked() {
                        if let Some(bridge) = &self.bridge {
                            let req = json!({
                                "@type": "checkAuthenticationCode",
                                "code": self.auth_code
                            });
                            let _ = bridge.tx_cmd.send(req.to_string());
                            self.status_log = "Проверка кода...".to_string();
                        }
                    }
                }
                AuthStep::Password => {
                    ui.label("Облачный пароль (2FA):");
                    ui.add_sized(
                        [ui.available_width(), 32.0],
                        egui::TextEdit::singleline(&mut self.password_2fa).password(true),
                    );
                    ui.add_space(8.0);
                    if ui.add_sized([ui.available_width(), 36.0], egui::Button::new("Войти с паролем")).clicked() {
                        if let Some(bridge) = &self.bridge {
                            let req = json!({
                                "@type": "checkAuthenticationPassword",
                                "password": self.password_2fa
                            });
                            let _ = bridge.tx_cmd.send(req.to_string());
                            self.status_log = "Проверка 2FA пароля...".to_string();
                        }
                    }
                }
                AuthStep::Success => {
                    ui.vertical_centered(|ui| {
                        ui.add_space(30.0);
                        ui.label(egui::RichText::new("🎉 Ты успешно авторизован!").size(18.0).color(egui::Color32::GREEN));
                        ui.label("Следующий шаг: загрузка списка чатов!");
                    });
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