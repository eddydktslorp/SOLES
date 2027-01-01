//! Créditos y enlaces visibles en Ajustes.

use std::path::{Path, PathBuf};

pub const AUTHOR_CREDIT: &str = "Por eddydktslorp · github.com/eddydktslorp";
pub const SUPPORT_URL: &str = "https://ko-fi.com/eddydktslorp";

#[cfg(target_os = "windows")]
const AUTOSTART_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";

/// El inicio automático es optativo y escribe la entrada HKCU\...\Run con
/// `--start-minimized`; SOLES no se abre en primer plano al encender Windows.
pub fn autostart_enabled() -> bool {
    #[cfg(target_os = "windows")]
    {
        return std::process::Command::new("reg")
            .args(["query", AUTOSTART_KEY, "/v", "SOLES"])
            .output()
            .map(|out| out.status.success() && String::from_utf8_lossy(&out.stdout).contains("--start-minimized"))
            .unwrap_or(false);
    }
    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

pub fn set_autostart(enabled: bool) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        if enabled {
            let exe = std::env::current_exe()
                .map_err(|error| format!("No se encontró el ejecutable de SOLES: {error}"))?;
            let command = format!("\"{}\" --start-minimized", exe.display());
            let out = std::process::Command::new("reg")
                .args(["add", AUTOSTART_KEY, "/v", "SOLES", "/t", "REG_SZ", "/d", &command, "/f"])
                .output()
                .map_err(|error| format!("No se pudo configurar el inicio automático: {error}"))?;
            if !out.status.success() {
                return Err(format!("No se pudo configurar el inicio automático: {}", String::from_utf8_lossy(&out.stderr).trim()));
            }
        } else {
            let _ = std::process::Command::new("reg")
                .args(["delete", AUTOSTART_KEY, "/v", "SOLES", "/f"])
                .output();
        }
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = enabled;
        Err("El inicio automático solo está disponible en Windows".to_string())
    }
}

/// Guarda el QR embebido en `Pictures/SOLES` para que quede fuera de la app.
pub fn download_support_qr() -> Result<PathBuf, String> {
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .ok_or_else(|| "No se encontró la carpeta personal del usuario".to_string())?;
    save_support_qr_in(&home)
}

fn save_support_qr_in(home: &Path) -> Result<PathBuf, String> {
    let directory = home.join("Pictures").join("SOLES");
    std::fs::create_dir_all(&directory)
        .map_err(|error| format!("No se pudo preparar la carpeta del QR: {error}"))?;
    let path = directory.join("soles-apoyo-qr.png");
    std::fs::write(&path, include_bytes!("../assets/apoyo_qr.png"))
        .map_err(|error| format!("No se pudo guardar el QR: {error}"))?;
    Ok(path)
}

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn download_writes_a_png_inside_pictures() {
        let home = std::env::temp_dir().join(format!("soles-qr-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        let path = save_support_qr_in(&home).unwrap();
        assert_eq!(path, home.join("Pictures").join("SOLES").join("soles-apoyo-qr.png"));
        let bytes = std::fs::read(&path).unwrap();
        assert!(bytes.starts_with(&[0x89, b'P', b'N', b'G']));
        assert!(bytes.len() > 100_000);
        std::fs::remove_dir_all(&home).unwrap();
    }
}
