use std::net::TcpStream;
use std::{thread, time::Duration};
use tauri::{Manager, AppHandle};

#[tauri::command]
fn wait_for_drizzle_gateway(_app: AppHandle) -> Result<(), String> {
    println!("⏳ Waiting for Drizzle Studio at http://localhost:4983 ...");

    // Check port 4983 repeatedly for up to 20 seconds
    for i in 0..20 {
        if TcpStream::connect("127.0.0.1:4983").is_ok() {
            println!("✅ Drizzle Studio is ready on port 4983!");
            return Ok(());
        }
        println!("Attempt {}... not ready yet", i + 1);
        thread::sleep(Duration::from_secs(1));
    }

    Err("Drizzle Studio did not start within 20 seconds".into())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![wait_for_drizzle_gateway])

.setup(|app| {
    let handle = app.handle().clone();

    std::thread::spawn(move || {
        if wait_for_drizzle_gateway(handle.clone()).is_ok() {
            if let Some(window) = handle.get_webview_window("main") {
                let _ = window.eval("window.location.replace('http://localhost:4983')").map_err(|e| {
                    eprintln!("Failed to redirect: {}", e);
                });
            }
        } else {
            eprintln!("❌ Timeout waiting for Drizzle Studio.");
        }
    });

    Ok(())
})
        .run(tauri::generate_context!())
        .expect("error while running tauri app");
}
