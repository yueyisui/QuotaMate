use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

use tauri::{
    App, AppHandle, Manager,
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::TrayIcon,
};
use tokio::sync::{Mutex, MutexGuard};

use crate::{
    antigravity::AntigravityUsage, app_state::AppState, codex::usage::CodexUsage, config::AppConfig,
};

struct DisplayUpdates {
    generation: AtomicU64,
    commit: Mutex<()>,
}

impl DisplayUpdates {
    const fn new() -> Self {
        Self {
            generation: AtomicU64::new(0),
            commit: Mutex::const_new(()),
        }
    }

    fn next(&self) -> u64 {
        self.generation.fetch_add(1, Ordering::SeqCst) + 1
    }

    async fn lock_current(&self, generation: u64) -> Option<MutexGuard<'_, ()>> {
        let guard = self.commit.lock().await;
        (generation == self.generation.load(Ordering::SeqCst)).then_some(guard)
    }
}

static DISPLAY_UPDATES: DisplayUpdates = DisplayUpdates::new();

pub(super) fn next_display_selection() -> u64 {
    DISPLAY_UPDATES.next()
}

pub(super) async fn lock_display_selection(generation: u64) -> Option<MutexGuard<'static, ()>> {
    DISPLAY_UPDATES.lock_current(generation).await
}

pub(super) fn refresh_usage(app: &AppHandle) {
    let generation = DISPLAY_UPDATES.generation.load(Ordering::SeqCst);
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let Some(_guard) = lock_display_selection(generation).await else {
            return;
        };
        let Some(state) = app.try_state::<Arc<AppState>>() else {
            return;
        };
        // Read after entering the same commit section as display selection.
        // An older quota/menu refresh must not restore a previous panel label.
        let usage = state.usage.read().await.clone();
        let antigravity = state.antigravity_usage.read().await.clone();
        let config = state.config.read().await.clone();
        let ui_app = app.clone();
        let (finished, ready) = tokio::sync::oneshot::channel();
        if app
            .run_on_main_thread(move || {
                // TrayIcon's native handle uses Rc internally. Lookup, clone,
                // mutation and drop must all stay on the GTK main thread.
                if generation == DISPLAY_UPDATES.generation.load(Ordering::SeqCst)
                    && let Some(tray) = ui_app.tray_by_id("main-tray")
                {
                    update_usage(&ui_app, &tray, &usage, &antigravity, &config);
                }
                let _ = finished.send(());
            })
            .is_ok()
        {
            // Keep the commit section until GTK has applied the snapshot.
            let _ = ready.await;
        }
    });
}

struct UsageMenu(MenuItem<tauri::Wry>);

pub(super) fn add_usage_menu(app: &App, menu: &Menu<tauri::Wry>) -> tauri::Result<()> {
    // AppIndicator does not deliver tray mouse events or tooltips. Keep an
    // actionable quota row even on desktops that do not render panel labels.
    let usage = MenuItem::with_id(app, "linux_usage", "Codex —", true, None::<&str>)?;
    menu.prepend(&PredefinedMenuItem::separator(app)?)?;
    menu.prepend(&usage)?;
    app.manage(UsageMenu(usage));
    Ok(())
}

fn update_usage(
    app: &AppHandle,
    tray: &TrayIcon,
    usage: &CodexUsage,
    antigravity: &AntigravityUsage,
    config: &AppConfig,
) {
    let summary = display_summary(usage, antigravity, config);
    // An empty string explicitly clears a previous AppIndicator label when
    // hiding the readout. The icon/menu remain available.
    let title = summary
        .as_ref()
        .filter(|_| config.compact_widget_enabled)
        .map_or("", |(_, value)| value.as_str());
    let _ = tray.set_title(Some(title));
    if let Some(menu) = app.try_state::<UsageMenu>() {
        let label = summary.map_or_else(
            || {
                if config.uses_chinese() {
                    "查看额度"
                } else {
                    "View quota"
                }
                .into()
            },
            |(prefix, value)| format!("{prefix}{value}"),
        );
        let _ = menu.0.set_text(label);
    }
}

fn display_summary(
    usage: &CodexUsage,
    antigravity: &AntigravityUsage,
    config: &AppConfig,
) -> Option<(&'static str, String)> {
    let codex = (!config.compact_widget_enabled || config.compact_show_codex)
        .then(|| usage_summary(usage, config));
    let gemini = (config.antigravity_enabled && config.compact_show_antigravity).then(|| {
        if config.compact_widget_enabled {
            super::compact_gemini_value(antigravity, config)
        } else {
            super::gemini_value(antigravity, config.uses_chinese())
        }
    });
    match (codex, gemini) {
        (Some(codex), Some(gemini)) => Some(("", format!("C {codex} | G {gemini}"))),
        (Some(codex), None) => Some(("Codex · ", codex)),
        (None, Some(gemini)) => Some(("Gemini · ", gemini)),
        (None, None) => None,
    }
}

