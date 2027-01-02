# SOLES

SOLES sirve para anotar gastos, ingresos y presupuestos personales en varias monedas sin conexión. Tiene app Android, escritorio Windows y un hub local que sincroniza ambos por la red de casa.

## Qué hace

- Cuentas de efectivo, banco, tarjeta y ahorros, con alta y borrado desde Inicio. Borrar una cuenta retira también sus movimientos activos; la eliminación viaja a los demás dispositivos.
- Gastos, ingresos y transferencias entre cuentas de la misma moneda. Los saldos se calculan desde los movimientos; no hay saldo editado aparte.
- Presupuesto mensual por categoría y moneda. Hay nueve categorías base y puedes crear propias desde el formulario de movimiento. Las propias se sincronizan con un ID estable.
- Monedas: PEN, USD, EUR, COP, MXN, BRL, GBP o un código ISO de tres letras. Los totales se muestran por moneda, sin suma forzada.
- Exportación CSV en ambas apps y respaldo JSON en escritorio. En **Ajustes → Restaurar respaldo…** puedes recuperar un JSON: se valida, se guarda antes una copia de lo actual y se reemplazan los datos locales sin cambiar el token del hub ni la identidad del dispositivo. La interfaz usa el tema oscuro **Studio**; la ilustración del Inti fue dibujada para SOLES.
- Sincronización con el hub local. Android envía su cola y descarga por `GET /api/changes` con ETag (`304` si nada cambió). El hub resuelve escrituras concurrentes por última escritura según `updated_at`, con empate estable por `op_id`, y responde con la versión canónica. El hub rechaza con `403` las peticiones que traen cabecera `Origin`; las apps nativas no la envían. En **Ajustes → Cambios entrantes** puedes guardar automáticamente, preguntar antes de aplicar cada lote o desactivar la recepción; con «Preguntar», cada cambio queda en una cola local con **Guardar** o **Descartar**. El escritorio solo tiene envío/recepción automática y refresco local; no tiene interruptor de política. El inicio automático es opcional y solo está en Windows.

La lista completa, con lo que falta, está en [docs/FUNCIONALIDADES.md](docs/FUNCIONALIDADES.md).

## Inicio rápido

En Windows x64 puedes abrir el ejecutable incluido:

```powershell
git clone https://github.com/eddydktslorp/SOLES.git
cd SOLES
.\artifacts\SOLES-1.0.0-windows-x64.exe
```

