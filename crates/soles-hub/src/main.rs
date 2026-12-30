use std::path::PathBuf;
use soles_hub::{random_token, spawn, DEFAULT_PORT};

fn main() {
    let mut db = PathBuf::from("soles.sqlite");
    let mut host = "127.0.0.1".to_string();
    let mut port = DEFAULT_PORT;
    let mut token: Option<String> = std::env::var("SOLES_HUB_TOKEN").ok();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut index = 0;
    while index < args.len() {
        let value = args.get(index + 1).cloned();
        match args[index].as_str() {
            "--db" => {
                if let Some(value) = value { db = PathBuf::from(value); index += 2; } else { eprintln!("Falta valor para --db"); std::process::exit(2); }
            }
            "--host" => {
                if let Some(value) = value { host = value; index += 2; } else { eprintln!("Falta valor para --host"); std::process::exit(2); }
            }
            "--port" => {
                if let Some(value) = value { port = value.parse().unwrap_or(DEFAULT_PORT); index += 2; } else { eprintln!("Falta valor para --port"); std::process::exit(2); }
            }
            "--token" => {
                if let Some(value) = value { token = Some(value); index += 2; } else { eprintln!("Falta valor para --token"); std::process::exit(2); }
            }
            "--help" | "-h" => {
                println!("SOLES hub v{} — uso:\n  soles-hub --db <archivo.sqlite> --host 127.0.0.1 --port 8787 --token <token>", soles_core::APP_VERSION);
                return;
            }
            other => { eprintln!("Argumento no reconocido: {other}"); std::process::exit(2); }
        }
    }
    let token = token.unwrap_or_else(random_token);
    match spawn(&db, &host, port, &token) {
        Ok(handle) => {
            println!("SOLES hub v{} escuchando en http://{}", soles_core::APP_VERSION, handle.addr);
            println!("Base de datos: {}", db.display());
            println!("Token de emparejamiento: {token}");
            println!("Android Emulator usa http://10.0.2.2:{} con ese token.", handle.addr.port());
            println!("Pulsa Ctrl+C para detenerlo.");
            loop { std::thread::park(); }
        }
        Err(error) => {
            eprintln!("No se pudo iniciar el hub: {error}");
            std::process::exit(1);
        }
    }
}