fn usage_summary(usage: &CodexUsage, config: &AppConfig) -> String {
    let values: Vec<_> = if config.compact_widget_enabled {
        let windows = super::select_compact_windows(
            [usage.five_hour.as_ref(), usage.weekly.as_ref()],
            config,
        );
        let other = ((config.compact_show_five_hour && config.compact_show_weekly)
            || windows.iter().all(Option::is_none))
        .then_some(usage.other_windows.iter());
        windows
            .into_iter()
            .flatten()
            .chain(other.into_iter().flatten())
            .map(super::quota_value)
            .collect()
    } else {
        usage
            .visible_windows(true, true)
            .into_iter()
            .map(super::quota_value)
            .collect()
    };
    if !values.is_empty() {
        return values.join(" · ");
    }
    match (usage.status.as_str(), config.uses_chinese()) {
        ("connecting", true) => "连接中…",
        ("connecting", false) => "Connecting…",
        ("available", true) => "暂无额度数据",
        ("available", false) => "No quota reported",
        (_, true) => "暂不可用",
        (_, false) => "Unavailable",
    }
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codex::usage::parse_rate_limits_response;
    use serde_json::json;

    #[tokio::test]
    async fn delayed_older_selection_cannot_follow_the_latest_commit() {
        let updates = Arc::new(DisplayUpdates::new());
        let old_generation = updates.next();
        let (start_old, old_ready) = tokio::sync::oneshot::channel();
        let old_updates = updates.clone();
        let old = tokio::spawn(async move {
            old_ready.await.unwrap();
            old_updates.lock_current(old_generation).await.is_some()
        });

        let latest_generation = updates.next();
        let latest_commit = updates.lock_current(latest_generation).await.unwrap();
        start_old.send(()).unwrap();
        // The old task starts after the latest task and must still be stale
        // when it acquires the commit lock, regardless of runtime scheduling.
        drop(latest_commit);
        assert!(!old.await.unwrap());
    }

    #[test]
    fn panel_uses_selected_windows_and_adapts_to_weekly_only() {
        let mut config = AppConfig::default();
        config.language = "en".into();
        config.compact_widget_enabled = true;
        let both = parse_rate_limits_response(&json!({"rateLimits": {
            "primary": {"windowDurationMins": 300, "usedPercent": 20},
            "secondary": {"windowDurationMins": 10080, "usedPercent": 35}
        }}))
        .unwrap();
        assert_eq!(usage_summary(&both, &config), "5h 80% · W 65%");
        config.compact_show_weekly = false;
        assert_eq!(usage_summary(&both, &config), "5h 80%");
        let weekly = parse_rate_limits_response(&json!({"rateLimits": {
            "primary": {"windowDurationMins": 10080, "usedPercent": 35}
        }}))
        .unwrap();
        assert_eq!(usage_summary(&weekly, &config), "W 65%");
        config.compact_widget_enabled = false;
        assert_eq!(usage_summary(&both, &config), "5h 80% · W 65%");
    }

    #[test]
    fn missing_usage_and_disconnect_do_not_become_a_percentage() {
        let mut config = AppConfig::default();
        config.language = "en".into();
        assert_eq!(
            usage_summary(&CodexUsage::connecting(), &config),
            "Connecting…"
        );
        assert_eq!(
            usage_summary(&CodexUsage::unavailable("offline"), &config),
            "Unavailable"
        );
        let empty = parse_rate_limits_response(&json!({"rateLimits": {}})).unwrap();
        assert_eq!(usage_summary(&empty, &config), "No quota reported");
        config.language = "zh-CN".into();
        assert_eq!(usage_summary(&empty, &config), "暂无额度数据");
    }

    #[test]
    fn hiding_codex_keeps_gemini_in_the_panel() {
        let mut config = AppConfig {
            compact_widget_enabled: true,
            compact_show_codex: false,
            ..AppConfig::default()
        };
        let codex = CodexUsage::connecting();
        let gemini = AntigravityUsage::connecting();
        assert_eq!(
            display_summary(&codex, &gemini, &config),
            Some(("Gemini · ", "—".into()))
        );
        config.compact_show_antigravity = false;
        assert_eq!(display_summary(&codex, &gemini, &config), None);
    }
}
