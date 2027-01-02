//! Actualizador de SOLES para el ejecutable de Windows.
//!
//! Consulta `updates.json`, que se genera al empaquetar y se publica en el
//! mismo release. Descarga el `.exe` y comprueba su SHA-256 antes de sustituir
//! el binario en marcha. No se instala nada sin que la persona lo confirme.

use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

const UPDATES_URL: &str =
    "https://github.com/eddydktslorp/SOLES/releases/latest/download/updates.json";
const LATEST_RELEASE: &str = "https://api.github.com/repos/eddydktslorp/SOLES/releases/latest";
const RELEASE_PREFIX: &str = "https://github.com/eddydktslorp/SOLES/releases/download/";

#[derive(Clone, Debug)]
pub struct UpdateInfo {
    pub version: String,
    pub url: String,
    pub sha256: Option<String>,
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

fn fetch_json(url: &str) -> Result<serde_json::Value, String> {
    let response = ureq::get(url)
        .set("User-Agent", concat!("SOLES/", env!("CARGO_PKG_VERSION")))
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|error| format!("No se pudo consultar la actualización: {error}"))?;
    let body = response
        .into_string()
        .map_err(|error| format!("La actualización devolvió una respuesta ilegible: {error}"))?;
    serde_json::from_str(&body).map_err(|error| format!("Respuesta inesperada al buscar actualización: {error}"))
}

fn release_asset_url(asset: &serde_json::Value) -> Result<(String, Option<String>), String> {
    let url = asset
        .get("url")
        .or_else(|| asset.get("browser_download_url"))
        .and_then(|value| value.as_str())
        .ok_or("El release no incluye el ejecutable de Windows")?;
    if !url.starts_with(RELEASE_PREFIX) {
        return Err("El enlace de descarga no pertenece a los releases oficiales de SOLES".into());
    }
    let sha256 = asset
        .get("sha256")
        .and_then(|value| value.as_str())
        .or_else(|| {
            asset
                .get("digest")
                .and_then(|value| value.as_str())
                .and_then(|value| value.strip_prefix("sha256:"))
        })
        .map(str::to_ascii_lowercase)
        .filter(|value| value.len() == 64 && value.chars().all(|c| c.is_ascii_hexdigit()));
    Ok((url.to_string(), sha256))
}

fn update_from_metadata(metadata: &serde_json::Value, current: &str) -> Result<Option<UpdateInfo>, String> {
    let version = metadata
        .get("version")
        .and_then(|value| value.as_str())
        .ok_or("Los metadatos de actualización no tienen versión")?;
    if numeric_version(version) <= numeric_version(current) {
        return Ok(None);
    }
    let asset = metadata
        .get("assets")
        .and_then(|value| value.as_array())
        .into_iter()
        .flatten()
        .find(|asset| {
            asset.get("platform").and_then(|value| value.as_str()) == Some("windows-x64")
                && asset
                    .get("name")
                    .and_then(|value| value.as_str())
                    .map(|name| name.to_ascii_lowercase().ends_with(".exe"))
                    .unwrap_or(false)
        })
        .ok_or("updates.json no incluye el ejecutable de Windows")?;
    let (url, sha256) = release_asset_url(asset)?;
    if sha256.is_none() {
        return Err("updates.json no incluye la suma SHA-256 del ejecutable".into());
    }
    Ok(Some(UpdateInfo {
        version: version.trim_start_matches('v').to_string(),
        url,
        sha256,
    }))
}

fn update_from_release_api(release: &serde_json::Value, current: &str) -> Result<Option<UpdateInfo>, String> {
    let tag = release
        .get("tag_name")
        .and_then(|value| value.as_str())
        .ok_or("El release no tiene versión")?;
    if numeric_version(tag) <= numeric_version(current) {
        return Ok(None);
    }
    let asset = release
        .get("assets")
        .and_then(|value| value.as_array())
        .into_iter()
        .flatten()
        .find(|asset| {
            let name = asset.get("name").and_then(|value| value.as_str()).unwrap_or("").to_ascii_lowercase();
            name.ends_with(".exe") && name.contains("windows")
        })
        .ok_or("El release no incluye el ejecutable de Windows")?;
    let (url, sha256) = release_asset_url(asset)?;
    Ok(Some(UpdateInfo {
        version: tag.trim_start_matches('v').to_string(),
        url,
        sha256,
    }))
}

