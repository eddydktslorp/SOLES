//! Hub local de SOLES.
//!
//! Es un servidor HTTP pequeño que ordena operaciones y guarda el libro canónico.
//! La v0.1 usa un token compartido y HTTP: es un transporte de desarrollo/alpha
//! para la red local. TLS con huella fijada está especificado para la beta.
//!
//! Regla de conflicto: last-write-wins (LWW) determinista. El hub conserva la versión más reciente según
//! `updated_at` y desempata por `op_id` cuando dos escrituras llegan en el mismo
//! instante. Una escritura que pierde no se descarta en silencio: el hub sube
//! la versión canónica, guarda un recibo y devuelve el estado ganador para que
//! el cliente pueda converger. Los borrados viajan como tombstones
//! (`deleted: true`), de modo que un dispositivo que vuelve a conectarse no
//! resucita filas borradas.

use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use serde_json::{json, Value};
use soles_core::{SyncRequest, SolesError, Store, APP_VERSION};
use tiny_http::{Header, Method, Request, Response, Server, StatusCode};

pub const DEFAULT_PORT: u16 = 8787;

pub struct HubHandle {
    stop: Arc<AtomicBool>,
    join: Option<JoinHandle<()>>,
    pub addr: SocketAddr,
    pub token: String,
}

impl HubHandle {
    pub fn stop(mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

impl Drop for HubHandle {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

fn json_response(request: Request, status: u16, value: &Value) {
    let body = serde_json::to_vec(value).unwrap_or_else(|_| b"{\"error\":\"serializacion\"}".to_vec());
    let content_type = Header::from_bytes("Content-Type", "application/json; charset=utf-8").unwrap();
    let cache = Header::from_bytes("Cache-Control", "no-store").unwrap();
    let response = Response::from_data(body)
        .with_status_code(StatusCode(status))
        .with_header(content_type)
        .with_header(cache);
    let _ = request.respond(response);
}

fn json_response_with_etag(request: Request, status: u16, value: &Value, etag: &str) {
    let body = serde_json::to_vec(value).unwrap_or_else(|_| b"{\"error\":\"serializacion\"}".to_vec());
    let content_type = Header::from_bytes("Content-Type", "application/json; charset=utf-8").unwrap();
    let cache = Header::from_bytes("Cache-Control", "no-store").unwrap();
    let etag_header = Header::from_bytes("ETag", etag.as_bytes()).unwrap();
    let response = Response::from_data(body)
        .with_status_code(StatusCode(status))
        .with_header(content_type)
        .with_header(cache)
        .with_header(etag_header);
    let _ = request.respond(response);
}

fn query_since(raw_url: &str) -> Result<i64, ()> {
    let Some((_, query)) = raw_url.split_once('?') else {
        return Ok(0);
    };
    for pair in query.split('&') {
        if let Some(value) = pair.strip_prefix("since=") {
            return value
                .parse::<i64>()
                .map_err(|_| ())
                .and_then(|since| if since >= 0 { Ok(since) } else { Err(()) });
        }
    }
    Ok(0)
}

fn header_value<'a>(request: &'a Request, name: &'static str) -> Option<&'a str> {
    request
        .headers()
        .iter()
        .find(|h| h.field.equiv(name))
        .map(|h| h.value.as_str())
}

fn constant_time_eq(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.as_bytes().iter().zip(b.as_bytes()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn handle_request(mut request: Request, store: &mut Store, token: &str) {
    // Las apps nativas no envían Origin. Rechazar navegadores evita que una
    // página abierta en la misma máquina use el hub sin permiso del usuario.
    if header_value(&request, "Origin").is_some() {
        json_response(request, 403, &json!({"error": "origen_no_permitido"}));
        return;
    }
    let method = request.method().clone();
    let raw_url = request.url().to_string();
    let url = raw_url.split('?').next().unwrap_or("").to_string();
    match (method, url.as_str()) {
        (Method::Get, "/api/ping") => {
            json_response(request, 200, &json!({
                "app": "soles",
                "version": APP_VERSION,
                "protocol": 1,
                "auth_required": true
            }));
        }
        (Method::Get, "/api/changes") => {
            let supplied = header_value(&request, "X-Soles-Token").unwrap_or("");
            if !constant_time_eq(supplied, token) {
                json_response(request, 401, &json!({"error": "token_requerido"}));
                return;
            }
            let since = match query_since(&raw_url) {
                Ok(value) => value,
                Err(()) => {
                    json_response(request, 400, &json!({"error": "since_invalido"}));
                    return;
                }
            };
            let limit = 200usize;
            let mut changes = match store.pull_changes(since, limit + 1) {
                Ok(changes) => changes,
                Err(error) => {
                    json_response(request, 500, &json!({"error": error.to_string()}));
                    return;
                }
            };
            let has_more = changes.len() > limit;
            if has_more {
                changes.truncate(limit);
            }
            let cursor = changes.last().map(|change| change.seq).unwrap_or(since).max(since);
            let etag = format!("\"soles-{since}-{cursor}-{has_more}\"");
            if header_value(&request, "If-None-Match").map(|value| value.trim() == etag).unwrap_or(false) {
                let response = Response::empty(StatusCode(304))
                    .with_header(Header::from_bytes("ETag", etag.as_bytes()).unwrap())
                    .with_header(Header::from_bytes("Cache-Control", "no-store").unwrap());
                let _ = request.respond(response);
                return;
            }
            let body = json!({
                "cursor": cursor,
                "changes": changes,
                "has_more": has_more
            });
            json_response_with_etag(request, 200, &body, &etag);
        }
        (Method::Post, "/api/sync") => {
            let supplied = header_value(&request, "X-Soles-Token").unwrap_or("");
            if !constant_time_eq(supplied, token) {
                json_response(request, 401, &json!({"error": "token_requerido"}));
                return;
            }
            let mut body = String::new();
            if let Err(error) = request.as_reader().read_to_string(&mut body) {
                json_response(request, 400, &json!({"error": format!("cuerpo_ilegible: {error}")}));
                return;
            }
            let sync_request: SyncRequest = match serde_json::from_str(&body) {
                Ok(value) => value,
                Err(error) => {
                    json_response(request, 400, &json!({"error": format!("json_invalido: {error}")}));
                    return;
                }
            };
            if sync_request.device_id.trim().is_empty() {
                json_response(request, 400, &json!({"error": "device_id_requerido"}));
                return;
            }
            match store.hub_sync(&sync_request) {
                Ok(response) => json_response(request, 200, &serde_json::to_value(response).unwrap()),
                Err(error) => json_response(request, 422, &json!({"error": error.to_string()})),
            }
        }
        _ => json_response(request, 404, &json!({"error": "ruta_no_encontrada"})),
    }
}

/// Arranca el hub en un hilo. El puerto `0` pide uno libre al sistema y queda
/// disponible en `HubHandle::addr.port()`.
pub fn spawn(
    db_path: impl AsRef<Path>,
    host: &str,
    port: u16,
    token: &str,
) -> Result<HubHandle, SolesError> {
    if token.len() < 6 {
        return Err(SolesError::validation("El token del hub debe tener al menos 6 caracteres"));
    }
    let db_path: PathBuf = db_path.as_ref().to_path_buf();
    // Abrimos una vez en el hilo principal para validar la ruta antes de responder.
    Store::open(&db_path)?;
    let server = Server::http(format!("{host}:{port}"))
        .map_err(|error| SolesError::Io(std::io::Error::other(error.to_string())))?;
    let addr = server
        .server_addr()
        .to_ip()
        .ok_or_else(|| SolesError::Validation("El hub necesita una dirección IP".into()))?;
    let stop = Arc::new(AtomicBool::new(false));
    let thread_stop = stop.clone();
    let thread_token = token.to_string();
    let join = thread::Builder::new()
        .name("soles-hub".into())
        .spawn(move || {
            let mut store = match Store::open(&db_path) {
                Ok(store) => store,
                Err(error) => {
                    eprintln!("[SOLES hub] no se pudo abrir la base: {error}");
                    return;
                }
            };
            while !thread_stop.load(Ordering::SeqCst) {
                match server.recv_timeout(Duration::from_millis(200)) {
                    Ok(Some(request)) => handle_request(request, &mut store, &thread_token),
                    Ok(None) => {}
                    Err(error) => {
                        eprintln!("[SOLES hub] error recibiendo petición: {error}");
                        break;
                    }
                }
            }
        })
        .map_err(SolesError::Io)?;
    Ok(HubHandle {
        stop,
        join: Some(join),
        addr,
        token: token.to_string(),
    })
}

pub fn random_token() -> String {
    let simple = uuid::Uuid::new_v4().simple().to_string();
    format!("soles-{}", &simple[..12])
}

#[cfg(test)]
mod tests {
    use super::*;
    use soles_core::SyncResponse;
    use std::io::{Read, Write};
    use std::net::TcpStream;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp(name: &str) -> PathBuf {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        std::env::temp_dir().join(format!("soles-hub-{name}-{nanos}.sqlite"))
    }

    fn http(addr: SocketAddr, method: &str, path: &str, token: Option<&str>, body: &str) -> (u16, Value) {
        let mut stream = TcpStream::connect(addr).unwrap();
        let auth = token.map(|t| format!("X-Soles-Token: {t}\r\n")).unwrap_or_default();
        let request = format!(
            "{method} {path} HTTP/1.1\r\nHost: {addr}\r\n{auth}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.as_bytes().len()
        );
        stream.write_all(request.as_bytes()).unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).unwrap();
        let (head, body) = response.split_once("\r\n\r\n").unwrap();
        let status = head.split_whitespace().nth(1).unwrap().parse::<u16>().unwrap();
        let value = serde_json::from_str(body).unwrap_or(Value::Null);
        (status, value)
    }

    fn get_changes(
        addr: SocketAddr,
        path: &str,
        token: Option<&str>,
        if_none_match: Option<&str>,
    ) -> (u16, Option<String>, Value) {
        let mut stream = TcpStream::connect(addr).unwrap();
        let auth = token.map(|t| format!("X-Soles-Token: {t}\r\n")).unwrap_or_default();
        let conditional = if_none_match
            .map(|tag| format!("If-None-Match: {tag}\r\n"))
            .unwrap_or_default();
        let request = format!(
            "GET {path} HTTP/1.1\r\nHost: {addr}\r\n{auth}{conditional}Connection: close\r\n\r\n"
        );
        stream.write_all(request.as_bytes()).unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).unwrap();
        let (head, body) = response.split_once("\r\n\r\n").unwrap();
        let status = head.split_whitespace().nth(1).unwrap().parse::<u16>().unwrap();
        let etag = head
            .lines()
            .find(|line| line.to_ascii_lowercase().starts_with("etag:"))
            .map(|line| line.split_once(':').unwrap().1.trim().to_string());
        (status, etag, serde_json::from_str(body).unwrap_or(Value::Null))
    }

    #[test]
    fn browser_origin_requests_are_rejected() {
        let hub_db = temp("origin-hub");
        let token = "test-origin-123";
        let handle = spawn(&hub_db, "127.0.0.1", 0, token).unwrap();
        let addr = handle.addr;
        for (method, path, body) in [("GET", "/api/ping", ""), ("POST", "/api/sync", "{}")] {
            let mut stream = TcpStream::connect(addr).unwrap();
            let request = format!(
                "{method} {path} HTTP/1.1\r\nHost: {addr}\r\nOrigin: https://example.test\r\nX-Soles-Token: {token}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(request.as_bytes()).unwrap();
            let mut response = String::new();
            stream.read_to_string(&mut response).unwrap();
            let head = response.split_once("\r\n\r\n").unwrap().0;
            assert_eq!("403", head.split_whitespace().nth(1).unwrap());
        }
        assert_eq!(200, http(addr, "GET", "/api/ping", None, "").0);
        handle.stop();
    }

    #[test]
    fn conditional_get_returns_304_until_a_change_arrives() {
        let hub_db = temp("etag-hub");
        let phone_db = temp("etag-phone");
        let token = "test-etag-123";
        let handle = spawn(&hub_db, "127.0.0.1", 0, token).unwrap();
        let addr = handle.addr;

        let (status, _, _) = get_changes(addr, "/api/changes?since=0", None, None);
        assert_eq!(status, 401);
        let (status, first_tag, body) = get_changes(addr, "/api/changes?since=0", Some(token), None);
        assert_eq!(status, 200);
        assert_eq!(body["cursor"], 0);
        assert_eq!(body["changes"].as_array().unwrap().len(), 0);
        let first_tag = first_tag.expect("el hub debe devolver ETag");
        let (status, cached_tag, _) = get_changes(addr, "/api/changes?since=0", Some(token), Some(&first_tag));
        assert_eq!(status, 304);
        assert_eq!(cached_tag.as_deref(), Some(first_tag.as_str()));

        let mut phone = Store::open(&phone_db).unwrap();
        phone.create_account("Efectivo", "cash", "PEN", 50000).unwrap();
        let request = SyncRequest {
            device_id: phone.device_id().into(),
            since: 0,
            ops: phone.pending_ops().unwrap(),
        };
        let (status, _) = http(addr, "POST", "/api/sync", Some(token), &serde_json::to_string(&request).unwrap());
        assert_eq!(status, 200);

        let (status, next_tag, body) = get_changes(addr, "/api/changes?since=0", Some(token), Some(&first_tag));
        assert_eq!(status, 200);
        assert_eq!(body["changes"].as_array().unwrap().len(), 1);
        let next_tag = next_tag.expect("ETag tras un cambio");
        assert_ne!(next_tag, first_tag);
        let (status, _, body) = get_changes(addr, "/api/changes?since=1", Some(token), None);
        assert_eq!(status, 200);
        assert_eq!(body["changes"].as_array().unwrap().len(), 0);
        let (_, tail_tag, _) = get_changes(addr, "/api/changes?since=1", Some(token), None);
        let (status, _, _) = get_changes(addr, "/api/changes?since=1", Some(token), tail_tag.as_deref());
        assert_eq!(status, 304);
        let (status, _, _) = get_changes(addr, "/api/changes?since=malo", Some(token), None);
        assert_eq!(status, 400);
        handle.stop();
    }

    #[test]
    fn http_ping_auth_push_and_pull() {
        let hub_db = temp("hub");
        let phone_db = temp("phone");
        let tablet_db = temp("tablet");
        let token = "test-token-123";
        let handle = spawn(&hub_db, "127.0.0.1", 0, token).unwrap();
        let addr = handle.addr;

        let (status, ping) = http(addr, "GET", "/api/ping", None, "");
        assert_eq!(status, 200);
        assert_eq!(ping["app"], "soles");
        assert_eq!(ping["auth_required"], true);
        let (status, _) = http(addr, "POST", "/api/sync", None, "{}");
        assert_eq!(status, 401);

        let mut phone = Store::open(&phone_db).unwrap();
        let account = phone.create_account("Efectivo", "cash", "PEN", 50000).unwrap();
        let request = SyncRequest {
            device_id: phone.device_id().into(),
            since: 0,
            ops: phone.pending_ops().unwrap(),
        };
        let (status, response) = http(addr, "POST", "/api/sync", Some(token), &serde_json::to_string(&request).unwrap());
        assert_eq!(status, 200);
        let response: SyncResponse = serde_json::from_value(response).unwrap();
        assert_eq!(response.applied.len(), 1);
        assert_eq!(response.changes.len(), 1);
        assert_eq!(response.cursor, 1);

        let mut tablet = Store::open(&tablet_db).unwrap();
        tablet.apply_remote_changes(&response.changes).unwrap();
        assert_eq!(tablet.accounts_with_balances().unwrap()[0].account.id, account.id);
        tablet.set_last_sync_seq(response.cursor).unwrap();

        let phone_again = phone.pending_ops().unwrap();
        phone.mark_ops_synced(&phone_again.iter().map(|o| o.op_id.clone()).collect::<Vec<_>>()).unwrap();
        assert!(phone.pending_ops().unwrap().is_empty());

        tablet.create_account("Ahorros", "savings", "USD", 15000).unwrap();
        let tablet_ops = tablet.pending_ops().unwrap();
        let cursor = tablet.last_sync_seq().unwrap();
        let request = SyncRequest { device_id: tablet.device_id().into(), since: cursor, ops: tablet_ops };
        let (_, response) = http(addr, "POST", "/api/sync", Some(token), &serde_json::to_string(&request).unwrap());
        let response: SyncResponse = serde_json::from_value(response).unwrap();
        assert_eq!(response.applied.len(), 1);
        assert!(response.changes.iter().any(|c| c.entity == "account"));
        handle.stop();
    }
}
