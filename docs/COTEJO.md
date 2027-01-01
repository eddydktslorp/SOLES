# Cotejo de calidad de SOLES 1.0.0

**Fecha:** 1 de enero de 2027  
**Alcance:** escritorio Windows (Rust/egui), hub local (Rust) y app Android (Kotlin/Compose).  
**Referencia:** los 22 criterios de `criterios-proyectos-eddydktslorp.md`. El script local `scan_project` devolvió **20/20 controles automáticos en PASS**; la tabla distingue lo verificado de lo que sigue parcial.

| # | Criterio | Estado | Evidencia y límite |
|---:|---|---|---|
| 1 | Código optimizado | Cumple | Escritorio en Rust (10 `.rs` + `Cargo.toml`) y app Android real (`AndroidManifest.xml`, Kotlin/Compose, APK local). Las capturas de escritorio usan el binario release; no hay benchmark de rendimiento ni promesa porcentual. |
| 2 | Higiene del repositorio y del código | Cumple | `clean_code` PASS sobre 68 archivos de texto rastreados: sin marcadores de tareas pendientes, restos de depuración ni carpetas generadas versionadas. `target/`, `build/`, `.gradle/`, `datos/` y `research/` están ignorados. |
| 3 | Privacidad y datos sensibles | Cumple | `privacy_clean` PASS: sin rutas de usuario, correos, teléfonos, tokens ni secretos en el texto versionado. La interfaz, README y SUPPORT no muestran el número de transferencia: el apoyo es QR y Ko-fi. Sigue sin TLS ni cifrado local, y el actualizador solo consulta GitHub al pulsar el botón. |
| 4 | Autoría en documentación y configuración | Cumple | `eddydktslorp` aparece en README, LICENSE, NOTICE, `authors` de Cargo y configuración de build; [AUTHORS.md](../AUTHORS.md) conserva el DCO y las fuentes OFL mantienen su licencia. |
| 5 | Apoyo dentro de la app | Cumple | Ajustes de Android y escritorio muestran el QR recortado y el enlace a Ko-fi; no muestran nombre ni número. Android abre Yape con la imagen o, si no acepta el intent, la guarda en la galería; escritorio abre el PNG en el visor. Ambas apps añaden **Descargar QR**. [SUPPORT.md](../SUPPORT.md) explica que el apoyo es voluntario. |
| 6 | Licencia no comercial con atribución y año | Cumple | PolyForm Noncommercial 1.0.0 en [LICENSE](../LICENSE) y atribución en [NOTICE](../NOTICE); copyright actualizado a 2027 también en `build.rs`. No se llama «open source» ni AGPL. |
| 7 | Sistema de diseño Studio explícito | Cumple | `StudioTheme` es el punto de entrada de Android y la interfaz oscura comparte paleta Sora/Manrope/Inti con escritorio. Evidencia en [identidad.md](../brand/identidad.md) y capturas. |
| 8 | Última release pública y coherente | Cumple | Una sola release pública `v1.0.0`, la más reciente, con versión 1.0.0 y tres binarios. En esta revisión se reemplazaron los activos del mismo release; `versionCode=10000`, `versionName=1.0.0`, Cargo 1.0.0 y el tag se movieron al commit publicado. |
| 9 | Recursos base y extras | Cumple | `resources` PASS: README, licencia, configuración de build y assets versionados; documentación, pruebas, scripts y capturas son extras. |
| 10 | Capturas de uso reales | Cumple | `visuals` PASS: 24 imágenes de uso además de iconos. 7 capturas Android de Robolectric y hoja de contacto actuales; 01–04 de escritorio regeneradas desde el release. `05-tras-sync-android.png`, `06-primera-vez.png` y `07-aviso-ruta.png` de escritorio son históricas; las capturas reales de emulador y el flujo `adb` son de 0.1.0. |
| 11 | Actualizador integrado | Cumple | `updater` PASS: escritorio usa `self_update.rs` + `self-replace`; Android usa `SolesUpdateManager` con descarga del APK oficial. Consultan GitHub al pulsar el botón. No se hizo una instalación completa de actualización en un AVD. |
| 12 | Marca de autoría dentro de la app | Cumple | `build_author` PASS: «Por eddydktslorp · github.com/eddydktslorp» está en `SettingsLinks.kt` y `settings_links.rs`, visible y clicable en Ajustes en ambas plataformas. |
| 13 | README claro, honesto y con voz propia | Cumple | `readme` PASS: inicio copiable, propósito concreto, «Cuándo no usarlo», límites de seguridad, licencia, capturas y sin relleno de marketing. |
| 14 | Commits legibles y trazables | Cumple | `commits` PASS: últimos 5 con prefijo Conventional, asunto de 72 caracteres o menos y cuerpo útil; los cambios de esta revisión tienen su propio commit con DCO. |
| 15 | Datos persistentes y migraciones seguras | Parcial | SQLite con migraciones v1→v2→v3, escritura transaccional, outbox durable, ETag persistente en el cliente Android y exportación CSV/JSON. **Falta importar o restaurar una copia desde la interfaz**: la documentación ya lo declara pendiente. |
| 16 | Sincronización fiable | Parcial | Implementados idempotencia por `op_id`, tombstones versionados, outbox persistente, páginas de 200, `GET /api/changes` autenticado con ETag/304 y prueba Rust del contrato. **No existe resolución visual de conflictos ni fusión LWW**: el hub conserva la versión canónica y la UI solo avisa del conflicto. Tampoco hay TLS, rotación del token ni CORS restrictivo; HTTP + token es para red local de confianza. |
| 17 | Control de cambios entrantes y notificaciones | Cumple con límite | En Ajustes: Guardar automático, Preguntar y Desactivar. Preguntar guarda cada cambio en `incoming` con Guardar/Descartar; Descartar registra el `op_id` para no resucitarlo. Hay contador en la pestaña Ajustes y explicación del estado vacío. Desactivar no aplica ni mueve el cursor, pero el POST y el GET siguen sondeando; al reactivar llegan los pendientes. La notificación del sistema solo se pide con permiso y se usa si la app no está visible; la bandeja propia es la lista de Ajustes. |
| 18 | Autoarranque y segundo plano con límites honestos | Parcial | En escritorio, Ajustes ofrece «Iniciar SOLES minimizado al encender Windows», desactivado por defecto; escribe `HKCU\...\Run` con `--start-minimized`. **No hay icono de bandeja ni ventana oculta en bandeja**; la ventana arranca minimizada en la barra de tareas. Android no tiene servicio ni receptor de arranque y no se inicia solo; está documentado. No se probó el arranque tras reiniciar Windows. |
| 19 | Interfaz usable, accesible y coherente | Cumple con límite | Capturas revisadas tras el cambio; el botón de apoyo muestra QR y no número. Hay etiquetas accesibles en iconos y estados vacíos útiles. No se hizo una auditoría de teclado/foco ni de lector de pantalla en dispositivo físico. |
| 20 | Código legible y convenciones seguras | Cumple | `code_quality` PASS: sin fechas de día con `toISOString()` ni `console.log` en la interfaz revisada (24 archivos). Sin marcadores de tareas pendientes ni restos de depuración. |
| 21 | Pruebas reales y documentación honesta | Cumple con límite | Rust 13+1+2; Android 19 activas; E2E contra hub real 26 s; builds release y capturas reales. No se repitió el flujo en emulador o dispositivo físico para 1.0.0; queda declarado en README y [PRUEBAS.md](PRUEBAS.md). |
| 22 | Cierre y publicación reproducible | Cumple | Documentos, pruebas y capturas actualizados; hashes en [PRUEBAS.md](PRUEBAS.md); commit `fix(calidad): reforzar sincronización, privacidad y publicación` con cuerpo y DCO; `main` y tag `v1.0.0` en GitHub; release única con los tres activos reemplazados y verificados por API. |

## Límites que siguen vigentes

- TLS, cifrado local, token rotatorio, CORS restrictivo y resolución visual de conflictos/fusión LWW.
- Importación/restauración de respaldo, edición de movimientos en UI, edición/borrado de categorías y build Android release firmada con clave de publicación; el APK entregado es debug.
- Icono de bandeja e inicio realmente oculto en escritorio; autoarranque Android con servicio/receptor.
- Prueba funcional nueva en un emulador o dispositivo real para 1.0.0. La evidencia real de sincronización `adb` corresponde a 0.1.0; esta ronda usó Rust, JVM/Robolectric, E2E con hub y comprobaciones del APK/EXE.

## Reproducir

Los comandos, cantidades y SHA-256 están en [PRUEBAS.md](PRUEBAS.md). Los binarios publicados se enlazan desde [README.md](../README.md#capturas-y-artefactos).
