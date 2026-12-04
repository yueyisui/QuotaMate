use std::{sync::Arc, time::Duration};

use tauri::{
    App, AppHandle, Emitter, Manager,
    menu::{ContextMenu, Menu, MenuEvent, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};
use tauri_plugin_autostart::ManagerExt;

use crate::{
    antigravity::{AntigravityControl, AntigravityUsage},
    app_state::{AppState, CodexControl},
    codex::usage::{CodexUsage, UsageWindow},
    config::AppConfig,
    windows,
};

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
mod macos_menu;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod sources;

pub struct TrayMenuState {
    open: MenuItem<tauri::Wry>,
    #[cfg(target_os = "macos")]
    display: macos_menu::DisplayMenus,
    #[cfg(target_os = "linux")]
    sources: sources::SourceMenu,
    #[cfg(not(target_os = "macos"))]
    display_header: MenuItem<tauri::Wry>,
    #[cfg(not(target_os = "macos"))]
    compact: MenuItem<tauri::Wry>,
    #[cfg(not(target_os = "macos"))]
    pet: MenuItem<tauri::Wry>,
    #[cfg(not(target_os = "macos"))]
    hidden: MenuItem<tauri::Wry>,
    startup: MenuItem<tauri::Wry>,
    refresh: MenuItem<tauri::Wry>,
    scheduler: MenuItem<tauri::Wry>,
    settings: MenuItem<tauri::Wry>,
    exit: MenuItem<tauri::Wry>,
}

pub fn create(app: &App, config: &AppConfig) -> tauri::Result<()> {
    let show_usage = MenuItem::with_id(app, "show_usage", "Open QuotaMate", true, None::<&str>)?;
    #[cfg(target_os = "macos")]
    let display = macos_menu::DisplayMenus::new(app, config)?;
    #[cfg(target_os = "linux")]
    let sources = sources::SourceMenu::new(app, config)?;
    #[cfg(not(target_os = "macos"))]
    let display_header = MenuItem::with_id(
        app,
        "display_header",
        "Desktop display",
        false,
        None::<&str>,
    )?;
    #[cfg(not(target_os = "macos"))]
    let show_compact = MenuItem::with_id(app, "show_compact", "Compact mode", true, None::<&str>)?;
    #[cfg(not(target_os = "macos"))]
    let show_pet = MenuItem::with_id(app, "show_pet", "Desktop pet", true, None::<&str>)?;
    #[cfg(not(target_os = "macos"))]
    let hide_display = MenuItem::with_id(app, "hide_display", "Hidden", true, None::<&str>)?;
    let startup = MenuItem::with_id(
        app,
        "toggle_startup",
        "Launch at startup",
        true,
        None::<&str>,
    )?;
    let scheduler = MenuItem::with_id(app, "scheduler", "Scheduler", true, None::<&str>)?;
    let settings = MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?;
    let refresh = MenuItem::with_id(app, "refresh", "Refresh usage", true, None::<&str>)?;
    let exit = MenuItem::with_id(app, "exit", "Exit", true, None::<&str>)?;
    let separator_1 = PredefinedMenuItem::separator(app)?;
    let separator_2 = PredefinedMenuItem::separator(app)?;
    let separator_3 = PredefinedMenuItem::separator(app)?;
    #[cfg(target_os = "macos")]
    let menu = Menu::with_items(
        app,
        &[
            &show_usage,
            &refresh,
            &settings,
            &separator_1,
            &display.modes,
            &display.sources.menu,
            &separator_2,
            &scheduler,
            &startup,
            &separator_3,
            &exit,
        ],
    )?;
    #[cfg(not(target_os = "macos"))]
    let menu = Menu::with_items(
        app,
        &[
            &show_usage,
            &separator_1,
            &display_header,
            &show_compact,
            &show_pet,
            &hide_display,
            #[cfg(target_os = "linux")]
            &sources.menu,
            &separator_2,
            &startup,
            &refresh,
            &scheduler,
            &settings,
            &separator_3,
            &exit,
        ],
    )?;

    #[cfg(target_os = "linux")]
    linux::add_usage_menu(app, &menu)?;

    app.manage(TrayMenuState {
        open: show_usage,
        #[cfg(target_os = "macos")]
        display,
        #[cfg(target_os = "linux")]
        sources,
        #[cfg(not(target_os = "macos"))]
        display_header,
        #[cfg(not(target_os = "macos"))]
        compact: show_compact,
        #[cfg(not(target_os = "macos"))]
        pet: show_pet,
        #[cfg(not(target_os = "macos"))]
        hidden: hide_display,
        startup,
        refresh,
        scheduler,
        settings,
        exit,
    });
    #[cfg(target_os = "macos")]
    let icon = menu_bar_icon()?;
    #[cfg(not(target_os = "macos"))]
    let icon = app
        .default_window_icon()
        .cloned()
        .ok_or_else(|| tauri::Error::AssetNotFound("default window icon".into()))?;
    TrayIconBuilder::with_id("main-tray")
        .icon(icon)
        .icon_as_template(cfg!(target_os = "macos"))
        .tooltip("Codex\nConnecting…")
        .menu(&menu)
        .show_menu_on_left_click(cfg!(target_os = "linux"))
        .on_menu_event(|app, event| match event.id().as_ref() {
            "show_usage" | "linux_usage" => {
                let _ = windows::show_main(app, Some("usage"));
            }
            "show_compact" => {
                select_display(app, "compact");
            }
            "show_pet" => {
                select_display(app, "pet");
            }
            "hide_display" => {
                select_display(app, "hidden");
            }
            "scheduler" => {
                let _ = windows::show_main(app, Some("scheduler"));
            }
            "settings" => {
                let _ = windows::show_main(app, Some("settings"));
            }
            "refresh" => request_refresh(app),
            "toggle_startup" => toggle_startup(app),
            "exit" => {
                let app = app.clone();
                tauri::async_runtime::spawn(async move {
                    if let Some(sender) = app
                        .state::<Arc<AppState>>()
                        .codex_control
                        .read()
                        .await
                        .clone()
                    {
                        let _ = sender.send(CodexControl::Shutdown).await;
                    }
                    if let Some(sender) = app
                        .state::<Arc<AppState>>()
                        .antigravity_control
                        .read()
                        .await
                        .clone()
                    {
                        let _ = sender.try_send(AntigravityControl::Shutdown);
                    }
                    tokio::time::sleep(Duration::from_millis(200)).await;
                    app.exit(0);
                });
            }
            #[cfg(any(target_os = "linux", target_os = "macos"))]
            id => sources::handle_source_event(app, id),
            #[cfg(not(any(target_os = "linux", target_os = "macos")))]
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                rect,
                ..
            } = event
            {
                #[cfg(target_os = "macos")]
                let _ = windows::toggle_menu_bar_panel(tray.app_handle(), rect);
                #[cfg(not(target_os = "macos"))]
                let _ = windows::show_main(tray.app_handle(), Some("usage"));
            }
        })
        .build(app)?;
    sync_menu(app.handle(), config);
    Ok(())
}

