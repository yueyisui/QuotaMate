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
static SOURCE_UPDATES: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// The same persisted source choices drive the macOS menu bar and AppIndicator.
pub(super) struct SourceMenu {
    pub(super) menu: Submenu<Wry>,
    codex: CheckMenuItem<Wry>,
    gemini: CheckMenuItem<Wry>,
}

impl SourceMenu {
    pub(super) fn new(app: &App, config: &AppConfig) -> tauri::Result<Self> {
        let codex =
            CheckMenuItem::with_id(app, TOGGLE_CODEX, "Show Codex", true, false, None::<&str>)?;
        let gemini =
            CheckMenuItem::with_id(app, TOGGLE_GEMINI, "Show Gemini", true, false, None::<&str>)?;
        let menu = Submenu::with_items(app, "Quota sources", true, &[&codex, &gemini])?;
        let sources = Self {
            menu,
            codex,
            gemini,
        };
        // Localize before AppIndicator exports the submenu for the first time.
        sources.sync(config, config.uses_chinese());
        Ok(sources)
    }

    pub(super) fn sync(&self, config: &AppConfig, chinese: bool) {
        let title = match (cfg!(target_os = "linux"), chinese) {
            (true, true) => "顶栏额度来源",
            (true, false) => "Top bar sources",
            (false, true) => "菜单栏额度来源",
            (false, false) => "Menu bar sources",
        };
        let labels = if chinese {
            ("显示 Codex", "显示 Gemini", "显示 Gemini（监控已关闭）")
        } else {
            (
                "Show Codex",
                "Show Gemini",
                "Show Gemini (monitoring is off)",
            )
        };
        let _ = self.menu.set_text(title);
        let _ = self.codex.set_text(labels.0);
        let _ = self.gemini.set_text(if config.antigravity_enabled {
            labels.1
        } else {
            labels.2
        });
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
        // Keep saves, native checkmarks and config events in the same order.
        // Rapid activations must apply every toggle without publishing an
        // older snapshot after the next source selection has been committed.
        let _commit = SOURCE_UPDATES.lock().await;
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
                        log::warn!("Unable to save panel quota source: {error}");
                        false
                    }
                }
            } else {
                false
            };
            (config.clone(), saved)
        };
        // Restore native checkmarks after a failed save as well.
        super::sync_menu(&app, &snapshot);
        if saved {
            let _ = app.emit("config-updated", snapshot);
        }
    });
}
