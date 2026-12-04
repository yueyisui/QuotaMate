use block2::RcBlock;
use objc2::{
    AnyThread, MainThreadMarker,
    rc::Retained,
    runtime::{AnyObject, Bool},
};
use objc2_app_kit::{
    NSCellImagePosition, NSFont, NSFontAttributeName, NSFontWeightMedium, NSImage, NSStringDrawing,
};
use objc2_foundation::{NSData, NSDictionary, NSPoint, NSRect, NSSize, NSString};
use tauri::tray::TrayIcon;

use crate::{antigravity::AntigravityUsage, codex::usage::CodexUsage, config::AppConfig};

use super::{
    compact_gemini_windows, compact_menu_bar_title, quota_window_label, select_compact_windows,
};

const LOGO_SIZE: f64 = 15.0;
const FONT_SIZE: f64 = 9.5;
const ROW_STEP: f64 = 10.5;
const IMAGE_HEIGHT: f64 = 22.0;
const GAP: f64 = 4.0;
const GRID_FONT_SIZE: f64 = 8.0;
const GRID_ROW_STEP: f64 = 7.2;
const GRID_LOGO_SIZE: f64 = 8.0;
const GRID_COLUMN_GAP: f64 = 3.0;
const LOGO_PNG: &[u8] = include_bytes!("../../icons/tray-icon.png");

type Cells = [Option<String>; 2];
type StackedRow = [Option<QuotaCell>; 2];
type TextAttributes = NSDictionary<NSString, AnyObject>;

struct QuotaCell {
    period: String,
    value: String,
}

impl QuotaCell {
    fn text(&self, include_period: bool) -> String {
        if include_period {
            format!("{} {}", self.period, self.value)
        } else {
            self.value.clone()
        }
    }
}

#[derive(Clone, Copy)]
struct Parts {
    logo: bool,
    providers: bool,
    windows: bool,
}

impl From<&AppConfig> for Parts {
    fn from(config: &AppConfig) -> Self {
        Self {
            logo: config.macos_menu_bar_show_logo,
            providers: config.macos_menu_bar_show_provider_labels,
            windows: config.macos_menu_bar_show_window_labels,
        }
    }
}

enum Readout {
    Title(String),
    Stacked([StackedRow; 2]),
    Grid {
        codex: Option<Cells>,
        gemini: Option<Cells>,
    },
}

fn readout(config: &AppConfig, codex: &CodexUsage, antigravity: &AntigravityUsage) -> Readout {
    let show_codex = config.compact_show_codex;
    let show_gemini = config.antigravity_enabled && config.compact_show_antigravity;
    if !config.compact_widget_enabled || (!show_codex && !show_gemini) {
        return Readout::Title(String::new());
    }
    if config.macos_menu_bar_layout == "grid" {
        return Readout::Grid {
            codex: show_codex.then(|| codex_percentages(codex, config)),
            gemini: show_gemini
                .then(|| compact_gemini_windows(antigravity, config).map(format_percentage)),
        };
    }
    if show_codex && show_gemini {
        return Readout::Stacked([
            codex_cells(codex, config),
            gemini_stacked_cells(antigravity, config),
        ]);
    }
    let (label, title) = if show_codex {
        ("C", compact_menu_bar_title(config, codex))
    } else {
        ("G", single_gemini_title(antigravity, config))
    };
    if config.macos_menu_bar_show_provider_labels {
        Readout::Title(format!("{label} {title}"))
    } else {
        Readout::Title(title)
    }
}

fn single_gemini_title(usage: &AntigravityUsage, config: &AppConfig) -> String {
    let cells = gemini_stacked_cells(usage, config);
    let values: Vec<_> = cells
        .iter()
        .flatten()
        .map(|cell| cell.text(config.macos_menu_bar_show_window_labels))
        .collect();
    if values.is_empty() {
        "—".into()
    } else {
        values.join(" · ")
    }
}

