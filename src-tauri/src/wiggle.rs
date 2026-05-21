use crate::RunState;
use enigo::{Coordinate, Direction, Enigo, Key, Keyboard, Mouse, Settings};
use rand::{seq::SliceRandom, Rng};
use tauri::AppHandle;
use tokio::{
    sync::watch,
    time::{sleep, Duration},
};

const TICK_SECONDS: u64 = 10;
const TARGET_APP: &str = "Terminal";

fn frontmost_app_name() -> Option<String> {
    let out = std::process::Command::new("osascript")
        .args([
            "-e",
            "tell application \"System Events\" to get name of first application process whose frontmost is true",
        ])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn set_tray_title(app: &AppHandle, title: Option<&str>) {
    if let Some(tray) = app.tray_by_id("main") {
        let _ = tray.set_title(title);
    }
}

async fn wait_for_state_change(rx: &mut watch::Receiver<RunState>) -> bool {
    rx.changed().await.is_ok()
}

pub async fn run(
    mut rx: watch::Receiver<RunState>,
    tx: watch::Sender<RunState>,
    app: AppHandle,
) {
    loop {
        let current = *rx.borrow();

        match current {
            RunState::Stopped => {
                set_tray_title(&app, None);
                if !wait_for_state_change(&mut rx).await {
                    return;
                }
                continue;
            }
            RunState::Paused => {
                set_tray_title(&app, Some("⏸"));
                if !wait_for_state_change(&mut rx).await {
                    return;
                }
                continue;
            }
            RunState::Running => {}
        }

        match frontmost_app_name().as_deref() {
            Some(name) if name == TARGET_APP => {}
            _ => {
                let _ = tx.send(RunState::Paused);
                continue;
            }
        }

        set_tray_title(&app, Some("●"));

        let stop_signal = {
            let result = tokio::task::spawn_blocking(|| {
                let mut enigo = Enigo::new(&Settings::default()).map_err(|_| ())?;
                let (phrase, dx, dy) = {
                    let mut rng = rand::thread_rng();
                    let phrase = *crate::prompts::POOL.choose(&mut rng).unwrap_or(&"ls");
                    let dx: i32 = rng.gen_range(-30..=30);
                    let dy: i32 = rng.gen_range(-30..=30);
                    (phrase, dx, dy)
                };
                let _ = enigo.move_mouse(dx, dy, Coordinate::Rel);
                let _ = enigo.move_mouse(-dx, -dy, Coordinate::Rel);
                let _ = enigo.text(phrase);
                for _ in 0..phrase.chars().count() {
                    let _ = enigo.key(Key::Backspace, Direction::Click);
                }
                Ok::<(), ()>(())
            })
            .await;
            matches!(result, Ok(Err(_)) | Err(_))
        };

        if stop_signal {
            let _ = tx.send(RunState::Stopped);
            continue;
        }

        tokio::select! {
            _ = sleep(Duration::from_secs(TICK_SECONDS)) => {}
            res = rx.changed() => {
                if res.is_err() { return; }
            }
        }
    }
}