pub fn sync_menu(app: &AppHandle, config: &AppConfig) {
    let Some(items) = app.try_state::<TrayMenuState>() else {
        return;
    };
    let chinese = config.uses_chinese();
    #[cfg(target_os = "macos")]
    items.display.sync(config, chinese);
    #[cfg(not(target_os = "macos"))]
    sync_flat_display_menu(&items, config, chinese);
    #[cfg(target_os = "linux")]
    items.sources.sync(config, chinese);

    let marker = |active| if active { "●" } else { "○" };
    let labels = if chinese {
        (
            "打开 QuotaMate",
            "开机自启动",
            "刷新额度",
            "计划任务",
            "设置",
            "退出",
        )
    } else {
        (
            "Open QuotaMate",
            "Launch at startup",
            "Refresh usage",
            "Scheduler",
            "Settings",
            "Exit",
        )
    };
    let _ = items.open.set_text(labels.0);
    let _ = items
        .startup
        .set_text(format!("{} {}", marker(config.launch_at_startup), labels.1));
    let _ = items.refresh.set_text(labels.2);
    let _ = items.scheduler.set_text(labels.3);
    let _ = items.settings.set_text(labels.4);
    let _ = items.exit.set_text(labels.5);

    // The macOS/Linux compact display lives in the panel. Refresh its text
    // immediately when the user changes which quota windows are visible.
    refresh_snapshots(app);
}