pub(super) fn update(
    tray: &TrayIcon,
    config: &AppConfig,
    codex: &CodexUsage,
    antigravity: &AntigravityUsage,
) -> tauri::Result<()> {
    let readout = readout(config, codex, antigravity);
    let parts = Parts::from(config);

    tray.with_inner_tray_icon(move |inner| {
        let Some((status_item, mtm)) = inner.ns_status_item().zip(MainThreadMarker::new()) else {
            return;
        };
        let Some(button) = status_item.button(mtm) else {
            return;
        };
        let (image, title) = match readout {
            Readout::Stacked(rows) => (Some(stacked_image(rows, parts)), String::new()),
            Readout::Grid { codex, gemini } => {
                (Some(grid_image(codex, gemini, parts)), String::new())
            }
            Readout::Title(title) => {
                // Keep the menu entry available in pet and hidden modes.
                let logo = (parts.logo || title.is_empty()).then(load_logo).flatten();
                if let Some(logo) = &logo {
                    logo.setSize(NSSize::new(18.0, 18.0));
                }
                (logo, title)
            }
        };
        if let Some(image) = &image {
            image.setTemplate(true);
        }
        button.setImage(image.as_deref());
        button.setImagePosition(match (image.is_some(), title.is_empty()) {
            (false, _) => NSCellImagePosition::NoImage,
            (true, true) => NSCellImagePosition::ImageOnly,
            (true, false) => NSCellImagePosition::ImageLeft,
        });
        // Tauri's tray target resizes to the new button frame when setting the
        // title. Keep its hit area, event handlers, and detail panel anchor.
        inner.set_title(Some(title));
    })
}

fn codex_cells(usage: &CodexUsage, config: &AppConfig) -> StackedRow {
    let mut windows =
        select_compact_windows([usage.five_hour.as_ref(), usage.weekly.as_ref()], config);
    if (config.compact_show_five_hour && config.compact_show_weekly)
        || windows.iter().all(Option::is_none)
    {
        let mut other = usage.other_windows.iter();
        for window in &mut windows {
            if window.is_none() {
                *window = other.next();
            }
        }
    }
    windows.map(|window| {
        window.map(|window| QuotaCell {
            period: quota_window_label(window.window_minutes),
            value: format!("{:.0}%", window.remaining_percent),
        })
    })
}

fn gemini_stacked_cells(usage: &AntigravityUsage, config: &AppConfig) -> StackedRow {
    let [five_hour, weekly] = compact_gemini_windows(usage, config).map(format_percentage);
    [
        five_hour.map(|value| QuotaCell {
            period: "5h".into(),
            value,
        }),
        weekly.map(|value| QuotaCell {
            period: "W".into(),
            value,
        }),
    ]
}

fn codex_percentages(usage: &CodexUsage, config: &AppConfig) -> Cells {
    select_compact_windows([usage.five_hour.as_ref(), usage.weekly.as_ref()], config)
        .map(|window| window.map(|window| format!("{:.0}%", window.remaining_percent)))
}

fn format_percentage(reported_window: Option<Option<f64>>) -> Option<String> {
    reported_window.map(|remaining| match remaining {
        Some(value) => format!("{value:.0}%"),
        None => "—".into(),
    })
}

fn text_attributes(font_size: f64) -> Retained<TextAttributes> {
    // NSFontAttributeName expects an NSFont instance.
    let font =
        NSFont::monospacedDigitSystemFontOfSize_weight(font_size, unsafe { NSFontWeightMedium });
    let font: &AnyObject = &font;
    NSDictionary::from_slices(&[unsafe { NSFontAttributeName }], &[font])
}

fn load_logo() -> Option<Retained<NSImage>> {
    NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(LOGO_PNG))
}

fn measure(text: &str, attributes: &TextAttributes) -> NSSize {
    // Attributes are limited to NSFontAttributeName and an NSFont.
    unsafe { NSString::from_str(text).sizeWithAttributes(Some(attributes)) }
}

fn draw_text(text: &str, point: NSPoint, attributes: &TextAttributes) {
    // Attributes are limited to NSFontAttributeName and an NSFont.
    unsafe { NSString::from_str(text).drawAtPoint_withAttributes(point, Some(attributes)) }
}

fn draw_logo(point: NSPoint, size: f64) {
    if let Some(logo) = load_logo() {
        logo.drawInRect(NSRect::new(point, NSSize::new(size, size)));
    }
}

fn aligned_stacked_cells(rows: [StackedRow; 2], show_periods: bool) -> [Cells; 2] {
    let shared_periods = [0, 1].map(|index| {
        rows.iter()
            .find_map(|row| row[index].as_ref().map(|cell| cell.period.clone()))
    });
    rows.map(|row| {
        let mut cells: Cells = std::array::from_fn(|index| {
            let peer_period = shared_periods[index].as_deref();
            if let Some(cell) = row[index].as_ref() {
                Some(cell.text(show_periods))
            } else {
                peer_period.map(|period| {
                    if show_periods && matches!(period, "5h" | "W") {
                        format!("{period} —")
                    } else {
                        "—".into()
                    }
                })
            }
        });
        if cells.iter().all(Option::is_none) {
            cells[0] = Some("—".into());
        }
        cells
    })
}

