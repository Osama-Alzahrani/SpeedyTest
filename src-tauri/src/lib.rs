use tauri::command;
use std::net::TcpStream;
use std::time::{Duration, Instant};
use std::thread;

#[command]
async fn multi_ping(ip: String, port: u16) -> Vec<i32> {
    let target = format!("{}:{}", ip, port);

    let result = tauri::async_runtime::spawn_blocking(move || {
        const TOTAL_PINGS: u64 = 20;
        const TOTAL_DURATION_MS: u64 = 5000;
        const INTERVAL_MS: u64 = TOTAL_DURATION_MS / TOTAL_PINGS; // 250ms

        let mut results: Vec<i32> = Vec::with_capacity(TOTAL_PINGS as usize);
        let base_time = Instant::now();

        for i in 0..TOTAL_PINGS {
            // 🎯 Scheduled time for this ping
            let scheduled_time =
                base_time + Duration::from_millis(i * INTERVAL_MS);

            // ⏳ Wait until scheduled time (drift-free)
            let now = Instant::now();
            if scheduled_time > now {
                thread::sleep(scheduled_time - now);
            }

            // 🔌 Ping
            let ping_start = Instant::now();
            let outcome = TcpStream::connect_timeout(
                &target
                    .parse()
                    .unwrap_or_else(|_| "8.8.8.8:53".parse().unwrap()),
                Duration::from_millis(400),
            );

            let latency = match outcome {
                Ok(_) => ping_start.elapsed().as_millis() as i32,
                Err(_) => -1,
            };

            results.push(latency);
        }

        results
    })
    .await;

    result.unwrap_or_else(|_| vec![-1])
}



#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![ multi_ping])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}