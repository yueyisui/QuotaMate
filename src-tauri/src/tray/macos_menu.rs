use std::sync::Arc;

use tauri::{
    App, AppHandle, Emitter, Manager, Wry,
    menu::{CheckMenuItem, Submenu},
};

use crate::{
    app_state::AppState,
    config::{self, AppConfig},
};

const TOGGLE_CODEX: &str = "toggle_menu_bar_codex";
const TOGGLE_GEMINI: &str = "toggle_menu_bar_gemini";

pub(super) struct DisplayMenus {
    pub(super) modes: Submenu<Wry>,
    pub(super) sources: Submenu<Wry>,
    compact: CheckMenuItem<Wry>,
    pet: CheckMenuItem<Wry>,
    hidden: CheckMenuItem<Wry>,
    codex: CheckMenuItem<Wry>,
    gemini: CheckMenuItem<Wry>,
}

impl DisplayMenus {
    pub(super) fn new(app: &App) -> tauri::Result<Self> {
        let check = |id, label| CheckMenuItem::with_id(app, id, label, true, false, None::<&str>);
        let compact = check("show_compact", "Menu bar quota")?;
        let pet = check("show_pet", "Desktop pet")?;
        let hidden = check("hide_display", "Icon only")?;
        let codex = check(TOGGLE_CODEX, "Show Codex")?;
        let gemini = check(TOGGLE_GEMINI, "Show Gemini")?;
        let modes = Submenu::with_items(app, "Display mode", true, &[&compact, &pet, &hidden])?;
        let sources = Submenu::with_items(app, "Menu bar sources", true, &[&codex, &gemini])?;
        Ok(Self {
            modes,
            sources,
            compact,
            pet,
            hidden,
            codex,
            gemini,
        })
    }

    pub(super) fn sync(&self, config: &AppConfig, chinese: bool) {
        let labels = if chinese {
            (
                "显示方式",
                "菜单栏额度来源",
                "菜单栏额度",
                "桌面宠物",
                "仅显示图标",
                "显示 Codex",
                "显示 Gemini",
                "显示 Gemini（监控已关闭）",
            )
        } else {
            (
                "Display mode",
                "Menu bar sources",
                "Menu bar quota",
                "Desktop pet",
                "Icon only",
                "Show Codex",
                "Show Gemini",
                "Show Gemini (monitoring is off)",
            )
        };
        let _ = self.modes.set_text(labels.0);
        let _ = self.sources.set_text(labels.1);
        let _ = self.compact.set_text(labels.2);
        let _ = self.pet.set_text(labels.3);
        let _ = self.hidden.set_text(labels.4);
        let _ = self.codex.set_text(labels.5);
        let _ = self.gemini.set_text(if config.antigravity_enabled {
            labels.6
        } else {
            labels.7
        });
        let _ = self.compact.set_checked(config.compact_widget_enabled);
        let _ = self.pet.set_checked(config.pet_enabled);
        let _ = self
            .hidden
            .set_checked(!config.compact_widget_enabled && !config.pet_enabled);
        let _ = self.codex.set_checked(config.compact_show_codex);
        let _ = self.gemini.set_checked(config.compact_show_antigravity);
        let _ = self.gemini.set_enabled(config.antigravity_enabled);
    }
}

pub(super) fn handle_source_event(app: &AppHandle, event_id: &str) {
    let codex = match event_id {
        TOGGLE_CODEX => true,
        TOGGLE_GEMINI => false,
        _ => return,
    };
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let state = app.state::<Arc<AppState>>();
        let (snapshot, saved) = {
            let mut config = state.config.write().await;
            let mut next = config.clone();
            let saved = if codex || next.antigravity_enabled {
                let visible = if codex {
                    &mut next.compact_show_codex
                } else {
                    &mut next.compact_show_antigravity
                };
                *visible = !*visible;
                match config::save(&app, &next) {
                    Ok(()) => {
                        *config = next;
                        true
                    }
                    Err(error) => {
                        log::warn!("Unable to save menu bar quota source: {error}");
                        false
                    }
                }
            } else {
                false
            };
            (config.clone(), saved)
        };
        // Restore the native checkmarks after a failed save as well.
        super::sync_menu(&app, &snapshot);
        if saved {
            let _ = app.emit("config-updated", snapshot);
        }
    });
}
