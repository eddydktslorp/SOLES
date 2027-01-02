# Pruebas y validación

Corte final: **1 de enero de 2027**. Entorno: Windows, Rust 1.101 (`stable-x86_64-pc-windows-gnu`), JDK 21.0.7, Android SDK 36, Gradle 8.14.3, AGP 8.13.0, Kotlin 2.2.10.

## 1. Resumen

| Suite | Resultado |
|---|---|
| Rust · `soles-core` | **15/15** pruebas unitarias |
| Rust · `soles-hub` | **4/4** pruebas de integración HTTP |
| Rust · escritorio | **3/3** pruebas unitarias; `cargo build --release --workspace` OK para 1.0.0; icono PE incrustado; capturas reales de Inicio, Movimientos, Plan y Ajustes con el archivo de esa versión |
| Android · JVM/Robolectric | **21/21** pruebas activas (3 core + 9 base de datos + 2 actualizador + 7 UI); `assembleDebug` OK |
| Android · E2E opcional | **1/1** en la corrida configurada contra hub Rust (`run-e2e.ps1`): 57 s, `BUILD SUCCESSFUL` y `E2E OK` |
| Android · APK 1.0.0 | `versionName=1.0.0`, `versionCode=10000`, `minSdk=26`, `targetSdk=36`; icono adaptativo propio y compilado con clave debug |
| Emulador real · ronda anterior | Flujo `adb` de la ronda 0.1.0: **14 cambios recibidos**, gasto S/ 24,90 enviado, hub con 3 cuentas, 9 movimientos y 3 presupuestos; el flujo `adb` no se repitió para 1.0.0 |

## 2. Rust

Comando ejecutado:

```powershell
$env:PATH = "$HOME\.cargo\bin;$env:PATH"
$env:TEMP = "$PWD\target"; $env:TMP = "$PWD\target"; $env:TMPDIR = "$PWD\target"
cargo +stable-x86_64-pc-windows-gnu test --workspace
```

Resultado: `running 15 tests … ok`, `running 4 tests … ok`, `running 3 tests … ok`, sin fallos.

`soles-core` verifica:

- formato de dinero sin coma flotante (`S/ 1.234,56`, negativos, otras monedas);
- validación de fechas/meses y rechazo de importes cero/negativos;
- saldo derivado, transferencia neutra para ingresos/gastos;
- presupuestos que solo cuentan el mes/categoría/moneda correctos, con ID determinista por mes/categoría/moneda para que dos dispositivos con los mismos datos de ejemplo no choquen al sincronizar;
- CSV completo y snapshot con 3 cuentas, 8 movimientos y 3 presupuestos de ejemplo;
- idempotencia del hub, LWW por `updated_at` con empate estable por `op_id`, versión canónica y recibos repetidos sin efecto, y cursor incremental.
- borrado de cuenta en cascada: saldos, movimientos activos, transferencias que tocan la cuenta y lápidas versionadas en el outbox; segunda llamada idempotente;
- aplicación de una lápida de cuenta en el hub y en otro dispositivo, con cascada y convergencia sin conflictos al reenviar las lápidas originales;
- migración de una base v1 a v2: conserva la cuenta existente y añade `deleted` con valor 0.
- categorías propias en español e inglés: nombre normalizado, ID determinista (mismo nombre + tipo siempre coincide), creación idempotente y envío entre dos dispositivos con el mismo resultado.
- restauración de un respaldo JSON: reemplaza cuentas, categorías, movimientos y presupuestos; conserva el dispositivo local, reinicia el cursor y no deja outbox pendiente; un archivo con referencias inválidas se rechaza sin tocar los datos actuales.

`soles-hub` levanta un servidor real en `127.0.0.1:0` y prueba: ping abierto, rechazo 401 sin token, rechazo 403 con cabecera `Origin`, push autenticado, pull de cambios, idempotencia, segunda ronda de un dispositivo y `GET /api/changes` con ETag (`304` si no cambió, `200` con cambios nuevos y `400` con `since` inválido).

Escritorio: `cargo +stable-x86_64-pc-windows-gnu test --workspace` incluye las 3 pruebas de `soles-desktop` (rutas de apoyo y actualizador, incluidas la lectura de `updates.json`, el fallback a la API y el rechazo de un SHA-256 incorrecto); el build release se ejecutó con `EFRAME_SCREENSHOT_TO` y salió con código 0. Las capturas se generaron desde el binario real (no son maquetas): [capturas de escritorio](capturas/desktop/).

## 3. Android: pruebas JVM y de interfaz

Comandos:

```powershell
$env:JAVA_HOME = "$HOME\.gradle\jdks\eclipse_adoptium-21-amd64-windows.2"
$env:ANDROID_HOME = "$env:LOCALAPPDATA\Android\Sdk"
cd android
.\gradlew.bat testDebugUnitTest --rerun-tasks
```

