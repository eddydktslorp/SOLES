//! Créditos y enlaces visibles en Ajustes.

pub const AUTHOR_CREDIT: &str = "Por eddydktslorp · github.com/eddydktslorp";
pub const SUPPORT_URL: &str = "https://ko-fi.com/eddydktslorp";

/// Escribe el QR embebido en la carpeta temporal y lo abre con el visor del
/// sistema. Windows no tiene una app de Yape; allí el botón muestra la imagen.
pub fn open_support_qr() -> Result<(), String> {
    let directory = std::env::temp_dir().join("SOLES");
    std::fs::create_dir_all(&directory)
        .map_err(|error| format!("No se pudo preparar la carpeta del QR: {error}"))?;
    let path = directory.join("soles-apoyo-qr.png");
    std::fs::write(&path, include_bytes!("../assets/apoyo_qr.png"))
        .map_err(|error| format!("No se pudo escribir el QR: {error}"))?;

    #[cfg(target_os = "windows")]
    let mut command = {
        let mut command = std::process::Command::new("cmd");
        command.args(["/C", "start", ""]).arg(&path);
        command
    };
    #[cfg(target_os = "macos")]
    let mut command = {
        let mut command = std::process::Command::new("open");
        command.arg(&path);
        command
    };
    #[cfg(all(unix, not(target_os = "macos")))]
    let mut command = {
        let mut command = std::process::Command::new("xdg-open");
        command.arg(&path);
        command
    };

    command
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("No se pudo abrir el visor de imágenes: {error}"))
}