fn stacked_image(rows: [StackedRow; 2], parts: Parts) -> Retained<NSImage> {
    let description = format!(
        "QuotaMate, Codex {}, Gemini {}",
        stacked_description(&rows[0]),
        stacked_description(&rows[1]),
    );
    let rows = aligned_stacked_cells(rows, parts.windows);
    let attributes = text_attributes(FONT_SIZE);
    let size = |text: &str| measure(text, &attributes);
    let label_size = size("C").width.max(size("G").width).ceil();
    let text_height = size("100%").height;
    let label_x = if parts.logo { LOGO_SIZE + GAP } else { 0.0 };
    let mut width = if parts.providers {
        label_x + label_size
    } else if parts.logo {
        LOGO_SIZE
    } else {
        0.0
    };
    let mut positions = [0.0; 2];
    for (index, widest_supported) in ["5h 100%", "W 100%"].into_iter().enumerate() {
        let present: Vec<_> = rows
            .iter()
            .filter_map(|row| row[index].as_deref())
            .collect();
        if present.is_empty() {
            continue;
        }
        if width > 0.0 {
            width += GAP;
        }
        positions[index] = width;
        // Reserve room for three digits so refreshing a quota doesn't shift
        // other menu bar items whenever the percentage crosses 10% or 100%.
        let minimum = if present.iter().all(|text| *text == "—") {
            size("—").width
        } else {
            size(if parts.windows {
                widest_supported
            } else {
                "100%"
            })
            .width
        };
        width += present
            .iter()
            .fold(minimum, |largest, text| largest.max(size(text).width))
            .ceil();
    }

    // Capture only plain layout values. The drawing handler
    // can be called at different backing scales and creates its own text attributes.
    let draw = RcBlock::new(move |rect: NSRect| {
        let origin = rect.origin;
        if parts.logo {
            draw_logo(
                NSPoint::new(origin.x, origin.y + (IMAGE_HEIGHT - LOGO_SIZE) / 2.0),
                LOGO_SIZE,
            );
        }
        let attributes = text_attributes(FONT_SIZE);
        for (index, (label, row)) in ["C", "G"].into_iter().zip(&rows).enumerate() {
            let y = origin.y
                + (IMAGE_HEIGHT - text_height - ROW_STEP) / 2.0
                + if index == 0 { ROW_STEP } else { 0.0 };
            if parts.providers {
                draw_text(label, NSPoint::new(origin.x + label_x, y), &attributes);
            }
            for (cell, x) in row.iter().zip(positions) {
                if let Some(text) = cell {
                    draw_text(text, NSPoint::new(origin.x + x, y), &attributes);
                }
            }
        }
        Bool::YES
    });
    let image = NSImage::imageWithSize_flipped_drawingHandler(
        NSSize::new(width, IMAGE_HEIGHT),
        false,
        &draw,
    );
    image.setAccessibilityDescription(Some(&NSString::from_str(&description)));
    image
}