Resultado por archivo:

| Archivo | Pruebas | Fallos | Qué cubre |
|---|---:|---:|---|
| `LedgerModelsTest` | 3 | 0 | formato/parseo de importes, etiquetas de mes/fecha/tipo |
| `LedgerDatabaseTest` | 9 | 0 | saldos demo, presupuestos, outbox/CSV, aplicación remota idempotente, borrado en cascada, lápidas remotas, migración v1→v3, categorías propias y cola `incoming` (Guardar/Descartar sin resucitar) |
| `UpdateManagerTest` | 2 | 0 | comparación semver, validación de URL oficial, lectura de `updates.json`/`SHA256SUMS.txt` y comprobación del SHA-256 del APK |
| `ScreenshotSmokeTest` | 7 | 0 | primera pantalla, 4 pestañas, alta offline con categoría propia y moneda, confirmación de borrado de cuenta, tarjeta de apoyo sin número, preparación del intent del QR y política de cambios entrantes; guarda 7 capturas |
| `SyncClientE2ETest` | 1 | 0 cuando hay hub; se omite en la corrida normal sin variables E2E | cliente Android ↔ hub Rust real |

La corrida completa sin hub termina `BUILD SUCCESSFUL`: 21 pruebas activas pasan y la E2E se marca *skipped*. La corrida con `SOLES_E2E_HUB_URL`/`SOLES_E2E_HUB_TOKEN` ejecuta la vigésima segunda y pasa. El archivo `android/app/build/test-results/testDebugUnitTest/` conserva el detalle XML.

Las capturas de `ScreenshotSmokeTest` están en `android/app/build/screenshots/` y publicadas en [capturas/android](capturas/android/). La prueba de alta escribe **24,90** en el campo con `testTag("tx-amount")`, pulsa “Guardar movimiento”, verifica que el diálogo desaparece y que la base pasa de 8 a 9 movimientos. La prueba de categoría propia escribe “Mascotas”, la guarda y verifica que reaparece como opción; la de moneda cambia a euros y comprueba que el importe queda en esa divisa.

La prueba de interfaz del borrado abre el diálogo desde el icono de papelera, comprueba el aviso y pulsa `confirm-delete-account`; después verifica que la cuenta desaparece de Inicio y que el número de movimientos baja de 8 a 4. Los diálogos modales de Compose no se capturan en el PNG del decorView de Robolectric, por eso la evidencia visual de la confirmación es la prueba de interacción, no una captura.

## 4. Prueba de interoperabilidad Android ↔ Rust

