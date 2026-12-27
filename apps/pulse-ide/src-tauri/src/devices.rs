#[tauri::command]
pub(crate) async fn list_serial_ports() -> Result<Vec<pulse_platformio::SerialPortInfo>, String> {
    tauri::async_runtime::spawn_blocking(pulse_platformio::serial_ports)
        .await
        .map_err(|error| error.to_string())?
}
