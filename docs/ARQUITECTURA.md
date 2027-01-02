# Arquitectura de SOLES

## 1. Objetivos y restricciones

| Objetivo | Consecuencia de diseño |
|---|---|
| Funcionar completo sin internet | La UI lee y escribe primero SQLite local; la red es opcional |
| Ser multidispositivo sin nube obligatoria | Hub local en la laptop; clientes Android con réplica local y outbox |
| No perder dinero por redondeos | Importes en enteros de la unidad mínima; nunca `float`/`double` |
| Poder auditar y continuar el proyecto | Código disponible bajo PolyForm Noncommercial 1.0.0, formatos abiertos, documentación de protocolo |
| Ser rápido en hardware modesto | Rust nativo + eframe; Kotlin + Compose; SQLite con índices y consultas agregadas |
| No depender de un proveedor | Sin SDK de anuncios, analítica, login, banca ni IA en 1.0.0 |
| Poder evolucionar el esquema | Migraciones versionadas en Rust y `SQLiteOpenHelper` en Android |

**No objetivos de 1.0.0:** banca conectada, app iOS, web multiinquilino, sincronización en tiempo real con varios escritores simultáneos, hogar compartido, IA, contabilidad de doble entrada, cumplimiento fiscal.

## 2. Por qué Rust y Kotlin

La dupla no es un capricho de lenguaje: cada lado usa la herramienta más directa para su plataforma y ambos comparten un contrato de datos pequeño y explícito.

| Plataforma | Tecnología | Por qué |
|---|---|---|
| Escritorio Windows/macOS/Linux | **Rust + eframe/egui + SQLite** | Un binario nativo, arranque rápido, sin runtime web; UI suficiente para finanzas personales; el mismo crate de dominio que usa el hub |
| Hub local | **Rust + tiny_http + SQLite** | Proceso pequeño, sin framework pesado, bloqueante y fácil de razonar; puede correr embebido o como CLI |
| Android | **Kotlin + Jetpack Compose + SQLiteOpenHelper** | Acceso nativo a Android, UI declarativa, dependencias pequeñas, sin WebView ni puente JNI |

**¿Por qué no Rust también en Android?** Sería posible con NDK/UniFFI, pero añade tamaño, compilación cruzada, empaquetado y un puente FFI para un MVP que solo necesita operaciones CRUD y un protocolo JSON muy pequeño. Android usa Kotlin nativo; Rust sigue siendo la fuente de verdad del hub. Si en el futuro crece la lógica compartida, se puede extraer un núcleo Rust con UniFFI sin cambiar el contrato de datos.

**¿Por qué no Tauri?** Habría requerido integrar Node, una app web y distintos WebViews por sistema. `eframe` ofrece una app Rust autocontenida y suficientemente capaz para las pantallas de SOLES. Tauri puede reevaluarse si la UI crece mucho.

## 3. Vista de componentes

```text
┌──────────────────────────────┐         LAN / HTTP alpha       ┌─────────────────────────────┐
│  Android · Kotlin/Compose    │  outbox + cursor, JSON versionado│  Laptop · SOLES escritorio  │
│  UI (Inicio/Movimientos/Plan)│◄───────────────────────────────►│  Rust + eframe + egui       │
│  LedgerDatabase (SQLite)     │                                 │  ┌───────────────────────┐  │
│  SyncClient (HttpURLConnection)│                               │  │ soles-core            │  │
│  - cuentas/movimientos/presup.│                                 │  │  libro + SQLite + CSV │  │
│  - outbox / cursor            │                                 │  └──────────┬────────────┘  │
└──────────────────────────────┘                                 │             │ mismo archivo  │
                                                                   │  ┌──────────▼────────────┐  │
                                                                   │  │ soles-hub (embebido)  │  │
                                                                   │  │  HTTP + token         │  │
                                                                   │  └───────────────────────┘  │
                                                                   └─────────────────────────────┘
```

El hub embebido comparte el archivo `soles.sqlite` con la app de escritorio. SQLite en modo WAL permite que ambos procesos mantengan conexiones simultáneas; el hub escribe las operaciones que llegan de Android y el escritorio las ve en su siguiente consulta. El hub también puede correr como proceso separado contra la misma base.

## 4. Organización del repositorio

