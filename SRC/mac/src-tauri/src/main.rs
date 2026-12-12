mod quota;

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![quota::snapshot])
        .run(tauri::generate_context!())
        .expect("额度猫启动失败");
}