En Android descarga [SOLES-1.0.0-android-debug.apk](https://github.com/eddydktslorp/SOLES/releases/download/v1.0.0/SOLES-1.0.0-android-debug.apk), actívalo con `minSdk 26` (Android 8.0 o superior) y ábrelo. En la pantalla vacía elige **Crear cuenta** o **Probar con datos de ejemplo**. El APK está firmado con clave de desarrollo, no con una clave de tienda.

Para sincronizar, este comando inicia el hub y lo deja escuchando en el puerto 8787:

```powershell
.\artifacts\soles-hub-1.0.0-windows-x64.exe --db "$env:USERPROFILE\Documents\SOLES\datos\soles.sqlite" --host 0.0.0.0 --port 8787 --token "un-token-largo"
```

En el emulador Android usa `http://10.0.2.2:8787`; en un teléfono físico, la IP Wi-Fi del PC. Pega el mismo token en **Ajustes → Hub local**. El escritorio puede encender y apagar el hub desde esa misma pantalla.

## Requisitos

- Windows 10/11 x64 para el escritorio y el hub. El APK necesita Android 8.0 (API 26) o superior.
- Para compilar: Rust estable con toolchain GNU, JDK 21, Android SDK 36 y Gradle wrapper incluido.
- Para sincronizar: PC y teléfono en la misma red local. El hub usa HTTP y token; no hay nube ni conexión bancaria.

## Compilar y probar

Requisitos: Rust estable, JDK 21, Android SDK 36 y Gradle wrapper incluido. En este Windows se usó el toolchain GNU de Rust (1.101) porque `cl.exe` de MSVC falló al compilar el SQLite embebido.

```powershell
$env:PATH = "$HOME\.cargo\bin;$env:PATH"
$env:TEMP = "$PWD\target"; $env:TMP = "$PWD\target"; $env:TMPDIR = "$PWD\target"

cargo +stable-x86_64-pc-windows-gnu test --workspace
cargo +stable-x86_64-pc-windows-gnu build --release --workspace
cargo +stable-x86_64-pc-windows-gnu run -p soles-desktop
```

El `.cargo/config.toml` mantiene los temporales del compilador C dentro de `target/`; si el entorno lo ignora, exporta `TEMP/TMP/TMPDIR` como arriba.

### Android

```powershell
$env:JAVA_HOME = "$HOME\.gradle\jdks\eclipse_adoptium-21-amd64-windows.2"
$env:ANDROID_HOME = "$env:LOCALAPPDATA\Android\Sdk"
cd android
.\gradlew.bat testDebugUnitTest assembleDebug
```

El APK resultante queda en `android/app/build/outputs/apk/debug/app-debug.apk`.

### Hub y sincronización

```powershell
cargo +stable-x86_64-pc-windows-gnu run -p soles-hub -- `
  --db "$env:USERPROFILE\Documents\SOLES\datos\soles.sqlite" --host 0.0.0.0 --port 8787 --token "mi-token-largo"
```

Esa base se crea al abrir el escritorio por primera vez; la ruta exacta aparece en **Ajustes → Carpeta de datos**. Si no se puede escribir en la carpeta elegida, la app prueba otras y lo muestra en pantalla.

### Prueba de interoperabilidad Android ↔ hub Rust

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\scripts\run-e2e.ps1
```

El script crea una base con datos de ejemplo, levanta el hub Rust, ejecuta `SyncClientE2ETest` contra el hub real y comprueba que una cuenta creada desde Android llega a la base canónica. El resultado del último corte está en [docs/PRUEBAS.md](docs/PRUEBAS.md).

## Capturas y artefactos

| Android | Escritorio |
|---|---|
| ![Inicio Android](docs/capturas/android/01-inicio.png) | ![Inicio escritorio](docs/capturas/desktop/01-inicio.png) |
| ![Ajustes Android](docs/capturas/android/04-ajustes.png) | ![Ajustes escritorio](docs/capturas/desktop/04-ajustes.png) |

Las capturas de Android se generan desde la interfaz Compose real con Robolectric; las de escritorio, desde el binario eframe real con su modo de captura. La [hoja de contacto Android](docs/capturas/android/contacto.png) reúne las siete pantallas actuales. Las capturas de emulador y el flujo `adb` fueron de la ronda 0.1.0 y no se conservan en el repositorio.

En [GitHub Releases](https://github.com/eddydktslorp/SOLES/releases) están los binarios, `updates.json`, `SHA256SUMS.txt` y sus hashes. Los archivos locales son [APK 1.0.0](artifacts/SOLES-1.0.0-android-debug.apk), [escritorio Windows x64 1.0.0](artifacts/SOLES-1.0.0-windows-x64.exe) y [hub local 1.0.0](artifacts/soles-hub-1.0.0-windows-x64.exe).

## Cuándo no usarlo

- No se conecta a bancos ni tarjetas, y no sirve para contabilidad formal ni para presentar impuestos.
- No convierte divisas: dos cuentas de monedas distintas no pueden ser origen y destino de una transferencia. Tampoco hay cotización automática.
- No hay cifrado de la base local ni TLS en el hub. La sincronización usa HTTP y un token; sirve para una red local de confianza. No publiques el puerto 8787 en Internet.
- Todavía no hay app iOS ni web, ni varios usuarios con permisos. Si dos dispositivos editan lo mismo, el hub conserva la escritura más reciente y descarta la anterior; no hay pantalla para recuperar esa versión ni para elegir manualmente.
- El respaldo JSON está solo en escritorio: incluye restauración manual desde Ajustes, que reemplaza los datos locales. En Android se exporta CSV, pero no hay restauración JSON ni sincronización automática de datos restaurados.
- En Windows el inicio automático es una entrada del usuario en el registro (`HKCU\...\Run`) con `--start-minimized`; no hay servicio en segundo plano. Android no se inicia solo.

## Estado de la versión 1.0.0

La ronda 1.0.0 añadió el icono del Inti en el APK y en el EXE, la comprobación de **GitHub Releases** desde Ajustes. El actualizador integrado lee `updates.json` del release oficial y verifica el SHA-256 en `SHA256SUMS.txt` antes de ofrecer o aplicar la actualización; si faltan los metadatos, vuelve a consultar la API de GitHub. En Android abre el APK oficial en el navegador; en escritorio descarga el EXE, comprueba su hash, lo sustituye y se reinicia. La licencia es **PolyForm Noncommercial 1.0.0**. La revisión de calidad del 1 de enero de 2027 mantuvo la misma versión y el mismo release: añadió la descarga condicional del hub, la política de cambios entrantes, el inicio automático opcional de Windows, la descarga del QR, el actualizador con verificación de integridad, la resolución LWW determinista del hub, la restauración de respaldos JSON y el rechazo de peticiones con `Origin`, con pruebas para esas piezas.

En esta ronda no se repitió el flujo real en un emulador. La validación fue Rust (15 pruebas de núcleo, 4 del hub y 3 de escritorio), JVM/Robolectric (21 pruebas activas) y la E2E opcional contra el hub real, además de builds reales y comprobación de los metadatos e iconos del APK/EXE. El detalle y los hashes están en [docs/PRUEBAS.md](docs/PRUEBAS.md); el cotejo de los 22 criterios, en [docs/COTEJO.md](docs/COTEJO.md). Los cambios de cada versión están en [CHANGELOG.md](CHANGELOG.md).

## Cómo está hecho

Rust implementa el libro, SQLite, los presupuestos, la exportación y el hub. Android tiene su propia base SQLite y reproduce las mismas reglas. Los dos hablan un protocolo de operaciones versionadas; no hay servidor en la nube ni dependencia de los bancos.

```text
SOLES/
├── Cargo.toml                         workspace Rust
├── crates/
│   ├── soles-core/                    libro, SQLite, presupuestos, CSV/JSON, sync
│   ├── soles-hub/                     servidor HTTP local, CLI y pruebas de API
│   └── soles-desktop/                 app nativa eframe (Rust)
├── android/                           app Kotlin + Jetpack Compose + SQLite
├── docs/                              arquitectura, funciones, sync, pruebas, capturas
├── scripts/                           arranque, compilación y prueba E2E
├── brand/                             Inti, icono, wordmark y QR de apoyo
└── artifacts/                         APK, escritorio y hub compilados
```

## Seguridad y licencia

- La app funciona sin red y sin cuentas. En Android el permiso `INTERNET` se usa para el hub; el CSV usa el selector del sistema.
- El hub escucha con HTTP y token, y rechaza peticiones con cabecera `Origin`. No lo expongas a Internet hasta que exista TLS en una versión futura. El build debug de Android permite HTTP para el emulador; el release no.
- El código está bajo **PolyForm Noncommercial 1.0.0** ([LICENSE](LICENSE)), con autoría en [NOTICE](NOTICE). Permite usar y modificar el proyecto con fines no comerciales; no es una licencia aprobada por OSI. Las fuentes incluidas conservan sus licencias OFL.
- Las contribuciones se reciben con DCO (`Signed-off-by`). El nombre e identidad de SOLES no se ceden automáticamente con el código.

## Documentación

- [Funcionalidades y flujos](docs/FUNCIONALIDADES.md)
- [Arquitectura, datos y seguridad](docs/ARQUITECTURA.md)
- [Protocolo de sincronización](docs/PROTOCOLO_SYNC.md)
- [Pruebas y resultados](docs/PRUEBAS.md)
- [Decisiones de ingeniería](docs/DECISIONES.md)
- [Cotejo de calidad 1.0.0](docs/COTEJO.md)
- [Resumen del estudio de oportunidad](docs/INVESTIGACION_A_SOLES.md)
- [Identidad de marca](brand/identidad.md)

## Apoyo

Este proyecto es libre y no comercial. Si te sirve, puedes apoyar su desarrollo en [Ko-fi](https://ko-fi.com/eddydktslorp) o con [Yape (QR)](brand/apoyo_qr.png).

<a href="brand/apoyo_qr.png">
  <img src="brand/apoyo_qr.png" alt="QR de apoyo de eddydktslorp (Yape)" width="180">
</a>

[Apoyo y soporte](SUPPORT.md)