fn grid_image(codex: Option<Cells>, gemini: Option<Cells>, parts: Parts) -> Retained<NSImage> {
    let mut description = "QuotaMate".to_owned();
    let columns: Vec<_> = [("C", "Codex", codex), ("G", "Gemini", gemini)]
        .into_iter()
        .filter_map(|(label, name, cells)| {
            cells.map(|cells| {
                description.push_str(&format!(", {name} {}", grid_description(&cells)));
                (label, cells)
            })
        })
        .collect();

    let mut periods: Vec<_> = [0, 1]
        .into_iter()
        .filter(|&index| columns.iter().any(|(_, values)| values[index].is_some()))
        .map(Some)
        .collect();
    if periods.is_empty() {
        periods.push(None);
    }
    let has_labels = parts.windows && periods.iter().any(Option::is_some);
    let row_count = periods.len() + usize::from(parts.providers);
    let row_step = if row_count == 3 {
        GRID_ROW_STEP
    } else {
        ROW_STEP
    };
    let row_span = (row_count - 1) as f64 * row_step;
    let attributes = text_attributes(GRID_FONT_SIZE);
    let logo_beside_labels = parts.logo && !parts.providers && has_labels;
    let label_start = if logo_beside_labels {
        GRID_LOGO_SIZE + GRID_COLUMN_GAP
    } else {
        0.0
    };
    let reserved_logo_width = if parts.logo && !logo_beside_labels {
        GRID_LOGO_SIZE
    } else {
        0.0
    };
    let label_width = if has_labels {
        periods
            .iter()
            .flatten()
            .map(|&index| measure(["5h", "W"][index], &attributes).width)
            .fold(reserved_logo_width, f64::max)
            .ceil()
    } else {
        reserved_logo_width
    };
    let col_start = if label_width > 0.0 {
        label_start + label_width + GRID_COLUMN_GAP
    } else {
        0.0
    };
    // Reserve the widest possible quota in each provider column.
    let value_width = measure("100%", &attributes).width.ceil();
    let width =
        col_start + (value_width + GRID_COLUMN_GAP) * columns.len() as f64 - GRID_COLUMN_GAP;
    let text_height = measure("100%", &attributes).height;
    let bottom = (IMAGE_HEIGHT - text_height - row_span) / 2.0;

    let draw = RcBlock::new(move |rect: NSRect| {
        let attributes = text_attributes(GRID_FONT_SIZE);
        let row_bottom = |row: usize| rect.origin.y + bottom + row_span - row as f64 * row_step;
        let draw_centered = |text: &str, center: f64, row: usize| {
            let x = rect.origin.x + center - measure(text, &attributes).width / 2.0;
            draw_text(text, NSPoint::new(x, row_bottom(row)), &attributes);
        };
        if parts.logo {
            let y = if parts.providers {
                row_bottom(0) + (text_height - GRID_LOGO_SIZE) / 2.0
            } else {
                rect.origin.y + (IMAGE_HEIGHT - GRID_LOGO_SIZE) / 2.0
            };
            let x = if logo_beside_labels {
                0.0
            } else {
                (label_width - GRID_LOGO_SIZE) / 2.0
            };
            draw_logo(NSPoint::new(rect.origin.x + x, y), GRID_LOGO_SIZE);
        }
        let first_value_row = usize::from(parts.providers);
        if has_labels {
            for (row, period) in periods.iter().enumerate() {
                if let Some(index) = period {
                    draw_centered(
                        ["5h", "W"][*index],
                        label_start + label_width / 2.0,
                        first_value_row + row,
                    );
                }
            }
        }
        for (index, (label, values)) in columns.iter().enumerate() {
            let center =
                col_start + index as f64 * (value_width + GRID_COLUMN_GAP) + value_width / 2.0;
            if parts.providers {
                draw_centered(label, center, 0);
            }
            for (row, period) in periods.iter().enumerate() {
                let value = period
                    .and_then(|index| values[index].as_deref())
                    .unwrap_or("—");
                draw_centered(value, center, first_value_row + row);
            }
        }
        Bool::YES
    });
    let image = NSImage::imageWithSize_flipped_drawingHandler(
        NSSize::new(width, IMAGE_HEIGHT),
        false,
        &draw,
    );
    image.setAccessibilityDescription(Some(&NSString::from_str(&description)));
    image
}

fn grid_description(cells: &Cells) -> String {
    let windows: Vec<_> = ["5h", "W"]
        .into_iter()
        .zip(cells)
        .filter_map(|(label, value)| value.as_ref().map(|value| format!("{label} {value}")))
        .collect();
    if windows.is_empty() {
        "—".into()
    } else {
        windows.join(", ")
    }
}