#[cfg(not(target_os = "macos"))]
fn sync_flat_display_menu(items: &TrayMenuState, config: &AppConfig, chinese: bool) {
    let marker = |active| if active { "●" } else { "○" };
    let hidden = !config.compact_widget_enabled && !config.pet_enabled;
    let compact_label = if cfg!(target_os = "linux") {
        if chinese {
            "顶栏额度"
        } else {
            "Top bar quota"
        }
    } else if chinese {
        "简洁模式"
    } else {
        "Compact mode"
    };
    let display_label = if cfg!(target_os = "linux") {
        if chinese {
            "顶栏与桌面显示"
        } else {
            "Top bar & desktop display"
        }
    } else if chinese {
        "桌面显示模式"
    } else {
        "Desktop display"
    };
    let labels = if chinese {
        ("桌面宠物", "不显示")
    } else {
        ("Desktop pet", "Hidden")
    };
    let _ = items.display_header.set_text(display_label);
    let _ = items.compact.set_text(format!(
        "{} {}",
        marker(config.compact_widget_enabled),
        compact_label
    ));
    let _ = items
        .pet
        .set_text(format!("{} {}", marker(config.pet_enabled), labels.0));
    let _ = items
        .hidden
        .set_text(format!("{} {}", marker(hidden), labels.1));
}

pub fn show_floating_context_menu(
    app: &AppHandle,
    config: &AppConfig,
    window_label: &str,
) -> Result<(), String> {
    if !matches!(window_label, "compact" | "pet") {
        return Err("Context menu is only available for floating displays".into());
    }
    let chinese = config.uses_chinese();
    let marker = |active| if active { "●" } else { "○" };
    let compact_label = if cfg!(target_os = "linux") {
        if chinese {
            "顶栏额度"
        } else {
            "Top bar quota"
        }
    } else if cfg!(target_os = "macos") {
        if chinese {
            "菜单栏额度"
        } else {
            "Menu bar quota"
        }
    } else if chinese {
        "简洁模式"
    } else {
        "Compact mode"
    };
    let labels = if chinese {
        ("打开主界面", compact_label, "桌面宠物", "关闭浮窗")
    } else {
        (
            "Open QuotaMate",
            compact_label,
            "Desktop pet",
            "Close floating display",
        )
    };
    let open = MenuItem::with_id(app, "floating_open_main", labels.0, true, None::<&str>)
        .map_err(|error| error.to_string())?;
    let compact = MenuItem::with_id(
        app,
        "floating_compact",
        format!("{} {}", marker(config.compact_widget_enabled), labels.1),
        true,
        None::<&str>,
    )
    .map_err(|error| error.to_string())?;
    let pet = MenuItem::with_id(
        app,
        "floating_pet",
        format!("{} {}", marker(config.pet_enabled), labels.2),
        true,
        None::<&str>,
    )
    .map_err(|error| error.to_string())?;
    let close = MenuItem::with_id(app, "floating_close", labels.3, true, None::<&str>)
        .map_err(|error| error.to_string())?;
    let separator = PredefinedMenuItem::separator(app).map_err(|error| error.to_string())?;
    let menu = Menu::with_items(app, &[&open, &separator, &compact, &pet, &close])
        .map_err(|error| error.to_string())?;
    let window = app
        .get_webview_window(window_label)
        .ok_or_else(|| "Floating display is unavailable".to_string())?;
    menu.popup(window.as_ref().window())
        .map_err(|error| error.to_string())
}

pub fn handle_context_menu_event(app: &AppHandle, event: MenuEvent) {
    match event.id().as_ref() {
        "floating_open_main" => {
            let _ = windows::show_main(app, Some("usage"));
        }
        "floating_compact" => select_display(app, "compact"),
        "floating_pet" => select_display(app, "pet"),
        "floating_close" => select_display(app, "hidden"),
        _ => {}
    }
}

pub fn update_usage(app: &AppHandle, _usage: &CodexUsage, _config: &AppConfig) {
    refresh_snapshots(app);
}

