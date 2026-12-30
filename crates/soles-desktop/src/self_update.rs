//! Actualizador de SOLES para el ejecutable de Windows.
//!
//! Consulta el último release público de GitHub, descarga el `.exe` y sustituye
//! el binario en marcha. No se instala nada sin que la persona lo confirme.

use std::fs::File;
use std::io;
use std::path::PathBuf;

const LATEST_RELEASE: &str = "https://api.github.com/repos/eddydktslorp/SOLES/releases/latest";
const RELEASE_PREFIX: &str = "https://github.com/eddydktslorp/SOLES/releases/download/";

#[derive(Clone, Debug)]
pub struct UpdateInfo {
    pub version: String,
    pub url: String,
}

fn numeric_version(value: &str) -> Vec<u64> {
    value
        .trim()
        .trim_start_matches('v')
        .split('.')
        .take(3)
        .map(|part| part.parse::<u64>().unwrap_or(0))
        .collect()
}

/// Devuelve `Some` solo si el último release estable es más reciente.
pub fn check_for_updates(current: &str) -> Result<Option<UpdateInfo>, String> {
    let response = ureq::get(LATEST_RELEASE)
        .set("User-Agent", concat!("SOLES/", env!("CARGO_PKG_VERSION")))
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|error| format!("No se pudo consultar GitHub: {error}"))?;
    let body = response
        .into_string()
        .map_err(|error| format!("GitHub devolvió una respuesta ilegible: {error}"))?;
    let release: serde_json::Value =
        serde_json::from_str(&body).map_err(|error| format!("Respuesta inesperada de GitHub: {error}"))?;
    let tag = release
        .get("tag_name")
        .and_then(|value| value.as_str())
        .ok_or("El release no tiene versión")?;
    if numeric_version(tag) <= numeric_version(current) {
        return Ok(None);
    }
    let url = release
        .get("assets")
        .and_then(|value| value.as_array())
        .into_iter()
        .flatten()
        .find(|asset| {
            let name = asset.get("name").and_then(|v| v.as_str()).unwrap_or("");
            name.to_ascii_lowercase().ends_with(".exe") && name.to_ascii_lowercase().contains("windows")
        })
        .and_then(|asset| asset.get("browser_download_url"))
        .and_then(|value| value.as_str())
        .ok_or("El release no incluye el ejecutable de Windows")?;
    if !url.starts_with(RELEASE_PREFIX) {
        return Err("El enlace de descarga no pertenece a los releases oficiales de SOLES".into());
    }
    Ok(Some(UpdateInfo {
        version: tag.trim_start_matches('v').to_string(),
        url: url.to_string(),
    }))
}

fn download_file(url: &str) -> Result<PathBuf, String> {
    if !url.starts_with(RELEASE_PREFIX) {
        return Err("El enlace de descarga no pertenece a los releases oficiales de SOLES".into());
    }
    let response = ureq::get(url)
        .set("User-Agent", concat!("SOLES/", env!("CARGO_PKG_VERSION")))
        .call()
        .map_err(|error| format!("No se pudo descargar la actualización: {error}"))?;
    let path = std::env::temp_dir().join("SOLES-actualizacion.exe");
    let mut file = File::create(&path).map_err(|error| format!("No se pudo crear el archivo temporal: {error}"))?;
    let copied = io::copy(&mut response.into_reader(), &mut file)
        .map_err(|error| format!("La descarga se interrumpió: {error}"))?;
    if copied < 1_000_000 {
        let _ = std::fs::remove_file(&path);
        return Err("La descarga está incompleta o no es un ejecutable válido".into());
    }
    Ok(path)
}

/// Descarga, sustituye el ejecutable actual y arranca la versión nueva.
pub fn install_update(url: &str) -> Result<(), String> {
    let path = download_file(url)?;
    self_replace::self_replace(&path).map_err(|error| format!("No se pudo instalar la actualización: {error}"))?;
    if let Ok(executable) = std::env::current_exe() {
        let _ = std::process::Command::new(executable).spawn();
    }
    std::process::exit(0);
}