```text
SOLES/
├── Cargo.toml                 workspace (resolver 2)
├── Cargo.lock
├── .cargo/config.toml         TMP/TEMP/TMPDIR dentro de target/
├── crates/
│   ├── soles-core/
│   │   ├── Cargo.toml
│   │   └── src/{lib,error,model,store}.rs
│   ├── soles-hub/
│   │   ├── Cargo.toml
│   │   ├── src/{lib,main}.rs
│   │   └── tests embebidos en lib.rs
│   └── soles-desktop/
│       ├── Cargo.toml
│       └── src/main.rs
├── android/
│   ├── settings.gradle.kts, build.gradle.kts, gradle.properties
│   ├── gradlew, gradlew.bat, gradle/wrapper/
│   └── app/src/
│       ├── main/java/app/soles/mobile/
│       │   ├── MainActivity.kt
│       │   ├── core/LedgerModels.kt
│       │   ├── data/{LedgerDatabase,SyncClient,UpdateManager}.kt
│       │   └── ui/{Theme,SolesApp,SettingsLinks,SupportQr}.kt
│       └── test/java/app/soles/mobile/
│           ├── core/LedgerModelsTest.kt
│           ├── data/{LedgerDatabaseTest,UpdateManagerTest,SyncClientE2ETest}.kt
│           └── ui/ScreenshotSmokeTest.kt
├── docs/                      este documento y los demás
├── scripts/                   utilidades de ejecución y prueba
├── brand/                     iconos, wordmark e identidad
└── research/                  estudio inicial y datos de reseñas
```

## 5. Núcleo contable (`soles-core`)

### 5.1 Entidades

| Entidad | Campos principales | Notas |
|---|---|---|
| `Account` | `id`, `name`, `kind`, `currency`, `opening_balance_minor`, `archived`, `deleted`, `version`, `updated_at` | `kind`: cash, bank, card, savings. `currency` ISO 4217. `deleted=true` es una lápida |
| `Category` | `id`, `name`, `kind`, `color`, `version`, `updated_at` | 9 IDs base + categorías propias; `kind`: expense/income |
| `Transaction` | `id`, `kind`, `amount_minor`, `currency`, `account_id`, `to_account_id`, `category_id`, `note`, `occurred_on`, `created_at`, `updated_at`, `version`, `deleted` | `kind`: expense, income, transfer. Importe siempre positivo; el tipo da el signo |
| `Budget` | `id`, `month`, `category_id`, `limit_minor`, `currency`, `version`, `updated_at` | Único por `(month, category_id, currency)`; solo categorías de gasto |
| `outbox` | `seq`, `op_id`, `device_id`, `entity`, `entity_id`, `base_version`, `new_version`, `payload`, `created_at`, `synced` | Log de cambios y cola de envío local |
| `sync_receipts` (hub) | `op_id`, `resolved_version` | Recibo de cada operación ya procesada, incluida la versión canónica que resolvió un conflicto |
| `incoming` (Android) | `seq`, `op_id`, `entity`, `label`, `payload` | Cola local de cambios recibidos cuando la política es «Preguntar». No se aplica nada hasta pulsar Guardar |
| `meta` | `key`, `value` | `device_id`, `last_sync_seq`, `schema_version`; Android guarda también `changes_etag`. La política de cambios entrantes (`incoming_policy`) y el permiso de notificaciones viven en `SharedPreferences` (`soles_prefs`); el autoarranque de escritorio vive en el registro de Windows |

Las 9 categorías base se insertan con los mismos IDs en ambos lados. Las categorías propias creadas desde la UI se sincronizan como operaciones `category` con `base_version=0`; su ID determinista es `cat-custom-{exp|inc}-{hash:016x}` (FNV-1a de 64 bits del nombre normalizado a minúsculas). Crear dos veces la misma categoría, o crearla en dos dispositivos, converge en el mismo ID sin duplicados. Las claves de cuentas, movimientos y presupuestos se generan con UUIDv4; el presupuesto usa además un ID determinista por mes/categoría/moneda.

### 5.2 Invariantes

