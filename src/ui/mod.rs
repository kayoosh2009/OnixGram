pub mod theme;
pub mod login;
pub mod chats;

use eframe::egui;
use crate::{AuthStep, OnixGramApp};

pub fn render_app(app: &mut OnixGramApp, ctx: &egui::Context) {
    theme::apply_theme(ctx);

    match app.auth_step {
        AuthStep::Phone => login::render_phone(app, ctx),
        AuthStep::Code => login::render_code(app, ctx),
        AuthStep::Password => login::render_password(app, ctx),
        AuthStep::Chats => chats::render_chats(app, ctx),
    }
}