pub fn update_antigravity(app: &AppHandle, _usage: &AntigravityUsage, _config: &AppConfig) {
    refresh_snapshots(app);
}

fn refresh_snapshots(app: &AppHandle) {
    #[cfg(target_os = "linux")]
    linux::refresh_usage(app);
    // AppIndicator has no tooltip. Its label/menu refresh above owns the
    // complete Linux update, including main-thread-only native tray handles.
    #[cfg(not(target_os = "linux"))]
    refresh_tooltip(app);
}

#[cfg(not(target_os = "linux"))]
fn refresh_tooltip(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let Some(state) = app.try_state::<Arc<AppState>>() else {
            return;
        };
        let usage = state.usage.read().await.clone();
        let antigravity = state.antigravity_usage.read().await.clone();
        let config = state.config.read().await.clone();
        let ui_app = app.clone();
        let _ = app.run_on_main_thread(move || {
            update_snapshot(&ui_app, &usage, &antigravity, &config);
        });
    });
}

#[cfg(not(target_os = "linux"))]
fn update_snapshot(
    app: &AppHandle,
    usage: &CodexUsage,
    antigravity: &AntigravityUsage,
    config: &AppConfig,
) {
    let values: Vec<_> = usage
        .visible_windows(true, true)
        .into_iter()
        .map(quota_value)
        .collect();
    let mut tooltip = if values.is_empty() {
        format!(
            "Codex\n{}",
            if usage.status == "available" {
                "No quota windows reported"
            } else {
                &usage.status
            }
        )
    } else {
        format!("Codex\n{}", values.join("\n"))
    };
    if config.antigravity_enabled {
        let value = gemini_value(antigravity, config.uses_chinese());
        tooltip.push_str(&format!("\nAntigravity · Gemini\n{value}"));
    }
    if let Some(tray) = app.tray_by_id("main-tray") {
        let _ = tray.set_tooltip(Some(tooltip));
        #[cfg(target_os = "macos")]
        if let Err(error) = macos::update(&tray, config, usage, antigravity) {
            log::warn!("Unable to update menu bar quota display: {error}");
        }
    }
}

fn gemini_windows(usage: &AntigravityUsage) -> [Option<Option<f64>>; 2] {
    if usage.status != "available" {
        return [None, None];
    }
    // The two slots represent reported ordinary Gemini windows. An absent
    // slot stays absent; an explicitly unknown percentage is shown as a dash.
    let mut windows: [Option<Option<f64>>; 2] = [None, None];
    for quota in &usage.quotas {
        let Some(minutes) =
            ordinary_gemini_window(&quota.model_id, &quota.model_label, quota.window_minutes)
        else {
            continue;
        };
        let index = usize::from(minutes == 10_080);
        let remaining = quota
            .remaining_percent
            .filter(|value| value.is_finite() && (0.0..=100.0).contains(value));
        match windows[index] {
            None | Some(None) => windows[index] = Some(remaining),
            Some(Some(previous)) => {
                if remaining.is_some_and(|current| current < previous) {
                    windows[index] = Some(remaining);
                }
            }
        }
    }
    windows
}

fn gemini_cells(usage: &AntigravityUsage) -> [Option<String>; 2] {
    format_gemini_cells(gemini_windows(usage))
}

#[cfg(any(target_os = "macos", target_os = "linux", test))]
fn compact_gemini_windows(
    usage: &AntigravityUsage,
    config: &AppConfig,
) -> [Option<Option<f64>>; 2] {
    let all = gemini_windows(usage);
    select_compact_windows(all, config)
}

#[cfg(any(target_os = "macos", target_os = "linux", test))]
fn select_compact_windows<T: Copy>(all: [Option<T>; 2], config: &AppConfig) -> [Option<T>; 2] {
    let [five_hour, weekly] = all;
    match (config.compact_show_five_hour, config.compact_show_weekly) {
        (true, false) if five_hour.is_some() => [five_hour, None],
        (false, true) if weekly.is_some() => [None, weekly],
        (false, false) => [None, None],
        _ => all,
    }
}

