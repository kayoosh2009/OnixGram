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
    pub country_code: String,
    pub phone_number: String,
    pub auth_code: String,
    pub password_2fa: String,
    pub password_hint: String,
    pub search_query: String,
    pub selected_chat_id: Option<i64>,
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
            country_code: "+1".to_string(),
            phone_number: String::new(),
            auth_code: String::new(),
            password_2fa: String::new(),
            password_hint: String::new(),
            search_query: String::new(),
            selected_chat_id: None,
            chats: Vec::new(),
            auth_step: AuthStep::Phone,
            status_log,
            bridge,
            api_id,
            api_hash,
        }
    }
}

impl OnixGramApp {
    pub fn send_phone_number(&mut self) {
        let clean_phone: String = self.phone_number.chars().filter(|c| c.is_ascii_digit()).collect();
        let full_phone = format!("{}{}", self.country_code.trim(), clean_phone);
        if let Some(bridge) = &self.bridge {
            let req = json!({
                "@type": "setAuthenticationPhoneNumber",
                "phone_number": full_phone
            });
            let _ = bridge.tx_cmd.send(req.to_string());
            self.status_log = format!("Sending: {}", full_phone);
        }
    }

    pub fn send_auth_code(&mut self) {
        let clean_code: String = self.auth_code.chars().filter(|c| c.is_ascii_digit()).collect();
        if let Some(bridge) = &self.bridge {
            let req = json!({
                "@type": "checkAuthenticationCode",
                "code": clean_code
            });
            let _ = bridge.tx_cmd.send(req.to_string());
            self.status_log = "Checking code...".to_string();
        }
    }

    pub fn send_password_2fa(&mut self) {
        if let Some(bridge) = &self.bridge {
            let req = json!({
                "@type": "checkAuthenticationPassword",
                "password": self.password_2fa
            });
            let _ = bridge.tx_cmd.send(req.to_string());
            self.status_log = "Checking 2FA password...".to_string();
        }
    }

    pub fn refresh_chats(&mut self) {
        if let Some(bridge) = &self.bridge {
            let req = json!({
                "@type": "getChats",
                "limit": 50
            });
            let _ = bridge.tx_cmd.send(req.to_string());
            self.status_log = "Loading chat list...".to_string();
        }
    }
}

impl eframe::App for OnixGramApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(bridge) = &self.bridge {
            while let Ok(event) = bridge.rx_event.try_recv() {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(&event) {
                    let event_type = v["@type"].as_str().unwrap_or("");

                    if event_type == "error" {
                        let msg = v["message"].as_str().unwrap_or("Unknown error");
                        self.status_log = format!("Error: {}", msg);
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
                                "system_language_code": "en",
                                "device_model": "Desktop PC",
                                "application_version": "1.0.0"
                            });
                            let _ = bridge.tx_cmd.send(init_params.to_string());
                        } else if state == "authorizationStateWaitPhoneNumber" {
                            self.auth_step = AuthStep::Phone;
                            self.status_log = "Enter phone number".to_string();
                        } else if state == "authorizationStateWaitCode" {
                            self.auth_step = AuthStep::Code;
                            self.status_log = "Verification code requested".to_string();
                        } else if state == "authorizationStateWaitPassword" {
                            self.auth_step = AuthStep::Password;
                            self.password_hint = v["authorization_state"]["password_hint"]
                                .as_str()
                                .unwrap_or("")
                                .to_string();
                            self.status_log = "2FA password required".to_string();
                        } else if state == "authorizationStateReady" {
                            self.auth_step = AuthStep::Chats;
                            self.status_log = "Connected".to_string();
                            let req = json!({
                                "@type": "getChats",
                                "limit": 50
                            });
                            let _ = bridge.tx_cmd.send(req.to_string());
                        }
                    }

                    // Обрабатываем поступление чатов
                    if event_type == "updateNewChat" {
                        let chat = &v["chat"];
                        let id = chat["id"].as_i64().unwrap_or(0);
                        let title = chat["title"].as_str().unwrap_or("Unknown").to_string();
                        
                        if !self.chats.iter().any(|c| c.id == id) {
                            self.chats.push(ChatItem {
                                id,
                                title,
                                last_message: "No recent messages".to_string(),
                            });
                        }
                    }
                }
            }
        }

        ui::render_app(self, ctx);
        ctx.request_repaint();
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([800.0, 600.0])
            .with_title("OnixGram Desktop"),
        ..Default::default()
    };

    eframe::run_native(
        "OnixGram Desktop",
        options,
        Box::new(|cc| {
            // Подключаем парсер картинок
            egui_extras::install_image_loaders(&cc.egui_ctx);
            Box::new(OnixGramApp::default())
        }),
    )
}