#[tauri::command]
fn message(text: String) -> String {
    println!("{text}");
    format!("Rust received: {text}")
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![message])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn message_echoes_text() {
        assert_eq!(message("hello".into()), "Rust received: hello");
    }
}