Script reproducible:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\scripts\run-e2e.ps1
```

El script compila hub y escritorio, crea una base canónica nueva con los datos de ejemplo del escritorio, inicia `soles-hub.exe` en `127.0.0.1:8790`, ejecuta `SyncClientE2ETest` y finalmente consulta SQLite para comprobar el resultado del lado hub.

Salida del último corte (30 de diciembre de 2026):

```text
BUILD SUCCESSFUL in 57s
E2E OK · cuentas en hub: ['Efectivo', 'Cuenta principal', 'Ahorros', 'Desde Android'] · movimientos: 9
```

Qué demuestra:

- Android parte de una base vacía y recibe 3 cuentas, 8 movimientos y 3 presupuestos creados en Rust.
- El saldo de “Cuenta principal” coincide en ambos lados: **S/ 3.365,50**.
- Android crea la cuenta “Desde Android” (S/ 123,45), gasta S/ 3,45 y sincroniza: el hub la acepta, sin conflictos, con saldo final S/ 120,00.
- Los `op_id`, versiones, monedas e importes del payload JSON son compatibles entre Rust y Kotlin.

## 5. Emulador Android real

Esta sección conserva la evidencia del flujo real de la ronda de rediseño oscuro. El borrado de cuentas se añadió después y se validó con las suites Rust, Robolectric y E2E JVM descritas en la sección 9; no se volvió a encender un AVD en esa ronda.

Se verificó `emulator-check accel` → `WHPX(10.0.26200) is installed and usable`; `HypervisorPresent=True`. AVD usada:

| AVD | Android | Imagen | Resultado |
|---|---|---|---|
| `Medium_Phone_2` | 14 (API 34 ext12) | google_apis_playstore x86_64 | **Arrancó, app instalada y probada** |
| `Medium_Phone` | 10 (API 29) | google_apis_playstore x86_64 | **Arrancó, APK instalado y app abierta**; smoke de primera pantalla |
| `Medium_Phone_3` | 17 (API 37.2) | google_apis_playstore_ps16k x86_64 | **Arrancó, APK instalado y app abierta**; smoke de primera pantalla |

La matriz cubre tres APIs distintas (29, 34 y 37) sobre pantallas 1080 × 2400. En las tres se confirmó `mCurrentFocus=app.soles.mobile/…MainActivity` y se tomó captura de la pantalla inicial. El flujo completo de alta, sincronización y escritorio se ejecutó en Android 14. Las capturas de los tres AVD de esa ronda no se conservan en el repositorio; los resultados de `adb` quedan documentados aquí.

Especificaciones de la AVD usada: 1080 × 2400 px, densidad 420 dpi, 2 GB RAM. APK `0.1.0` instalado con `adb install -r`; `topResumedActivity` confirmó `app.soles.mobile/.MainActivity`.

### Flujo real ejecutado con `adb`

1. **Primer arranque:** pantalla vacía con “Empieza con una cuenta”; “Crear cuenta” y “Datos de ejemplo” visibles.
2. **Cargar ejemplo:** toque en “Datos de ejemplo”; Inicio muestra **S/ 3.843,00** y **US$ 800,00**, tres cuentas, ingresos S/ 2.970,00 y gastos S/ 1.227,00.
3. **Pull limpio:** se borraron los datos de la app; en Ajustes se ingresó token `soles-emulador-2026` y se pulsó “Guardar y sincronizar”. Resultado visible: **“Sincronizado: 0 enviados, 14 recibidos.”**, cursor 14. Inicio muestra los datos del hub (S/ 3.843,00).
4. **Alta offline:** desde los datos traídos del hub se abrió “Nuevo movimiento” → importe `24.90` → “Guardar movimiento”; Inicio muestra **S/ 3.818,10**, gastos S/ 1.251,90 y Efectivo S/ 452,60. El formulario tenía Gasto, Efectivo y Comida preseleccionados; no se usó red.
5. **Push:** nueva sincronización desde Ajustes: **“Sincronizado: 1 enviado, 0 recibidos.”**, cursor 15. La app se recompiló después de corregir la pluralización; el envío ya estaba verificado en esta corrida.
6. **Verificación canónica:** SQLite del hub: 3 cuentas, **9 movimientos**, 3 presupuestos, último `amount_minor=2490`, `outbox max(seq)=15`.
7. **Verificación en escritorio:** al abrir el escritorio contra la misma base, el resumen muestra S/ 3.818,10, Efectivo S/ 452,60 y el movimiento “Comida” del 30 de diciembre por –S/ 24,90 enviado desde Android.
8. **Exportar CSV:** el botón abre el selector del sistema (`ChooserActivity`) y crea `files/exports/soles-movimientos-20261230-014317.csv` (1.147 bytes) en la carpeta privada de la app.

Capturas reales del emulador (pantalla vacía, inicio con datos, formulario, después de guardar, sincronización, datos recibidos y gasto local) fueron evidencia de esa ronda, pero ya no se conservan en el repositorio. El flujo se documenta en los pasos anteriores.

> **Corrección de integridad encontrada en esta ronda:** al sincronizar dos dispositivos que habían cargado los datos de ejemplo, el hub devolvió 422 porque ambos creaban el mismo presupuesto (mes/categoría/moneda) con IDs UUID distintos. Se corrigió en el modelo: el ID del presupuesto es determinista y una creación idéntica —salvo `updated_at`— se considera ya aplicada. El test `identical_budgets_from_two_demo_devices_converge_without_conflict` cubre el caso. La base del hub se descartó y se repitió el flujo limpio anterior.

> Antes del reinicio, los intentos con `-accel off` y `ANDROID_I_WANT_MY_TCG=yes` no llegaban a ADB porque faltaba el hipervisor. Tras activar WHPX en Windows, el mismo AVD arrancó en aproximadamente un minuto. Esto confirma que el bloqueo era del entorno, no del APK.

## 6. Artefactos de la ronda funcional (histórico)

Los binarios intermedios de la ronda de categorías y monedas se retiraron al consolidar el único release 1.0.0. La tabla vigente de tamaños y SHA-256 está en la sección 11; el manifiesto actual del APK declara `package=app.soles.mobile`, `versionCode=10000`, `versionName=1.0.0`, `minSdk=26`, `targetSdk=36`, `compileSdk=36`, permiso `android.permission.INTERNET` y el permiso interno de FileProvider.

## 7. Brechas conocidas y próximas pruebas

- La convergencia ya es automática por LWW determinista (ADR 015), pero no existe una bandeja que muestre o recupere la versión perdedora.
- La sincronización usa HTTP + token en la 1.0.0; TLS con huella fijada, QR, cifrado local y backups cifrados siguen pendientes. El hub no debe exponerse a Internet.
- No hay benchmark de 20.000 movimientos ni prueba de estrés de varios días; la tabla de métricas es un objetivo, no un resultado.
- En Android 10 y Android 17.2 solo se hizo smoke de arranque y primera pantalla; el flujo completo de sincronización no se repitió allí.
- El APK es debug y está firmado con clave de desarrollo.
- Las categorías propias se pueden crear y borrar sus movimientos desde la cuenta, pero aún no hay pantalla para renombrar o eliminar una categoría, ni presupuestos con categoría propia.

## 8. Ronda de rediseño de interfaz y sincronización

Después de la primera entrega, el propietario pidió conservar el logo del Inti y reestructurar todo lo demás. La ronda cerrada el 30 de diciembre de 2026 deja la app así:

Las cifras de validación de esta sección son las del cierre de esa ronda (9/9 y 10 activas); la sección 9 registra el recuento actualizado tras añadir el borrado de cuentas.

- **Logo Inti intacto**: `brand/soles_lockup.png`, `soles_icon.png`, `soles_wordmark.png` e `inti_hero.png` son los mismos; el icono Android y el icono de ventana no cambiaron. El Inti aparece en el lockup y como ilustración en el panel de saldo, el estado vacío y la barra lateral.
- **Paleta oscura**: fondo `#0B1020`, barra lateral `#0C1324`, superficies `#141C2E`, inputs `#1C273D`, texto marfil `#F5F3EC`, texto secundario `#9AA7BF`, acento lima `#C7F36B`, acento oscuro `#14210A`, violeta `#9B8CFF`, peligro `#FF7E8C`, aviso `#F5BE70`, bordes `#2A3652` y panel de saldo `#152635`. Se eliminan el turquesa, el rosa y las sombras duras de la ronda anterior. Detalle en [brand/identidad.md](../brand/identidad.md).
- **Tipografía**: Sora Bold/SemiBold para titulares y cifras; Manrope Medium/SemiBold/Bold para texto y controles. En Android se usan pesos estáticos extraídos de las fuentes variables; en escritorio se embeben los TTF. Licencias OFL incluidas.
- **Estructura sintetizada**: una cabecera compacta con logo y chip `LOCAL`; acciones principales en el encabezado o en un botón ancho; el saldo, ingresos, gastos y progreso se agrupan en una sola tarjeta; las cuentas y los movimientos van en listas con separadores discretos; Plan usa una tarjeta con barras y porcentajes; Ajustes separa respaldo, hub y una nota de seguridad más corta. Sin tarjetas apiladas ni textos de relleno.
- **Android**: `SolesApp.kt` y `Theme.kt` se reescribieron con la nueva jerarquía y paleta. En Inicio y Plan el CTA ocupa una fila debajo del título para evitar que el título se parta; en Movimientos sigue a la derecha. Se corrigió además la pluralización («1 enviado», «1 conflicto»). Las capturas de contacto y Robolectric se regeneraron a 390 × 844 dp; la hoja [contacto.png](capturas/android/contacto.png) es 1270 × 2907.
- **Escritorio**: `main.rs` reescribe la interfaz: barra lateral con lockup y chip, resumen oscuro con el Inti a la derecha, listas agrupadas, búsqueda estilizada, planes en tarjeta y ajustes en tres bloques. Se conserva todo el comportamiento (cuentas, movimientos, plan, hub, exportación, borrado con confirmación) y se mantiene el ejecutable release sin consola.
- **Almacenamiento**: la app acepta `SOLES_DATA_DIR`; si no está o falla prueba `Documents\SOLES\datos`, `%LOCALAPPDATA%\SOLES`, `%APPDATA%\SOLES`, una carpeta junto al ejecutable y temporal, en ese orden. La prueba de esta ronda con una letra de unidad inexistente terminó en `Documents\SOLES\datos`; la primera ejecución con el release final sin base previa también se verificó. Las capturas de esa ronda ya no se conservan.
- **Presupuestos duplicados**: corregido el conflicto 422 al sincronizar dos datos de ejemplo; ID determinista por mes/categoría/moneda e idempotencia de creaciones idénticas. Ver la nota de la sección 5.