1. `amount_minor > 0` y los importes se almacenan en la unidad menor de la moneda.
2. `gasto` e `ingreso` exigen categoría cuyo `kind` coincida; `transferencia` exige cuenta destino distinta y sin categoría.
3. Una transferencia solo es válida si origen y destino comparten `currency`.
4. El saldo de una cuenta es **derivado**: `opening_balance_minor + Σ(ingresos) − Σ(gastos) − Σ(transferencias salientes) + Σ(transferencias entrantes)`, sobre movimientos con `deleted = 0`.
5. El flujo del mes ignora transferencias y movimientos borrados. Suma ingresos y gastos por moneda.
6. Un presupuesto solo cuenta gastos de su categoría, mes y moneda; nunca mezcla monedas ni meses.
7. Borrar un movimiento es lógico: se conserva, se incrementa la versión y se añade una operación al outbox. Las sumas lo excluyen.
8. Una operación local, el cambio de la entidad y su entrada en outbox se confirman en la **misma transacción SQLite**.
9. Eliminar una cuenta es lógico y versionado: dentro de una sola transacción se marcan `deleted=true` los movimientos activos donde la cuenta es origen o destino (incluidas transferencias) y después la cuenta; cada lápida sube `version` y registra su operación en el outbox. Las consultas de cuentas, movimientos, flujo y presupuestos excluyen cuentas borradas. El hub aplica la misma cascada al recibir una lápida de cuenta y acepta sin conflicto las lápidas idénticas que ya generó. La operación es idempotente.

### 5.3 API pública relevante

`soles-core` expone, entre otras:

- `Store::open(path)` / `Store::in_memory()`
- `create_account`, `delete_account`, `account_transaction_count`, `add_transaction`, `delete_transaction`, `create_category`, `set_budget`
- `accounts_with_balances`, `net_worth_by_currency`, `list_categories`, `cashflow_for_month`, `list_transactions`, `list_budgets`
- `export_csv_string`, `write_csv`, `snapshot`, `write_backup_json`
- `pending_ops`, `mark_ops_synced`, `pull_changes`
- `apply_ops_as_hub`, `apply_remote_changes`, `hub_sync`

El crate no conoce HTTP ni la UI. Las pruebas unitarias cubren las reglas contables, presupuestos, CSV, snapshot, idempotencia y resolución LWW de conflictos.

## 6. Escritorio (`soles-desktop`)

- `eframe 0.38` / `egui`; una sola ventana.
- El release usa el subsistema GUI de Windows: no abre ventana de consola. El icono de ventana y las ilustraciones (Inti, lockup) se cargan desde PNG embebidos; las fuentes Sora y Manrope también están embebidas.
- Panel lateral oscuro con navegación agrupada: **Resumen, Movimientos, Plan mensual, Ajustes y hub**, con el Inti como ancla visual. La interfaz usa el **tema oscuro** descrito en `brand/identidad.md`: fondo azul tinta, superficies redondeadas, bordes finos, texto marfil y acento lima. Las cuentas y movimientos se presentan en listas con separadores; no hay sombras duras ni trama de fondo.
- Resumen: saldos por moneda, ingresos/gastos del mes, cuentas y últimos movimientos.
- Cuentas: cada fila de Inicio ofrece **Eliminar**, con diálogo de confirmación y aviso del número de movimientos en cascada. Los formularios de cuenta, movimiento y presupuesto ofrecen monedas frecuentes o un código ISO escrito a mano.
- Movimientos: búsqueda, eliminación con lápida y alta con categoría personalizada en línea; al cambiar el tipo de movimiento se actualiza la lista de categorías y se preselecciona una válida.
- Plan: presupuestos del mes con progreso y formulario, incluida moneda propia.
- Ajustes: exportación CSV y JSON, **Restaurar respaldo…** (valida el JSON, guarda antes una copia en `exportaciones/` y llama a `Store::import_backup_json`; conserva el dispositivo y la configuración del hub, pero reinicia el cursor), carpeta de datos, formulario de hub (host, puerto, token), iniciar/detener, actualizador con `updates.json` y verificación SHA-256 (con fallback a la API de Releases), tarjeta de apoyo (QR, abrir imagen del QR, descargar QR y Ko-fi) e inicio automático opcional. «Iniciar SOLES minimizado al encender Windows» está desactivado por defecto y escribe `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` con `--start-minimized`; no hay icono de bandeja ni servicio en segundo plano.

## 6.1 Importación de respaldo (escritorio y núcleo)

