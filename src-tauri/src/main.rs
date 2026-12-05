// Prevents an additional console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    tauri::Builder::default()
        // Guardian voice calls use the microphone (getUserMedia) on the dial
        // and guardian-portal pages. WebView2 asks the host for permission;
        // allow the microphone, leave everything else at the default.
        .on_permission_request(|_, kind| match kind {
            tauri::webview::PermissionKind::Microphone => {
                tauri::webview::PermissionResponse::Allow
            }
            _ => tauri::webview::PermissionResponse::Default,
        })
        .run(tauri::generate_context!())
        .expect("error while running Alif Edu Manager");
}