/// Devuelve `Some` solo si la versión publicada es más reciente.
///
/// Primero usa `updates.json` (el mismo archivo que produce el empaquetado).
/// Si aún no está disponible, cae al API de GitHub Releases para no romper
/// instalaciones anteriores durante la transición.
pub fn check_for_updates(current: &str) -> Result<Option<UpdateInfo>, String> {
    match fetch_json(UPDATES_URL).and_then(|value| update_from_metadata(&value, current)) {
        Ok(update) => Ok(update),
        Err(metadata_error) => {
            let release = fetch_json(LATEST_RELEASE)
                .map_err(|api_error| format!("{metadata_error}; además, {api_error}"))?;
            update_from_release_api(&release, current).map_err(|api_error| format!("{metadata_error}; {api_error}"))
        }
    }
}

fn sha256_file(path: &Path) -> Result<String, String> {
    let mut file = File::open(path).map_err(|error| format!("No se pudo leer la actualización: {error}"))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = file
            .read(&mut buffer)
            .map_err(|error| format!("No se pudo verificar la actualización: {error}"))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

fn verify_file_hash(path: &Path, expected: &str) -> Result<(), String> {
    let actual = sha256_file(path)?;
    if actual.eq_ignore_ascii_case(expected) {
        Ok(())
    } else {
        Err("La actualización descargada no coincide con la suma SHA-256 publicada".into())
    }
}

fn download_file(url: &str, expected_sha256: Option<&str>) -> Result<PathBuf, String> {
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
    drop(file);
    if copied < 1_000_000 {
        let _ = std::fs::remove_file(&path);
        return Err("La descarga está incompleta o no es un ejecutable válido".into());
    }
    if let Some(expected) = expected_sha256 {
        if let Err(error) = verify_file_hash(&path, expected) {
            let _ = std::fs::remove_file(&path);
            return Err(error);
        }
    }
    Ok(path)
}

/// Descarga, comprueba la suma, sustituye el ejecutable actual y arranca la versión nueva.
pub fn install_update(update: &UpdateInfo) -> Result<(), String> {
    let path = download_file(&update.url, update.sha256.as_deref())?;
    self_replace::self_replace(&path).map_err(|error| format!("No se pudo instalar la actualización: {error}"))?;
    if let Ok(executable) = std::env::current_exe() {
        let _ = std::process::Command::new(executable).spawn();
    }
    std::process::exit(0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::io::Write;

    fn sample_metadata(version: &str, platform: &str) -> serde_json::Value {
        let hash = "a".repeat(64);
        json!({
            "schema": 1,
            "version": version,
            "assets": [{
                "platform": platform,
                "name": "SOLES-1.2.0-windows-x64.exe",
                "url": format!("{RELEASE_PREFIX}v1.2.0/SOLES-1.2.0-windows-x64.exe"),
                "size": 12345,
                "sha256": hash
            }]
        })
    }

    #[test]
    fn metadata_update_requires_windows_asset_and_newer_version() {
        let metadata = sample_metadata("1.2.0", "windows-x64");
        let found = update_from_metadata(&metadata, "1.0.0").unwrap().unwrap();
        assert_eq!("1.2.0", found.version);
        assert_eq!("a".repeat(64), found.sha256.unwrap());
        assert!(update_from_metadata(&metadata, "1.2.0").unwrap().is_none());
        assert!(update_from_metadata(&sample_metadata("1.2.0", "android"), "1.0.0").is_err());
        let mut insecure = metadata.clone();
        insecure["assets"][0]["url"] = json!("https://example.invalid/SOLES.exe");
        assert!(update_from_metadata(&insecure, "1.0.0").is_err());
        let mut no_hash = metadata;
        no_hash["assets"][0].as_object_mut().unwrap().remove("sha256");
        assert!(update_from_metadata(&no_hash, "1.0.0").is_err());
    }

    #[test]
    fn release_api_fallback_also_selects_windows_exe() {
        let release = json!({
            "tag_name": "v1.2.0",
            "assets": [
                {"name": "SOLES-1.2.0-android-debug.apk", "browser_download_url": "https://github.com/eddydktslorp/SOLES/releases/download/v1.2.0/SOLES.apk"},
                {"name": "SOLES-1.2.0-windows-x64.exe", "browser_download_url": format!("{RELEASE_PREFIX}v1.2.0/SOLES-1.2.0-windows-x64.exe")}
            ]
        });
        let found = update_from_release_api(&release, "1.0.0").unwrap().unwrap();
        assert_eq!("1.2.0", found.version);
        assert!(found.sha256.is_none());
    }

    #[test]
    fn sha256_detects_a_changed_download() {
        let path = std::env::temp_dir().join(format!("soles-self-update-{}.bin", std::process::id()));
        let mut file = File::create(&path).unwrap();
        file.write_all(b"abc").unwrap();
        drop(file);
        assert_eq!(
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
            sha256_file(&path).unwrap()
        );
        assert!(verify_file_hash(&path, &"a".repeat(64)).is_err());
        let _ = std::fs::remove_file(path);
    }
}
