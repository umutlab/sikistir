mod commands;
mod events;

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use events::{EVENT, JobMessage};
use sikistir_core::probe::Tools;
use sikistir_core::queue::Queue;
use tauri::{AppHandle, Emitter, Manager, RunEvent};

/// Set on exit so worker threads stop talking to a window that is going away.
#[derive(Clone, Default)]
struct Closing(Arc<AtomicBool>);

/// The bundled binaries sit next to the application executable.
fn bundled_tools() -> std::io::Result<Tools> {
    let exe = std::env::current_exe()?;
    let dir = exe.parent().map(PathBuf::from).unwrap_or_default();
    Ok(Tools {
        ffmpeg: dir.join("ffmpeg.exe"),
        ffprobe: dir.join("ffprobe.exe"),
    })
}

fn queue(app: AppHandle, closing: Closing, tools: Tools) -> Queue {
    Queue::new(
        tools,
        Arc::new(move |id, event| {
            if !closing.0.load(Ordering::SeqCst) {
                // Fails only when there is no window left to tell.
                let _ = app.emit(EVENT, JobMessage::new(id, event));
            }
        }),
    )
}

pub fn run() {
    let closing = Closing::default();
    let at_exit = closing.clone();
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(move |app| {
            let tools = bundled_tools()?;
            app.manage(queue(app.handle().clone(), closing, tools.clone()));
            app.manage(tools);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::inspect,
            commands::start,
            commands::cancel,
            commands::hardware_encoder
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(move |app, event| {
            if let RunEvent::Exit = event {
                at_exit.0.store(true, Ordering::SeqCst);
                app.state::<Queue>().shutdown();
            }
        });
}