Validación final de la ronda:

- **Rust:** `cargo test --workspace` → **9/9** `soles-core` + **1/1** `soles-hub`; `cargo build --release -p soles-desktop -p soles-hub` termina correctamente.
- **Android:** `testDebugUnitTest assembleDebug` → **10 activas OK** (3 modelos + 4 base de datos + 3 UI) y la E2E opcional omitida en la corrida sin hub; APK final reconstruido.
- **E2E real Android 14 ↔ hub Rust:** pull `0 enviados, 14 recibidos` (cursor 14) → gasto offline S/ 24,90 → push `1 enviado, 0 recibidos` (cursor 15) → hub con 3 cuentas, 9 movimientos, 3 presupuestos y `max(seq)=15`. El escritorio abrió esa base y mostró S/ 3.818,10, Efectivo S/ 452,60 y el gasto «Comida» de S/ 24,90 del 30 de diciembre. La suite final sin variables omite la E2E JVM; la interoperabilidad de esta ronda se verificó con el flujo `adb` anterior.
- **Capturas:** 6 nuevas de Android (Robolectric), hoja de contacto, 7 de escritorio y 7 de Android 14 real fueron las evidencias de esa ronda; las históricas ya no se versionan. Android 10 y 17.2 se reabrieron con el rediseño; fueron smoke de primera pantalla en cada AVD.