- `Store::import_backup_json(json) -> Result<usize>` lee un `Snapshot`, exige un `schema_version` entre 1 y el actual, valida duplicados e integridad referencial antes de tocar la base y después reemplaza `categories`, `accounts`, `transactions` y `budgets` en una única transacción `IMMEDIATE`. También vacía `outbox` y `sync_receipts`, pone `last_sync_seq=0`, elimina `changes_etag` y conserva `device_id` y la configuración externa del hub.
- La restauración es local: no publica las filas restauradas en el outbox y no cambia host, puerto ni token. Un archivo inválido falla antes de la transacción y deja los datos como estaban. La copia previa la escribe la interfaz de escritorio antes de llamar al método del núcleo.
- Estado en memoria (`SolesApp`): últimos resultados de consultas; `refresh()` se llama tras cada escritorio o al recibir datos del hub embebido (cada ~900 ms mientras está activo).
- Datos: `Documents\SOLES\datos\soles.sqlite` o `SOLES_DATA_DIR`. Si la primera ruta falla, se prueba en orden `%LOCALAPPDATA%\SOLES`, `%APPDATA%\SOLES`, una carpeta junto al ejecutable y la carpeta temporal; la UI avisa si entra en un respaldo. Los builds de captura/pruebas usan `SOLES_DATA_DIR` aislado.
- El modo de captura de eframe (`__screenshot` + `EFRAME_SCREENSHOT_TO`) permite generar las imágenes de `docs/capturas/desktop/` sin automatización de escritorio.

## 7. Hub local (`soles-hub`)

- Servidor HTTP blocking sobre `tiny_http`; cada petición se atiende en el hilo principal del hub.
- `Store` protegido por el propio hilo; no hay conexiones concurrentes dentro del proceso.
- `spawn(db_path, host, port, token)` abre una conexión en el hilo y permite parar con un `AtomicBool` y `recv_timeout(200 ms)`.
- Endpoints: `GET /api/ping` (abierto), `POST /api/sync` y `GET /api/changes?since=N` (ambos con `X-Soles-Token`).
- `GET /api/changes` devuelve hasta 200 cambios posteriores al cursor en el mismo formato que `changes` de `/api/sync`, con `cursor` y `has_more`. Incluye un `ETag` `"soles-{since}-{cursor}-{has_more}"`; si el cliente lo reenvía en `If-None-Match` y coincide, responde `304` sin cuerpo. Un `since` inválido devuelve `400`; sin token, `401`. El cómputo del sello recorre el log del hub, no el reloj de los dispositivos.
- `apply_ops_as_hub` resuelve escrituras concurrentes por **LWW determinista**: gana el `updated_at` más reciente y, si empatan, el `op_id` lexicográficamente mayor. Cuando una operación no encaja con la versión local (obsoleta o base inesperada), el hub no la guarda tal cual: crea una versión canónica `max(versiones) + 1` con el payload ganador, la registra en el log y guarda `sync_receipts(op_id, resolved_version)`. Un `op_id` repetido devuelve su recibo sin reaplicar ni duplicar. `conflicts` queda vacío porque la política es converger, no pedir una segunda ronda manual.
- `POST /api/sync` sigue siendo la ruta de escritura y de pull paginado del escritorio. Android combina ambas: primero hace el POST de su outbox, luego consulta `/api/changes` de forma condicional y guarda el `ETag` solo cuando aplica la página.
- CLI: `soles-hub --db <ruta> --host 127.0.0.1 --port 8787 --token <token>`.
- Si no se pasa token, genera uno aleatorio con UUID y lo imprime. La app de escritorio genera uno por sesión en el formulario.
- La comparación del token es en tiempo constante sobre la representación UTF-8.

El protocolo y los ejemplos JSON están en [PROTOCOLO_SYNC.md](PROTOCOLO_SYNC.md).

## 8. Android (`app.soles.mobile`)

### 8.1 Capas

```text
MainActivity
  └─ StudioTheme (colores/tipografía)
      └─ SolesApp (estado de pantalla, refreshKey, diálogos, sync, export)
          ├─ Screens: Home / Movements / Plan / Settings
          ├─ Dialogs: Transaction / Account / Budget
          ├─ LedgerDatabase (SQLiteOpenHelper)
          ├─ SyncClient (HttpURLConnection + org.json)
          ├─ SyncNotifier (notificación local opcional)
          ├─ UpdateManager (metadatos, SHA-256 y descarga oficial)
          ├─ SettingsLinks (autor, apoyo, enlaces)
          └─ SupportQr (PNG compartido con Yape, galería y descarga)
```

