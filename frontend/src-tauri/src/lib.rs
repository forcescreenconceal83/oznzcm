// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .run(tauri::generate_context!())
        .expect("erro ao iniciar XAU AI PRO mobile");
}