## 9. Ronda de borrado de cuentas

El propietario pidió poder borrar cuentas, corregir errores y optimizar sin tocar lo que ya funcionaba. Se añadió el borrado en ambas plataformas:

- **Qué hace:** cada cuenta de Inicio tiene **Eliminar**. En Android es un icono de papelera; en escritorio, la acción discreta «Eliminar». El diálogo muestra el nombre, advierte que se eliminarán también sus movimientos y no se puede deshacer; cancelar no cambia nada.
- **Cascada versionada:** en una sola transacción SQLite se marcan como borrados los movimientos activos donde la cuenta es origen o destino (las transferencias desaparecen de las dos cuentas) y luego la cuenta. Cada lápida incrementa `version`, actualiza `updated_at` y registra su operación en el outbox. Repetir el borrado devuelve 0 movimientos y no añade operaciones.
- **Sincronización:** el hub, al recibir la lápida de cuenta, aplica la cascada en la misma transacción; al recibir después las lápidas de los movimientos que ya generó, las reconoce como idénticas y no reporta conflicto. `apply_remote_changes` en Android también aplica la cascada local si solo llega la lápida de la cuenta. Las consultas excluyen cuentas borradas: saldos, flujo, movimientos, presupuestos y datos de ejemplo.
- **Esquema 2:** Rust añade `accounts.deleted` y migra con `ALTER TABLE` si una base v1 no la tiene; Android sube `SQLiteOpenHelper` de 1 a 2 con la misma migración. Se añadió una prueba en cada lado que crea una base v1 con una cuenta y comprueba que la cuenta y su saldo se conservan tras abrirla.
- **Correcciones internas:** el upsert remoto de una cuenta en Android ya no usa `INSERT OR REPLACE` (que podía reemplazar la fila referenciada por movimientos); actualiza por id y solo inserta si no existe. El borrado de cuenta también se bloquea si se intenta añadir después un movimiento a una cuenta eliminada. Los helpers nuevos evitan duplicar la lógica de contar y marcar movimientos.

Validación final de la ronda:

- **Rust:** `cargo +stable-x86_64-pc-windows-gnu test --workspace` → **12/12** `soles-core` + **1/1** `soles-hub`. Los tests nuevos cubren cascada local, cascada del hub y convergencia entre dos dispositivos, y migración v1→v2.
- **Android:** `testDebugUnitTest assembleDebug` → **14 activas OK** (3 modelos + 7 base de datos + 4 UI); la E2E se omite en la corrida sin hub. `LedgerDatabaseTest` cubre borrado local, lápida remota repetida y migración; la prueba de UI pulsa el icono, confirma el diálogo y verifica la cascada visible.
- **E2E JVM:** `scripts/run-e2e.ps1` volvió a pasar con el hub real: `E2E OK · cuentas en hub: ['Efectivo', 'Cuenta principal', 'Ahorros', 'Desde Android'] · movimientos: 9` (la prueba E2E vuelve a ejecutarse y no se omite).
- **Escritorio:** build release correcto y captura real [01-inicio.png](capturas/desktop/01-inicio.png) con las acciones `Eliminar`. No se repitió el flujo `adb` en un AVD ni se capturó el diálogo modal de escritorio: las pruebas de borrado son las suites anteriores.
- **Artefactos:** los tres binarios de `artifacts/` se reconstruyeron; la tabla final está en la sección 11. La sección 5 y las capturas reales del emulador corresponden al corte anterior a esta función.

## 10. Ronda 1.0.0: variedad, rendimiento, cotejo y publicación

Validación al cierre (30 de diciembre de 2026):

