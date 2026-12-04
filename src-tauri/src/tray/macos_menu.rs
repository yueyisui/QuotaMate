use tauri::{
    App, Wry,
    menu::{CheckMenuItem, Submenu},
};

use crate::config::AppConfig;

use super::sources::SourceMenu;

pub(super) struct DisplayMenus {
    pub(super) modes: Submenu<Wry>,
    pub(super) sources: SourceMenu,
    compact: CheckMenuItem<Wry>,
    pet: CheckMenuItem<Wry>,
    hidden: CheckMenuItem<Wry>,
}

impl DisplayMenus {
    pub(super) fn new(app: &App, config: &AppConfig) -> tauri::Result<Self> {
        let check = |id, label| CheckMenuItem::with_id(app, id, label, true, false, None::<&str>);
        let compact = check("show_compact", "Menu bar quota")?;
        let pet = check("show_pet", "Desktop pet")?;
        let hidden = check("hide_display", "Icon only")?;
        let modes = Submenu::with_items(app, "Display mode", true, &[&compact, &pet, &hidden])?;
        let sources = SourceMenu::new(app, config)?;
        Ok(Self {
            modes,
            sources,
            compact,
            pet,
            hidden,
        })
    }

    pub(super) fn sync(&self, config: &AppConfig, chinese: bool) {
        let labels = if chinese {
            ("显示方式", "菜单栏额度", "桌面宠物", "仅显示图标")
        } else {
            ("Display mode", "Menu bar quota", "Desktop pet", "Icon only")
        };
        let _ = self.modes.set_text(labels.0);
        self.sources.sync(config, chinese);
        let _ = self.compact.set_text(labels.1);
        let _ = self.pet.set_text(labels.2);
        let _ = self.hidden.set_text(labels.3);
        let _ = self.compact.set_checked(config.compact_widget_enabled);
        let _ = self.pet.set_checked(config.pet_enabled);
        let _ = self
            .hidden
            .set_checked(!config.compact_widget_enabled && !config.pet_enabled);
    }
}
