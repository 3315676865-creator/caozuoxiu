use rdev::{listen, Event, EventType};
use std::{thread, time::Duration};
use tauri::{Emitter, Manager};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let window = app.get_webview_window("overlay").expect("overlay window missing");
            #[cfg(target_os = "windows")]
            window.set_ignore_cursor_events(true)?;

            let handle = app.handle().clone();
            thread::spawn(move || {
                let callback = move |event: Event| {
                    let label = match event.event_type {
                        EventType::KeyPress(key) => format!("{:?}", key),
                        EventType::ButtonPress(button) => format!("{:?}", button),
                        EventType::Wheel { delta_x, delta_y } => format!("滚轮 {}", if delta_y < 0 { "向下" } else if delta_y > 0 { "向上" } else if delta_x < 0 { "向左" } else { "向右" }),
                        _ => return,
                    };
                    let _ = handle.emit("input-event", label);
                };
                if let Err(error) = listen(callback) {
                    eprintln!("global input listener stopped: {error:?}");
                }
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running 操作秀");
}