- **Rust:** `cargo +stable-x86_64-pc-windows-gnu test --workspace --quiet` → **13/13** `soles-core` y **1/1** `soles-hub`. `cargo build --release -p soles-desktop -p soles-hub` termina correctamente, sin warnings. El test nuevo `custom_categories_are_stable_and_sync_to_other_devices` cubre creación, reutilización con normalización, colisión de ID entre nombre español/inglés, outbox y sync con hub y segundo dispositivo.
- **Android:** `testDebugUnitTest assembleDebug` → **BUILD SUCCESSFUL**, 18 pruebas activas (3 modelos + 8 base de datos + 7 UI) y la E2E omitida sin variables.
- **E2E JVM:** `scripts/run-e2e.ps1` → **E2E OK** con 3 cuentas recibidas, 9 movimientos en hub y la cuenta “Desde Android”; el hub sigue usando la base canónica y sin conflictos.
- **Capturas 1.0.0:** 01–04 de escritorio y la hoja de contacto/7 capturas Android de Robolectric se regeneraron con la build final; son las que se conservan. Las capturas de las rondas 0.1.0 y del emulador se retiraron del repositorio; las pruebas `adb` fueron de 0.1.0 y no se repitieron en 1.0.0.
- **Artefactos:** los tres binarios se retiraron y se sustituyeron por el build final consolidado que se detalla en la sección 11. La publicación en GitHub Releases se anota en [COTEJO.md](COTEJO.md).

Cobertura funcional nueva:

- **Categorías propias:** en Android el diálogo de movimiento incluye “Crear categoría” inline; al escribir un asunto y guardarlo, se añade al selector del mismo tipo. En escritorio se escribe el nombre en “Categoría”, se elige Gasto/Ingreso y se guarda: queda seleccionada y aparece la próxima vez. Los IDs son deterministas (`cat-custom-exp-…` / `cat-custom-inc-…`) y la categoría se sincroniza como entidad `category`.
- **Monedas:** Android ofrece chips rápidos (PEN, USD, EUR, COP, MXN, BRL, GBP) y “Otra moneda…”; escritorio tiene combo con esas monedas y “Otra”. Se puede escribir un código ISO de tres letras. Al cambiar de moneda se limpia la categoría si no es compatible. No se convierten importes; cada moneda conserva su saldo.
- **Diálogo de movimiento:** el título ahora es “Nuevo movimiento”, las categorías dependen de Gasto/Ingreso y la fecha/nota ya caben sin desbordar. Se corrigió el caso de cambiar de tipo conservando una categoría del tipo anterior.
- **Rendimiento:** en escritorio `load_data` lee cuentas una vez y reutiliza el vector para `net_worth_by_currency`; el resumen filtra presupuestos por mes en SQL y Android usa `PRAGMA busy_timeout=3000`. El APK baja de 19,1 MB a 18,4 MB por eliminar fuentes sin usar. No hay benchmark de rendimiento ni promesa de una mejora cuantitativa.
- **Versión:** Cargo workspace a 1.0.0, `APP_VERSION` derivado de Cargo en escritorio, Android `versionName=1.0.0` y `versionCode=10000`, manifiesto verificado con aapt.

## 11. Ronda 1.0.0: iconos, actualizador, apoyo y publicación

Validación al cierre (30 de diciembre de 2026):

- **Rust:** `cargo test --workspace --quiet` → **13/13** `soles-core` y **1/1** `soles-hub`; `cargo build --release --workspace --quiet` → `RUST_FINAL_OK`. El PE de escritorio es GUI (`Subsystem=2`, sin consola) y `FileVersionInfo` confirma `ProductName=SOLES`, `ProductVersion=1.0.0`, `CompanyName=eddydktslorp` con el Inti como icono extraíble; el hub conserva consola (`Subsystem=3`) porque es un servidor.
- **Android:** `testDebugUnitTest assembleDebug` → **BUILD SUCCESSFUL**. La suite vigente tiene 18 pruebas activas (3 modelos + 8 base de datos + 7 UI) y la E2E JVM requiere el hub. `aapt dump badging` del APK final: `package=app.soles.mobile`, `versionCode=10000`, `versionName=1.0.0`, `compileSdk=36`; el icono de aplicación se resuelve a `res/mipmap-anydpi-v26/ic_launcher.xml` (adaptativo).
- **Auditoría de la lista de 13 criterios:** `scan_project` dio PASS en los 12 controles locales (optimizado, depurado, privacidad, autoría, apoyo, licencia, diseño/Studio, recursos, imágenes, actualizador, marca app y voz propia), sin fallos. Release se verificó por API con tag `v1.0.0` y los tres binarios publicados; el estado y los hashes se registran en [COTEJO.md](COTEJO.md). La interfaz y la documentación no muestran ningún número de teléfono; el escáner de privacidad no encuentra datos de contacto.
- **Artefactos 1.0.0:** copiados a `artifacts/` y subidos a GitHub Releases. Tamaños y SHA-256 en la tabla siguiente.
- **Capturas:** las capturas de escritorio 01–04 se regeneraron con el binario 1.0.0 (incluyen icono en el binario y versión visible); las capturas de Android se regeneraron con Robolectric para la suite actual. Las tarjetas de apoyo están en Ajustes; en la captura fija de Android el título «Apoyar SOLES» queda al borde del viewport y el detalle continúa al hacer scroll.
- **Emulador real:** no se reinstaló en un AVD en esta ronda; la evidencia de funcionamiento en Android 10/14/17.2 y el flujo `adb` con hub es histórica (ronda 0.1.0). La versión 1.0.0 se validó con Rust, JVM/Robolectric y la comprobación de manifiesto del APK.

