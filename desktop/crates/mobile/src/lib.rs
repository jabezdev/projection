mod address;
mod discover;

#[tauri::command]
async fn find_palto() -> Vec<discover::Found> {
    discover::scan().await
}

#[tauri::command]
async fn check_palto(text: String) -> Result<discover::Found, String> {
    let address = address::parse(&text).ok_or("That is not an address. Use the numbers shown in PALTO under Settings, Remote, like 192.168.1.20:8080.")?;
    discover::check(&address).await.ok_or_else(|| format!("PALTO did not answer at {address}. Check that it is running and that Allow phones and other computers on this network is on."))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![find_palto, check_palto])
        .run(tauri::generate_context!())
        .expect("error while running PALTO Remote");
}
