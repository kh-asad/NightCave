#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod service;

use devices::{keyboard, mouse};
use service::{KeyboardJob, MouseJob, Service, Snapshot};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, State, Theme, Window, WindowEvent};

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

/// Light, dark, or none to follow Windows. The title bar follows through `ThemeChanged`.
#[tauri::command]
async fn set_theme(window: Window, theme: Option<Theme>) -> Result<(), String> {
    window.set_theme(theme).map_err(|e| e.to_string())
}

fn show(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

#[link(name = "dwmapi")]
extern "system" {
    fn DwmSetWindowAttribute(window: *mut std::ffi::c_void, attribute: u32, value: *const u32, size: u32) -> i32;
}

/// Gives the title bar the same colours as the page (`--desk` and `--ink` in app.css).
/// Windows 10 can't do this and keeps its own.
fn color_title_bar(window: &Window, theme: Theme) {
    const CAPTION: u32 = 35;
    const TEXT: u32 = 36;
    let (desk, ink) = if theme == Theme::Dark { (0x102d26, 0xeee7d3) } else { (0xeee7d3, 0x12382f) };
    let Ok(hwnd) = window.hwnd() else { return };
    for (attribute, rgb) in [(CAPTION, desk), (TEXT, ink)] {
        let bgr = u32::swap_bytes(rgb) >> 8;
        // SAFETY: the window is alive, and both attributes are a 4-byte colour.
        unsafe { DwmSetWindowAttribute(hwnd.0, attribute, &bgr, 4) };
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| show(app)))
        .invoke_handler(tauri::generate_handler![snapshot, mouse_load, mouse_set, keyboard_set, keyboard_colors, keyboard_palettes, set_theme])
        .setup(|app| {
            let open = MenuItem::with_id(app, "open", "Open NightCave", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open, &PredefinedMenuItem::separator(app)?, &quit])?;
            TrayIconBuilder::with_id("tray")
                .icon(tauri::include_image!("icons/32x32.png")) // the simpler drawing, for small sizes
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
            if let Some(w) = app.get_webview_window("main").map(|w| w.as_ref().window()) {
                color_title_bar(&w, w.theme().unwrap_or(Theme::Light));
            }
            app.manage(Service::start(app.handle().clone()));
            Ok(())
        })
        // Closing keeps the battery levels in the tray; Quit there ends it.
        .on_window_event(|w, e| match e {
            WindowEvent::CloseRequested { api, .. } => {
                api.prevent_close();
                let _ = w.hide();
            }
            WindowEvent::ThemeChanged(theme) => color_title_bar(w, *theme),
            _ => {}
        })
        .run(tauri::generate_context!())
        .expect("NightCave failed to start");
}