- No hay ViewModel ni inyección de dependencias externa en 1.0.0: el estado de la pantalla es pequeño y se recalcula con `refreshKey` tras cada operación. Esto reduce dependencias y puntos de fallo; si la UI crece, se separará en ViewModels.
- `SolesApp.kt` concentra componentes y pantallas; `LedgerModels.kt` no depende de Android y puede probarse en JVM; `LedgerDatabase.kt` replica el esquema de Rust.
- El formulario de movimiento es una pantalla completa (`Dialog` con `usePlatformDefaultWidth=false`) con `imePadding` y scroll para teclados pequeños. Incluye chips de moneda, chips de categorías y un campo para crear una categoría propia sin salir del formulario.
- El importe se escribe con teclado decimal; `BasicTextField` lleva `testTag("tx-amount")` para las pruebas de UI.
- La navegación usa `NavigationBar` de Material 3 con cuatro destinos; los botones de acción están en el contenido, no como FAB superpuesto.
- Permisos y componentes: `INTERNET`, `POST_NOTIFICATIONS` (se pide solo al activar avisos) y `WRITE_EXTERNAL_STORAGE` limitado a Android 8–9 para guardar el QR; no hay `BOOT_COMPLETED` ni servicio. Las exportaciones y el QR para Yape se escriben en `filesDir/exports/` y se comparten mediante `FileProvider`, con autoridad `${applicationId}.files`. El `<queries>` del manifiesto declara el paquete `com.bcp.innovacxion.yapeapp` para poder resolver y abrir Yape en Android 11+.
- Apoyo: «Abrir QR en Yape» construye un `ACTION_SEND` de `image/png` con permiso temporal de lectura y paquete Yape (`com.bcp.innovacxion.yapeapp`). Si esa versión de Yape no acepta imágenes, guarda el QR en `Pictures/SOLES` (Android 10+) y abre Yape con un aviso para elegir la imagen al escanear. «Descargar QR» guarda el PNG en la galería; no se muestra número, nombre ni teléfono. En Android 8–9 la descarga pide permiso de escritura, que ya está limitado a esas versiones.

### 8.2 Firma y build

- `applicationId = app.soles.mobile`, namespace `app.soles.mobile`, `minSdk=26`, `compileSdk=36`, `targetSdk=36`, `versionName=1.0.0`, `versionCode=10000`.
- Gradle 8.14.3, AGP 8.13.0, Kotlin 2.2.10, Compose BOM 2025.09.00, material3, activity-compose 1.10.1, core-ktx 1.16.0.
- Build debug: permite cleartext HTTP solo en el manifiesto de debug (emulador local). El build release no lo permite; la sincronización release necesitará TLS, que todavía no está implementada.
- El APK de `artifacts/` está firmado con clave debug; no está pensado para distribución en tienda.

## 9. Datos en disco y copias

