//! Hub local de SOLES.
//!
//! Es un servidor HTTP pequeño que ordena operaciones y guarda el libro canónico.
//! La v0.1 usa un token compartido y HTTP: es un transporte de desarrollo/alpha
//! para la red local. TLS con huella fijada está especificado para la beta.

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
    let method = request.method().clone();
    let url = request.url().split('?').next().unwrap_or("").to_string();
    match (method, url.as_str()) {
        (Method::Get, "/api/ping") => {
            json_response(request, 200, &json!({
                "app": "soles",
                "version": APP_VERSION,
                "protocol": 1,
                "auth_required": true
            }));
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