fn stacked_description(cells: &StackedRow) -> String {
    let values: Vec<_> = cells.iter().flatten().map(|cell| cell.text(true)).collect();
    if values.is_empty() {
        "—".into()
    } else {
        values.join(", ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codex::usage::parse_rate_limits_response;
    use serde_json::json;

    #[test]
    fn grid_uses_separate_windows_and_respects_display_settings() {
        let mut config = AppConfig {
            compact_widget_enabled: true,
            macos_menu_bar_layout: "grid".into(),
            ..AppConfig::default()
        };
        let codex = parse_rate_limits_response(&json!({"rateLimits": {
            "primary": {"windowDurationMins": 1440, "usedPercent": 20},
            "secondary": {"windowDurationMins": 10080, "usedPercent": 34}
        }}))
        .unwrap();
        let mut gemini = AntigravityUsage::connecting();
        gemini.status = "available".into();
        gemini.quotas = serde_json::from_value(json!([
            {"modelId": "gemini/5h", "modelLabel": "Gemini Models · Five Hour", "remainingPercent": 0.0},
            {"modelId": "gemini/w", "modelLabel": "Gemini Models · Weekly", "remainingPercent": null}
        ])).unwrap();
        let Readout::Grid {
            codex: cells,
            gemini: gemini_cells,
        } = readout(&config, &codex, &gemini)
        else {
            panic!("expected grid layout")
        };
        assert_eq!(cells, Some([None, Some("66%".into())]));
        assert_eq!(gemini_cells, Some([Some("0%".into()), Some("—".into())]));

        config.compact_show_weekly = false;
        let Readout::Grid {
            codex: cells,
            gemini: gemini_cells,
        } = readout(&config, &codex, &gemini)
        else {
            panic!("expected grid layout")
        };
        assert_eq!(cells, Some([None, Some("66%".into())]));
        assert_eq!(gemini_cells, Some([Some("0%".into()), None]));

        config.compact_show_antigravity = false;
        assert!(matches!(
            readout(&config, &codex, &gemini),
            Readout::Grid { gemini: None, .. }
        ));
        config.compact_widget_enabled = false;
        config.pet_enabled = true;
        assert!(
            matches!(readout(&config, &codex, &gemini), Readout::Title(title) if title.is_empty())
        );
    }

    #[test]
    fn a_weekly_only_codex_row_keeps_the_session_column_blank() {
        let config = AppConfig {
            compact_show_weekly: false,
            ..AppConfig::default()
        };
        let usage = parse_rate_limits_response(&json!({"rateLimits": {
            "secondary": {"windowDurationMins": 10080, "usedPercent": 34}
        }}))
        .unwrap();
        let cells = codex_cells(&usage, &config).map(|cell| cell.map(|cell| cell.text(true)));
        assert_eq!(cells, [None, Some("W 66%".into())]);
    }

    #[test]
    fn other_window_lengths_keep_their_label_and_do_not_replace_weekly() {
        let usage = parse_rate_limits_response(&json!({"rateLimits": {
            "primary": {"windowDurationMins": 1440, "usedPercent": 20},
            "secondary": {"windowDurationMins": 10080, "usedPercent": 100}
        }}))
        .unwrap();
        assert_eq!(
            codex_cells(&usage, &AppConfig::default()).map(|cell| cell.map(|cell| cell.text(true))),
            [Some("24h 80%".into()), Some("W 0%".into())]
        );
    }

    #[test]
    fn codex_only_retains_percentages_when_all_labels_are_hidden() {
        let config = AppConfig {
            compact_widget_enabled: true,
            compact_show_antigravity: false,
            macos_menu_bar_show_logo: false,
            macos_menu_bar_show_provider_labels: false,
            macos_menu_bar_show_window_labels: false,
            ..AppConfig::default()
        };
        let usage = parse_rate_limits_response(&json!({"rateLimits": {
            "secondary": {"windowDurationMins": 10080, "usedPercent": 34}
        }}))
        .unwrap();
        assert!(
            matches!(readout(&config, &usage, &AntigravityUsage::connecting()), Readout::Title(title) if title == "66%")
        );
    }

    #[test]
    fn gemini_only_and_both_hidden_keep_an_independent_menu_entry() {
        let mut config = AppConfig {
            compact_widget_enabled: true,
            compact_show_codex: false,
            compact_show_antigravity: true,
            ..AppConfig::default()
        };
        let codex = parse_rate_limits_response(&json!({"rateLimits": {
            "primary": {"windowDurationMins": 300, "usedPercent": 50}
        }}))
        .unwrap();
        let mut gemini = AntigravityUsage::connecting();
        gemini.status = "available".into();
        gemini.quotas = serde_json::from_value(json!([
            {"modelId": "gemini/5h", "modelLabel": "Gemini Models · Five Hour", "remainingPercent": 0.0}
        ])).unwrap();
        assert!(matches!(
            readout(&config, &codex, &gemini),
            Readout::Title(title) if title == "G 5h 0%"
        ));
        config.macos_menu_bar_layout = "grid".into();
        assert!(matches!(
            readout(&config, &codex, &gemini),
            Readout::Grid { codex: None, gemini: Some([Some(value), None]) } if value == "0%"
        ));
        config.compact_show_antigravity = false;
        config.macos_menu_bar_show_logo = false;
        assert!(matches!(
            readout(&config, &codex, &gemini), Readout::Title(title) if title.is_empty()
        ));
        assert!(config.compact_widget_enabled);
    }

    #[test]
    fn missing_shared_slots_use_dashes_and_absent_columns_stay_absent() {
        let rows = || {
            let cell = |period: &str, value: &str| {
                Some(QuotaCell {
                    period: period.into(),
                    value: value.into(),
                })
            };
            [[None, cell("W", "66%")], [cell("5h", "0%"), None]]
        };
        assert_eq!(
            aligned_stacked_cells(rows(), true),
            [
                [Some("5h —".into()), Some("W 66%".into())],
                [Some("5h 0%".into()), Some("W —".into())],
            ]
        );
        let mut weekly_only = rows();
        weekly_only[1][0] = None;
        assert_eq!(
            aligned_stacked_cells(weekly_only, false),
            [[None, Some("66%".into())], [None, Some("—".into())],]
        );
    }
}
