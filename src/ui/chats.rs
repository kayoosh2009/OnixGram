use eframe::egui::{self, Color32, RichText, Vec2};
use crate::OnixGramApp;

pub fn render_chats(app: &mut OnixGramApp, ctx: &egui::Context) {
    egui::SidePanel::left("chats_panel")
        .exact_width(300.0)
        .resizable(false)
        .show(ctx, |ui| {
            ui.add_space(10.0);

            // Верхняя строка: Иконка Menu слева + Строка Поиска справа
            ui.horizontal(|ui| {
                if std::path::Path::new("assets/icons/menu.png").exists() {
                    let menu_btn = egui::ImageButton::new(
                        egui::Image::new("file://assets/icons/menu.png").max_size(Vec2::new(20.0, 20.0))
                    );
                    if ui.add(menu_btn).clicked() {
                        // Место для будущего открытия бокового меню профиля
                    }
                } else {
                    if ui.button(RichText::new("☰").size(16.0)).clicked() {
                        // Fallback кнопка меню
                    }
                }

                ui.add_space(4.0);

                // Поле поиска чатов в углу
                ui.add_sized(
                    [ui.available_width() - 32.0, 28.0],
                    egui::TextEdit::singleline(&mut app.search_query).hint_text("🔍 Search"),
                );

                if ui.button("⟳").clicked() {
                    app.refresh_chats();
                }
            });

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(4.0);

            // Фильтруем чаты по строке поиска
            let query = app.search_query.to_lowercase();
            let filtered_chats: Vec<_> = app.chats
                .iter()
                .filter(|c| query.is_empty() || c.title.to_lowercase().contains(&query))
                .cloned()
                .collect();

            // Прокручиваемый список чатов
            egui::ScrollArea::vertical().show(ui, |ui| {
                if filtered_chats.is_empty() {
                    ui.add_space(20.0);
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new("No chats found").weak().size(13.0));
                    });
                } else {
                    for chat in filtered_chats {
                        let is_selected = app.selected_chat_id == Some(chat.id);
                        
                        let item_bg = if is_selected {
                            Color32::from_rgb(32, 32, 32)
                        } else {
                            Color32::from_rgb(16, 16, 16)
                        };

                        egui::Frame::none()
                            .fill(item_bg)
                            .rounding(6.0)
                            .inner_margin(8.0)
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                if ui.selectable_label(is_selected, RichText::new(&chat.title).strong().size(14.0)).clicked() {
                                    app.selected_chat_id = Some(chat.id);
                                }
                                ui.label(RichText::new(&chat.last_message).weak().size(11.0));
                            });

                        ui.add_space(2.0);
                    }
                }
            });
        });

    // Центральная область для сообщений выбранного чата
    egui::CentralPanel::default().show(ctx, |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(100.0);
            if let Some(chat_id) = app.selected_chat_id {
                let chat_title = app.chats.iter()
                    .find(|c| c.id == chat_id)
                    .map(|c| c.title.as_str())
                    .unwrap_or("Chat");
                ui.heading(RichText::new(chat_title).size(22.0).color(Color32::WHITE));
                ui.label(RichText::new("Ready to load message history...").weak());
            } else {
                ui.label(RichText::new("Select a chat to start conversation").weak().size(15.0));
            }
        });
    });
}