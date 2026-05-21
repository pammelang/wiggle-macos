#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
};
use tokio::sync::watch;

mod prompts;
mod wiggle;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RunState {
    Stopped,
    Running,
    Paused,
}

fn main() {
    let (tx, rx) = watch::channel(RunState::Stopped);

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .setup(move |app| {
            #[cfg(target_os = "macos")]
            {
                let _ = app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            }

            let start = MenuItem::with_id(app, "start", "Start", true, None::<&str>)?;
            let cont = MenuItem::with_id(app, "continue", "Continue", true, None::<&str>)?;
            let stop = MenuItem::with_id(app, "stop", "Stop", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&start, &cont, &stop, &quit])?;

            let icon = app
                .default_window_icon()
                .cloned()
                .ok_or("missing default icon")?;

            let tx_clone = tx.clone();
            let app_handle = app.handle().clone();

            TrayIconBuilder::with_id("main")
                .icon(icon)
                .icon_as_template(true)
                .menu(&menu)
                .show_menu_on_left_click(true)
                .on_menu_event(move |_app, event| match event.id.as_ref() {
                    "start" => {
                        let _ = std::process::Command::new("open")
                            .args(["-a", "Terminal"])
                            .spawn();
                        let _ = tx_clone.send(RunState::Running);
                    }
                    "continue" => {
                        let _ = tx_clone.send(RunState::Running);
                    }
                    "stop" => {
                        let _ = tx_clone.send(RunState::Stopped);
                    }
                    "quit" => {
                        app_handle.exit(0);
                    }
                    _ => {}
                })
                .build(app)?;

            let task_app = app.handle().clone();
            let task_tx = tx.clone();
            tauri::async_runtime::spawn(wiggle::run(rx, task_tx, task_app));

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
