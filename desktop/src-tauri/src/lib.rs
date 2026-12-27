use rdev::{listen, Event, EventType};
use std::thread;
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
                    let update = match event.event_type {
                        EventType::KeyPress(key) => Some((format!("{:?}", key), true, false)),
                        EventType::KeyRelease(key) => Some((format!("{:?}", key), false, false)),
                        EventType::ButtonPress(button) => Some((format!("{:?}", button), true, false)),
                        EventType::ButtonRelease(button) => Some((format!("{:?}", button), false, false)),
                        EventType::Wheel { delta_x, delta_y } => {
                            let direction = if delta_y < 0 { "滚轮向下" }
                                else if delta_y > 0 { "滚轮向上" }
                                else if delta_x < 0 { "滚轮向左" }
                                else { "滚轮向右" };
                            Some((direction.to_string(), true, true))
                        }
                        _ => None,
                    };
                    if let Some((label, pressed, transient)) = update {
                        let _ = handle.emit("input-event", serde_json::json!({
                            "label": label,
                            "pressed": pressed,
                            "transient": transient
                        }));
                    }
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
