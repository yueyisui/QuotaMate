mod cli;
mod discovery;
mod probe;
mod usage;

pub use probe::probe;
pub use usage::AntigravityUsage;

use std::{sync::Arc, time::Duration};

use tauri::{AppHandle, Emitter};
use tokio::{sync::mpsc, time};

use crate::app_state::AppState;

#[derive(Debug)]
pub enum AntigravityControl {
    Refresh,
    Shutdown,
}

/// Independent polling keeps an unavailable Antigravity instance from blocking
/// Codex. Only the short-lived discovery helpers belong to QuotaMate; it never
/// starts or terminates the user's Antigravity process.
pub async fn start(app: AppHandle, state: Arc<AppState>) {
    let (sender, mut receiver) = mpsc::channel(8);
    *state.antigravity_control.write().await = Some(sender);
    let mut next_refresh = time::Instant::now();
    let mut was_enabled = None;
    let mut tick = time::interval(Duration::from_secs(2));
    tick.set_missed_tick_behavior(time::MissedTickBehavior::Skip);
    loop {
        let force = tokio::select! {
            control = receiver.recv() => match control {
                Some(AntigravityControl::Shutdown) | None => break,
                Some(AntigravityControl::Refresh) => true,
            },
            _ = tick.tick() => false,
        };
        let config = state.config.read().await.clone();
        if !config.antigravity_enabled {
            if was_enabled != Some(false) {
                publish(&app, &state, AntigravityUsage::disabled()).await;
            }
            was_enabled = Some(false);
            continue;
        }
        let became_enabled = was_enabled != Some(true);
        was_enabled = Some(true);
        if !force && !became_enabled && time::Instant::now() < next_refresh {
            continue;
        }
        if became_enabled {
            publish(&app, &state, AntigravityUsage::connecting()).await;
        }
        // The probe future can be dropped immediately on disable/shutdown.
        // A disabled provider must never publish an in-flight old account.
        let mut pending = Box::pin(probe());
        let snapshot = loop {
            tokio::select! {
                snapshot = &mut pending => break Some(snapshot),
                control = receiver.recv() => match control {
                    Some(AntigravityControl::Shutdown) | None => {
                        *state.antigravity_control.write().await = None;
                        return;
                    },
                    Some(AntigravityControl::Refresh) => {},
                },
                _ = tick.tick() => {
                    if !state.config.read().await.antigravity_enabled {
                        break None;
                    }
                },
            }
        };
        let latest_config = state.config.read().await.clone();
        if latest_config.antigravity_enabled {
            if let Some(snapshot) = snapshot {
                publish(&app, &state, snapshot).await;
            }
            next_refresh = time::Instant::now()
                + Duration::from_secs(latest_config.refresh_interval.clamp(30, 3600));
        } else {
            publish(&app, &state, AntigravityUsage::disabled()).await;
            was_enabled = Some(false);
        }
    }
    *state.antigravity_control.write().await = None;
}

async fn publish(app: &AppHandle, state: &AppState, snapshot: AntigravityUsage) {
    *state.antigravity_usage.write().await = snapshot.clone();
    let _ = app.emit("antigravity-usage-updated", &snapshot);
    let config = state.config.read().await.clone();
    crate::tray::update_antigravity(app, &snapshot, &config);
}