- Escritorio: por defecto `Documents\SOLES\datos\soles.sqlite` (WAL + `-wal/-shm`), con las alternativas de la sección 6; exportaciones en `exportaciones\` dentro de la carpeta de datos activa.
- Android: base privada `soles.db`; exportaciones en `filesDir/exports/`.
- El CSV y el snapshot JSON son **copias legibles**, no un respaldo automático. El snapshot de escritorio no está cifrado en 1.0.0.
- Próximo paso de respaldo (v0.2): sobre cifrado con contraseña (Argon2id + AES-256-GCM), restauración transaccional y prueba de restauración completa. Hasta entonces, el archivo JSON debe guardarse con las mismas precauciones que la base.

## 10. Seguridad y privacidad

### Lo que ya existe

- La app de escritorio y Android funcionan sin cuenta ni telemetría.
- La red solo se usa para sincronizar cuando el usuario pulsa; Android no pide permisos de SMS, contactos, ubicación ni almacenamiento.
- Token por cabecera `X-Soles-Token`, comparación en tiempo constante, cuerpo limitado por `read_to_string` (pendiente un límite explícito de tamaño en v0.2).
- Validación de entradas antes de escribir: importes, fechas, monedas, categorías, cuentas y transferencias.
- El build release Android no permite cleartext; el modo debug lo permite solo para pruebas locales.
- El archivo `research` y los datos de pruebas no contienen nombres de usuarios de reseñas; el CSV publicado eliminó nombres e imágenes de perfil.

### Lo que falta antes de llamarlo «seguro para producción»

| Riesgo | Estado actual | Objetivo v0.2 |
|---|---|---|
| HTTP en LAN sin cifrar | 1.0.0 con token; documentado | TLS con certificado propio y huella fijada; QR con la huella |
| Token de hub compartido y persistente | Formulario/CLI; no expira | Emparejamiento por QR + tokens por dispositivo y revocación |
| Robo de laptop/teléfono | Datos en SQLite sin cifrado de app | SQLCipher + Keystore/Credential Manager; bloqueo biométrico |
| Respaldo JSON sin cifrar | Exportación manual | Argon2id + AES-256-GCM + checksum; contraseña nunca guardada |
| Importaciones maliciosas | No hay importación aún | Límites de tamaño, esquema, base temporal y vista previa |
| Dependencias y supply chain | Lockfiles/caché local | SBOM, CI, releases firmadas y revisión de dependencias |
| Conflictos de sync | Resueltos por LWW determinista; no hay UI para recuperar la versión perdedora | Historial/recuperación de versiones y emparejamiento seguro |

## 11. Eficiencia

- **Memoria y arranque:** UI nativa; sin WebView, sin motor JS, sin SDK de analítica. Las consultas se ejecutan bajo demanda y las listas visibles se limitan (250 movimientos en Android, 300 en escritorio).
- **SQLite:** WAL, `synchronous=NORMAL`, `temp_store=MEMORY`, `busy_timeout=5000`, índices en fecha, cuenta origen/destino y categoría. Los saldos y presupuestos se calculan con agregados SQL, no en bucles de UI. Android lee en `readableDatabase`, carga las cuentas una sola vez por refresco y filtra el mes del presupuesto en SQL.
- **Red:** el sync delta envía solo el outbox y pide cambios posteriores al cursor; páginas de 200 cambios con `has_more`. El hub no reenvía el libro entero.
- **Sondeo condicional:** Android guarda el `ETag` en `meta`; con `If-None-Match` el hub puede responder `304` sin volver a serializar el cuerpo. «Desactivar» cambios entrantes no detiene el POST ni el GET, pero no aplica ni mueve el cursor/ETag, de modo que al reactivarlo se reciben los cambios del hub que quedaron sin aplicar.
- **Escritura:** cada operación local es una transacción atómica y la UI no espera a la red.
- **Medición pendiente:** no hay benchmark de 20.000 movimientos en hardware real en este corte. La tabla de presupuesto de rendimiento está en [PRUEBAS.md](PRUEBAS.md).

## 12. Deuda técnica conocida y siguiente iteración

1. **Doble esquema Rust/Kotlin:** deben evolucionar juntos. El corte actual usa el esquema 3: `sync_receipts` en el hub, `incoming` en Android, `deleted` en cuentas y meta `changes_etag`. Rust y Android migran sus bases anteriores conservando los datos; ambos lados tienen pruebas de actualización y las pruebas de sync cubren el estado canónico.
2. **Categorías propias sin editor:** se pueden crear y sincronizar desde los formularios, pero todavía no renombrar, recolorear ni eliminar; no se editan las 9 base.
3. **Sin edición de movimientos:** solo alta y borrado lógico. La edición requiere decidir si se incrementa versión sobre el mismo ID o se emite un asiento de corrección; se propondrá edición versionada con auditoría.
4. **Transferencias multi-moneda:** rechazadas explícitamente; requieren tasa, fecha y cuenta de origen/destino, no un simple cambio de moneda.
5. **Sin cifrado/TLS real:** es la mayor brecha para salir de la red de confianza. No usar el hub en redes no confiables todavía.
6. **Sin restauración/importación:** el siguiente paso de portabilidad; el snapshot JSON se exporta pero todavía no se restaura desde la UI.
7. **Un solo perfil por base:** el hogar y los perfiles se diseñarán cuando el sync de un usuario sea estable.
8. **Cobertura en dispositivo real:** la interfaz 1.0.0 está cubierta con Robolectric; el flujo real Android↔hub se comprobó en la ronda 0.1.0 (AVD Android 10, 14 y 17.2), pero no se reinstaló para cada cambio de 1.0.0. Queda pendiente repetir el flujo de categorías/monedas y borrado en un AVD con el APK 1.0.0.