### Artefactos 1.0.0 (corte del 30 de diciembre; hashes vigentes en la sección 12)

| Archivo | Bytes | SHA-256 |
|---|---:|---|
| `artifacts/SOLES-1.0.0-android-debug.apk` | 19.091.546 | `326D560313B8279D5FC3C10F3C3DBCFB6082A0EC03B9099DCA3B28BAD2B1432F` |
| `artifacts/SOLES-1.0.0-windows-x64.exe` | 13.467.648 | `D9A12CA008F9D9F8006DBF58E775016123EF3C379F8260483B971E68B7BF7186` |
| `artifacts/soles-hub-1.0.0-windows-x64.exe` | 2.950.656 | `A4DB14C22C5899A57895F7F630C97E88A08C7C01C831E0E965E37F2DC39F6535` |

### Notas de implementación 1.0.0

- **Iconos:** `crates/soles-desktop/build.rs` usa `winresource` para incrustar `assets/soles_icon.ico` y metadatos PE; Android usa mipmap adaptativo para `ic_launcher` y `ic_launcher_round`. El icono de Android es el Inti sobre fondo turquesa; el escritorio lo muestra en el archivo, la ventana y el perfil visual de Ajustes.
- **Actualizador:** `self_update.rs` consulta `api.github.com/repos/eddydktslorp/SOLES/releases/latest`, acepta solo assets del repositorio oficial, descarga el EXE a temporal, comprueba tamaño mínimo, reemplaza el ejecutable en marcha con `self-replace` y lo reinicia. Android (`UpdateManager`) compara versiones semver y abre la descarga del APK en el navegador del sistema; no instala APK silenciosamente. Solo se consulta al pulsar «Buscar actualizaciones».
- **Apoyo:** Ko-fi (`https://ko-fi.com/eddydktslorp`) y QR recortado de la imagen aportada por el propietario (sin nombre, número ni textos externos). En Android, el botón **Abrir QR en Yape** comparte el PNG con Yape; si la app no acepta el intent de imagen, guarda el QR en la galería y abre Yape. En escritorio, el botón abre el PNG en el visor predeterminado. El QR se guarda en `brand/apoyo_qr.png` y en los dos assets de app.
- **Licencia:** PolyForm Noncommercial 1.0.0 con autoría en NOTICE y sin llamar «open source» a una licencia no aprobada por OSI.
- **Categorías y monedas:** la funcionalidad de 1.0.0 sigue vigente; los formularios conservan moneda ISO y alta de categoría propia. No hubo cambios funcionales en esta ronda.

## 12. Ronda de calidad (1 de enero de 2027, misma versión 1.0.0)

Validación al cierre de la revisión de los 22 criterios:

- **Rust:** `cargo +stable-x86_64-pc-windows-gnu test --workspace --quiet` → **15/15** `soles-core`, **4/4** `soles-hub` y **3/3** `soles-desktop`; `cargo build --release --workspace --quiet` termina sin errores.
- **Android:** `./gradlew.bat --no-daemon testDebugUnitTest assembleDebug --console=plain` → **BUILD SUCCESSFUL in 1m 30s**; **21** activas (3 modelos + 9 base de datos + 2 actualizador + 7 UI) y E2E omitida sin variables. La E2E con hub: **BUILD SUCCESSFUL in 57s**, `E2E OK · cuentas en hub: ['Efectivo', 'Cuenta principal', 'Ahorros', 'Desde Android'] · movimientos: 9`.
- **APK y metadatos:** `versionCode=10000`, `versionName=1.0.0`, `minSdk=26`, `targetSdk=36`; la versión y el código no cambian. El APK conserva el icono adaptativo.
- **Capturas:** las cuatro de escritorio (01–04) se generaron de nuevo desde el binario release en un directorio de datos relativo de pruebas; la de Ajustes incluye la tarjeta de apoyo con QR, «Abrir imagen del QR» y «Descargar QR». Las 7 capturas de Android y `contacto.png` se regeneraron con Robolectric; `06-apoyo.png` muestra la tarjeta de apoyo con «Abrir QR en Yape», «Descargar QR» y Ko-fi. Siguen sin repetirse en emulador real.
- **Auditoría:** el cotejo de esta revisión tiene 22 criterios; el resultado final se registra en [COTEJO.md](COTEJO.md).
- **Artefactos publicados:** mismos nombres y mismo release `v1.0.0`, con los tres binarios sustituidos y dos archivos nuevos de verificación (`updates.json` y `SHA256SUMS.txt`).

