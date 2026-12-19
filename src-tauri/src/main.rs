use tauri::{WebviewUrl, WebviewWindowBuilder};

const APP_URL: &str = "https://unlim-cloud.web.app/login";

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            WebviewWindowBuilder::new(app, "main", WebviewUrl::External(APP_URL.parse()?))
                .title("UnlimDesk")
                .inner_size(1270.0, 890.0)
                .min_inner_size(900.0, 650.0)
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running UnlimDesk");
}
