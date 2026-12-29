use freya::{
    prelude::*,
    tray::{
        TrayEvent, TrayIcon, TrayIconBuilder,
        menu::{Menu, MenuEvent, MenuItem},
    },
};

const QUIT_ID: &str = "quit";
const ICON: &[u8] = include_bytes!("../assets/tray.png");

pub(crate) fn icon() -> TrayIcon {
    let menu = Menu::new();
    menu.append(&MenuItem::with_id(QUIT_ID, "終了", true, None))
        .expect("the tray menu accepts a menu item");
    TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("Puddle")
        .with_icon(LaunchConfig::tray_icon(ICON))
        .build()
        .expect("the system tray accepts an icon")
}

pub(crate) fn handle(event: TrayEvent, mut context: RendererContext) {
    if let TrayEvent::Menu(MenuEvent { id }) = event
        && id == QUIT_ID
    {
        context.exit();
    }
}