### Artefactos vigentes (1 de enero de 2027)

| Archivo | Bytes | SHA-256 |
|---|---:|---|
| `artifacts/SOLES-1.0.0-android-debug.apk` | 19.292.751 | `80F3F01522699F718BDFCC2E593754E4B326F7D7B7D2946BB5E3EE815524C605` |
| `artifacts/SOLES-1.0.0-windows-x64.exe` | 13.629.952 | `6AB2A85F52535229532CEF5497AD16E60DA23E6A4DEBAC6C43EC7AFCBA1383C4` |
| `artifacts/soles-hub-1.0.0-windows-x64.exe` | 2.977.792 | `C98946B71294A707CC8413F51E7607F7954C5AD05869AB7E3D15B80B048710CD` |

### Cambios verificados en la ronda de calidad

- **Hub y cliente:** `GET /api/changes?since=` autenticado, páginas de 200, `ETag` y `304`; Android conserva el `ETag` en meta y la tabla `incoming`; el esquema Rust sube a v3 con `sync_receipts`. La prueba Rust cubre 401, 200, 304, cambios nuevos y 400; la E2E recorre el flujo Android ↔ hub.
- **Resolución de conflictos:** el hub elige la versión más reciente por `updated_at`, desempata por `op_id`, sube la versión canónica y guarda un recibo en `sync_receipts`; los clientes aplican la versión devuelta. Las pruebas cubren ganador, perdedor, empate y reenvío idempotente; no existe una pantalla para recuperar la versión perdedora.
- **Actualizador:** `scripts/package-release.py` genera `updates.json` y `SHA256SUMS.txt` desde los binarios locales. Los dos actualizadores leen el manifiesto publicado, exigen URL del repositorio oficial y SHA-256 explícito; si falta el manifiesto, vuelven a consultar la API de Releases. Escritorio verifica el hash antes de reemplazar el EXE; Android verifica el APK descargado. Las pruebas nuevas son `updates_manifest_and_fallback_are_validated`, `wrong_sha_fails_before_replace` (escritorio) y dos pruebas de `UpdateManagerTest` (JVM).
- **Cambios entrantes:** Android distingue Guardar automático, Preguntar y Desactivar; con Preguntar, la cola `incoming` sobrevive a la sincronización, Guardar aplica y Descartar registra el `op_id` para que no vuelva. Desactivar no aplica ni mueve el cursor, pero el envío y el sondeo siguen: al reactivar, el hub reenvía lo pendiente. Las notificaciones requieren permiso.
- **Interfaz:** la pestaña Ajustes muestra un contador cuando hay cambios en espera. El inicio automático es opcional en escritorio (entrada `HKCU\...\Run` con `--start-minimized`); no hay equivalente Android.
- **Apoyo y licencia:** se añadió «Descargar QR» en ambas apps y el año de LICENSE/NOTICE/build.rs pasó a 2027. No cambió el número de versión ni el canal de actualización.

Las limitaciones que siguen vigentes se listan en [COTEJO.md](COTEJO.md) y [ARQUITECTURA.md](ARQUITECTURA.md); no se añadió TLS, cifrado local, emparejamiento con pase rotatorio ni recuperación visual de la versión que pierde un conflicto.

### Cierre de la revisión de criterios: respaldo y CORS (misma versión 1.0.0)

- **Respaldo:** `Store::import_backup_json` valida esquema, IDs, monedas, fechas y referencias antes de abrir la transacción; reemplaza todas las tablas de datos, limpia `outbox` y `sync_receipts`, reinicia `last_sync_seq` a 0 y conserva `device_id`. En escritorio, **Restaurar respaldo…** pide la ruta del JSON, guarda `soles-antes-de-restaurar-<fecha>.json` en la carpeta `exportaciones/` y, si el respaldo falla, mantiene los datos actuales. La restauración no toca el host, el puerto ni el token del hub y no sube automáticamente los datos restaurados al hub. Android no incorpora esta importación.
- **Hub:** `handle_request` devuelve `403 origen_no_permitido` cuando existe cualquier cabecera `Origin` (las apps nativas no la envían). La prueba `browser_origin_requests_are_rejected` cubre `GET /api/ping` y `POST /api/sync`; una petición sin `Origin` sigue recibiendo `200`.
- **Pruebas:** la nueva prueba `backup_import_replaces_data_atomically_and_keeps_local_identity` verifica el reemplazo completo, la conservación del dispositivo local, el cursor en cero, la cola vacía y el rechazo atómico de un respaldo con una cuenta inexistente. Resultado final: **15/15** core, **4/4** hub, **3/3** escritorio y **21/21** pruebas activas de Android (la E2E opcional se ejecuta aparte con el hub real).