fn format_gemini_cells([session, weekly]: [Option<Option<f64>>; 2]) -> [Option<String>; 2] {
    let cell = |label: &str, remaining: Option<Option<f64>>| {
        remaining.map(|value| match value {
            Some(value) => format!("{label} {value:.0}%"),
            None => format!("{label} —"),
        })
    };
    [cell("5h", session), cell("W", weekly)]
}

pub(super) fn gemini_value(usage: &AntigravityUsage, _chinese: bool) -> String {
    join_quota_cells(gemini_cells(usage))
}

#[cfg(target_os = "linux")]
fn compact_gemini_value(usage: &AntigravityUsage, config: &AppConfig) -> String {
    join_quota_cells(format_gemini_cells(compact_gemini_windows(usage, config)))
}

fn join_quota_cells(cells: [Option<String>; 2]) -> String {
    let values: Vec<_> = cells.into_iter().flatten().collect();
    if values.is_empty() {
        "—".into()
    } else {
        values.join(" · ")
    }
}

fn normalized_quota_name(value: &str) -> String {
    value
        .to_ascii_lowercase()
        .replace(['_', '-'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn named_cadence(value: &str) -> Option<i64> {
    let normalized = normalized_quota_name(value);
    let mut words: Vec<_> = normalized.split_whitespace().collect();
    while words
        .last()
        .is_some_and(|word| matches!(*word, "limit" | "limits" | "quota" | "remaining"))
    {
        words.pop();
    }
    match words.join(" ").as_str() {
        "session" | "5h" | "5 hour" | "5 hours" | "five hour" | "five hours" => Some(300),
        "weekly" | "week" | "7d" => Some(10_080),
        _ => None,
    }
}

/// A model-specific Gemini allowance is distinct from the ordinary Gemini
/// Models pool even when both happen to have the same cadence or percentage.
fn ordinary_gemini_window(id: &str, label: &str, window_minutes: Option<i64>) -> Option<i64> {
    let scope = format!("{id} {label}").to_ascii_lowercase();
    if [
        "image",
        "imagen",
        "nanobanana",
        "autocomplete",
        "embedding",
        "audio",
        "video",
        "veo",
        "tts",
        "speech",
    ]
    .iter()
    .any(|word| scope.contains(word))
    {
        return None;
    }
    let segments: Vec<_> = id.split('/').collect();
    let leaf = normalized_quota_name(segments.last().copied().unwrap_or_default());
    let gemini_id_tail = leaf
        .strip_prefix("gemini models ")
        .or_else(|| leaf.strip_prefix("gemini "));
    let id_cadence = gemini_id_tail.and_then(named_cadence);
    if gemini_id_tail.is_some() && id_cadence.is_none() {
        return None;
    }
    let group_cadence = segments
        .iter()
        .take(segments.len().saturating_sub(1))
        .any(|part| {
            matches!(
                normalized_quota_name(part).as_str(),
                "gemini" | "gemini models"
            )
        })
        .then(|| named_cadence(&leaf))
        .flatten();
    let label = label.trim().to_ascii_lowercase();
    let label = label.strip_prefix("google ").unwrap_or(&label);
    let generic_label = matches!(label, "gemini" | "gemini models");
    let label_cadence = ["gemini models", "gemini"].into_iter().find_map(|prefix| {
        let rest = label.strip_prefix(prefix)?.trim_start();
        let first = rest.chars().next()?;
        if !matches!(first, '·' | ':' | '|' | '/' | '–' | '-') {
            return None;
        }
        named_cadence(rest[first.len_utf8()..].trim())
    });
    if id_cadence.is_none() && group_cadence.is_none() && label_cadence.is_none() && !generic_label
    {
        return None;
    }
    window_minutes
        .filter(|minutes| matches!(*minutes, 300 | 10_080))
        .or(id_cadence)
        .or(group_cadence)
        .or(label_cadence)
}

#[cfg(test)]
mod gemini_summary_tests {
    use super::{gemini_value, ordinary_gemini_window};
    use crate::antigravity::AntigravityUsage;
    use serde_json::{Value, json};

    fn snapshot(rows: Value) -> AntigravityUsage {
        let mut usage = AntigravityUsage::connecting();
        usage.status = "available".into();
        usage.quotas = serde_json::from_value(rows).unwrap();
        usage
    }

    fn row(id: &str, label: &str, remaining: Option<f64>) -> Value {
        json!({"modelId": id, "modelLabel": label, "remainingPercent": remaining,
            "resetAt": null, "resetDescription": null})
    }

    #[test]
    fn tray_shows_each_reported_ordinary_gemini_window_in_cadence_order() {
        let usage = snapshot(json!([
            row(
                "group-0/gemini-weekly",
                "Gemini Models · Weekly Limit Remaining",
                Some(28.0)
            ),
            row(
                "group-1/third-party-weekly",
                "Claude and GPT models · Weekly",
                Some(2.0)
            ),
            row(
                "group-0/gemini-session",
                "Gemini Models · Five Hour Limit Remaining",
                Some(49.0)
            ),
            row(
                "group-0/gemini-argon-weekly",
                "Gemini Models · Weekly",
                Some(1.0)
            ),
            row(
                "group-0/gemini-image-weekly",
                "Gemini Models · Weekly",
                Some(0.0)
            )
        ]));
        assert_eq!(gemini_value(&usage, false), "5h 49% · W 28%");
    }

    #[test]
    fn weekly_only_unknown_and_zero_do_not_invent_an_entitlement() {
        let unknown = snapshot(json!([row(
            "gemini-weekly",
            "Gemini Models · Weekly",
            None
        )]));
        assert_eq!(gemini_value(&unknown, false), "W —");
        let zero = snapshot(json!([row(
            "gemini-weekly",
            "Gemini Models · Weekly",
            Some(0.0)
        )]));
        assert_eq!(gemini_value(&zero, false), "W 0%");
        assert_eq!(gemini_value(&AntigravityUsage::connecting(), false), "—");
    }

    #[test]
    fn duplicate_windows_prefer_measured_quota_and_do_not_conflate_models() {
        let usage = snapshot(json!([
            row("gemini/session", "Gemini · Session", None),
            row(
                "group-0/gemini-session",
                "Gemini Models · Session",
                Some(80.0)
            ),
            row(
                "group-0/gemini-session",
                "Gemini Models · Session",
                Some(60.0)
            ),
            row("gemini-pro", "Gemini Pro", Some(1.0))
        ]));
        assert_eq!(gemini_value(&usage, false), "5h 60%");
        assert_eq!(
            ordinary_gemini_window("unknown", "Gemini Pro", Some(300)),
            None
        );
        assert_eq!(
            ordinary_gemini_window("unknown", "Gemini Models", Some(300)),
            Some(300)
        );
        assert_eq!(
            ordinary_gemini_window("gemini-weekly", "Gemini Models", Some(300)),
            Some(300)
        );
    }
}

fn quota_window_label(minutes: i64) -> String {
    match minutes {
        10_080 => "W".into(),
        minutes if minutes % 60 == 0 => format!("{}h", minutes / 60),
        minutes => format!("{minutes}m"),
    }
}

fn quota_value(window: &UsageWindow) -> String {
    let label = quota_window_label(window.window_minutes);
    format!("{label} {:.0}%", window.remaining_percent)
}

#[cfg(target_os = "macos")]
fn menu_bar_icon() -> tauri::Result<tauri::image::Image<'static>> {
    tauri::image::Image::from_bytes(include_bytes!("../../icons/tray-icon.png"))
}

#[cfg(target_os = "macos")]
fn compact_menu_bar_title(config: &AppConfig, usage: &CodexUsage) -> String {
    if !config.compact_widget_enabled {
        return String::new();
    }
    let windows = select_compact_windows([usage.five_hour.as_ref(), usage.weekly.as_ref()], config);
    let other = ((config.compact_show_five_hour && config.compact_show_weekly)
        || windows.iter().all(Option::is_none))
    .then_some(usage.other_windows.iter());
    let values: Vec<_> = windows
        .into_iter()
        .flatten()
        .chain(other.into_iter().flatten())
        .map(|window| {
            if config.macos_menu_bar_show_window_labels {
                quota_value(window)
            } else {
                format!("{:.0}%", window.remaining_percent)
            }
        })
        .collect();
    if values.is_empty() {
        "—".into()
    } else {
        values.join(" · ")
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::compact_menu_bar_title;
    use crate::codex::usage::parse_rate_limits_response;
    use crate::config::AppConfig;
    use serde_json::json;

    fn snapshot(five_hour: bool) -> crate::codex::usage::CodexUsage {
        parse_rate_limits_response(&json!({ "rateLimits": {
            "primary": { "windowDurationMins": 10080, "usedPercent": 35 },
            "secondary": if five_hour { json!({ "windowDurationMins": 300, "usedPercent": 20 }) } else { json!(null) }
        }})).unwrap()
    }

    #[test]
    fn menu_bar_title_only_appears_in_compact_mode() {
        let mut config = AppConfig::default();
        config.compact_widget_enabled = true;
        config.pet_enabled = false;
        assert_eq!(
            compact_menu_bar_title(&config, &snapshot(true)),
            "5h 80% · W 65%"
        );

        config.compact_widget_enabled = false;
        config.pet_enabled = true;
        assert_eq!(compact_menu_bar_title(&config, &snapshot(true)), "");

        config.pet_enabled = false;
        assert_eq!(compact_menu_bar_title(&config, &snapshot(true)), "");
    }

    #[test]
    fn menu_bar_adapts_to_weekly_only_and_restores_five_hour() {
        let mut config = AppConfig::default();
        config.compact_widget_enabled = true;
        assert_eq!(compact_menu_bar_title(&config, &snapshot(false)), "W 65%");
        config.compact_show_weekly = false;
        assert_eq!(compact_menu_bar_title(&config, &snapshot(false)), "W 65%");
        assert_eq!(compact_menu_bar_title(&config, &snapshot(true)), "5h 80%");
    }

    #[test]
    fn no_quota_is_not_invented_as_full_or_zero() {
        let mut config = AppConfig::default();
        config.compact_widget_enabled = true;
        let usage = parse_rate_limits_response(
            &json!({ "rateLimits": { "primary": null, "secondary": null }}),
        )
        .unwrap();
        assert_eq!(compact_menu_bar_title(&config, &usage), "—");
    }
}

fn request_refresh(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Some(sender) = app
            .state::<Arc<AppState>>()
            .codex_control
            .read()
            .await
            .clone()
        {
            let _ = sender.try_send(CodexControl::Refresh);
        }
        if let Some(sender) = app
            .state::<Arc<AppState>>()
            .antigravity_control
            .read()
            .await
            .clone()
        {
            let _ = sender.try_send(AntigravityControl::Refresh);
        }
    });
}

fn select_display(app: &AppHandle, mode: &'static str) {
    // Assign the order in the synchronous menu callback, before spawning.
    // Tokio tasks can start in a different order during rapid Linux clicks.
    #[cfg(target_os = "linux")]
    let generation = linux::next_display_selection();
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        #[cfg(target_os = "linux")]
        let Some(_guard) = linux::lock_display_selection(generation).await else {
            return;
        };
        let state = app.state::<Arc<AppState>>();
        let snapshot = {
            let mut config = state.config.write().await;
            config.compact_widget_enabled = mode == "compact";
            config.pet_enabled = mode == "pet";
            config.clone()
        };
        if let Err(error) = crate::config::save(&app, &snapshot) {
            log::warn!("Unable to save desktop display mode: {error}");
        }
        if let Err(error) = windows::apply_display_config(&app, &snapshot) {
            log::warn!("Unable to apply desktop display mode: {error}");
        }
        sync_menu(&app, &snapshot);
        let _ = app.emit("config-updated", snapshot);
    });
}

fn toggle_startup(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let state = app.state::<Arc<AppState>>();
        let enabled = !state.config.read().await.launch_at_startup;
        let result = if enabled {
            app.autolaunch().enable()
        } else {
            app.autolaunch().disable()
        };
        if let Err(error) = result {
            log::warn!("Unable to update startup registration: {error}");
            return;
        }
        let snapshot = {
            let mut config = state.config.write().await;
            config.launch_at_startup = enabled;
            config.clone()
        };
        if let Err(error) = crate::config::save(&app, &snapshot) {
            log::warn!("Unable to save startup preference: {error}");
        }
        sync_menu(&app, &snapshot);
        let _ = app.emit("config-updated", snapshot);
    });
}
