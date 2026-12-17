use tray_icon::{TrayIconBuilder, Icon};
use tray_icon::menu::{Menu, MenuItem, Submenu, CheckMenuItem, PredefinedMenuItem};
use winit;

mod icon;

fn main() {
    println!("---------> \nTesting menubar app!");

    menubar_app();
}

pub fn menubar_app () {



    let icn = match Icon::from_rgba(icon::ICON_RGBA.to_vec(), 32, 32) {
        Ok(icn) => {
            icn
        }
        Err(e) => {
            println!("icon couldn't be read: {e}");
            return;
        }
    };

    let menu = Menu::new();

    // Simple clickable item
        let open = MenuItem::with_id("open", "Open", true, None);
        let about = MenuItem::with_id("about", "About", true, None);

        // A checkbox
        let autostart = CheckMenuItem::with_id("autostart", "Launch at startup", true, false, None);

        // A nested submenu
        let submenu = Submenu::with_id("settings", "Settings", true);
        let toggle = MenuItem::with_id("toggle", "Show dock icon", true, None);
        submenu.append(&toggle).unwrap();

        menu.append(&open).unwrap();
        menu.append(&about).unwrap();
        menu.append(&autostart).unwrap();
        menu.append(&submenu).unwrap();

        // Built-in platform items (native look, auto-localized)
        //menu.append(&PredefinedMenuItem::separator()).unwrap();
        //menu.append(&PredefinedMenuItem::quit().unwrap()).unwrap();

    let tray_icon = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("system-tray - tray icon library!")
        .with_icon(icn)
        .build()
        .unwrap();

    let event_loop = winit::event_loop::EventLoop::new().unwrap();
    event_loop.run(move |_event, target| {
        let _ = &tray_icon;
    }).unwrap();

}
