#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod service;

use devices::{keyboard, mouse};
use service::{KeyboardJob, MouseJob, Service, Snapshot};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, State, WindowEvent};

#[tauri::command]
async fn snapshot(s: State<'_, Service>) -> Result<Snapshot, ()> {
    Ok(s.snapshot())
}

/// Reads the mouse's settings. The only thing that does, and only when the mouse page asks.
#[tauri::command]
async fn mouse_load(s: State<'_, Service>) -> Result<mouse::Settings, String> {
    s.mouse(MouseJob::Load).await
}

#[tauri::command]
async fn mouse_set(s: State<'_, Service>, settings: mouse::Settings) -> Result<mouse::Settings, String> {
    s.mouse(MouseJob::Set(settings)).await
}

#[tauri::command]
async fn keyboard_set(s: State<'_, Service>, settings: keyboard::Settings) -> Result<(), String> {
    s.keyboard(KeyboardJob::Set(settings)).await
}

#[tauri::command]
async fn keyboard_colors(s: State<'_, Service>, colors: Vec<keyboard::Rgb>) -> Result<(), String> {
    s.keyboard(KeyboardJob::Colors(colors)).await
}

#[tauri::command]
async fn keyboard_palettes(s: State<'_, Service>, palettes: Vec<[keyboard::Rgb; 7]>) -> Result<(), String> {
    s.keyboard(KeyboardJob::Palettes(palettes)).await
}

fn show(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| show(app)))
        .invoke_handler(tauri::generate_handler![snapshot, mouse_load, mouse_set, keyboard_set, keyboard_colors, keyboard_palettes])
        .setup(|app| {
            let open = MenuItem::with_id(app, "open", "Open NightCave", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open, &PredefinedMenuItem::separator(app)?, &quit])?;
            TrayIconBuilder::with_id("tray")
                .icon(app.default_window_icon().expect("bundled icon").clone())
                .tooltip("NightCave")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, e| match e.id.as_ref() {
                    "open" => show(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, e| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                        show(tray.app_handle());
                    }
                })
                .build(app)?;
            app.manage(Service::start(app.handle().clone()));
            Ok(())
        })
        // Closing keeps the battery levels in the tray; Quit there ends it.
        .on_window_event(|w, e| {
            if let WindowEvent::CloseRequested { api, .. } = e {
                api.prevent_close();
                let _ = w.hide();
            }
        })
        .run(tauri::generate_context!())
        .expect("NightCave failed to start");
}
