# SOLES

**Tu dinero, sin vueltas.**

Aplicación de finanzas personales **open source, local-first y multidispositivo**. El escritorio y el hub están escritos en **Rust**; Android en **Kotlin + Jetpack Compose**. Todo lo que existe y todo lo que se lance es gratis: sin anuncios, sin suscripción, sin exportación de pago y sin funciones bloqueadas.

> **Estado:** versión estable `1.0.0`. El libro, los presupuestos, la exportación y la sincronización por hub funcionan sin conexión y están cubiertos por pruebas. Sigue siendo una app de finanzas personales, no un banco: revisa los límites de seguridad al final.
>
> **Identidad:** el Inti inca con gafas de sol es el logo y el acento de color. La interfaz actual es **Noche serrana**: fondo azul tinta, superficies agrupadas, texto marfil y un único acento lima. La ilustración y el wordmark son propios; paleta, tipografías y reglas de uso están en [brand/identidad.md](brand/identidad.md).

![Pantallas de SOLES](docs/capturas/android/contacto.png)

## Lo que ya funciona

| Área | Escritorio (Rust/egui) | Android (Kotlin/Compose) |
|---|---|---|
| Cuentas: efectivo, banco, tarjeta y ahorros | Alta y eliminación con confirmación | Alta y eliminación con confirmación |
| Registro de gastos, ingresos y transferencias | Formulario con cuenta y categoría preseleccionadas | Formulario completo, teclado decimal y offline |
| Categorías | 9 base + categorías propias con alta en línea; se sincronizan | Igual |
| Multi-moneda | PEN, USD, EUR, otras frecuentes o código ISO propio; saldos separados sin conversión | Igual |
| Saldos y flujo mensual | Derivados de los movimientos | Derivados de los movimientos |
| Presupuesto mensual por categoría y moneda | Alta y progreso | Alta y progreso |
| Búsqueda y filtros | En Movimientos | En Movimientos |
| Exportación CSV completa | Sí | Sí, con selector para compartir |
| Respaldo JSON completo | Sí | Planificado para v0.2 |
| Outbox y versionado de cambios | Sí | Sí |
| Hub local / sincronización | Iniciar y detener hub desde Ajustes | Dirección + token + “Guardar y sincronizar” |
| Datos de ejemplo | Opcional, desde la UI o `SOLES_DEMO=1` | Opcional, desde la pantalla vacía o Ajustes |

La tabla completa —incluido lo que **todavía no** está— está en [docs/FUNCIONALIDADES.md](docs/FUNCIONALIDADES.md).

**Eliminar una cuenta** se hace desde Inicio, con confirmación y aviso del número de movimientos que se retirarán. La cuenta no se destruye en la base: recibe una lápida versionada junto con sus movimientos activos (también las transferencias, que desaparecen de las dos cuentas implicadas). Si no hay red, la operación queda en el outbox; al sincronizar, el hub aplica la misma cascada y los demás dispositivos convergen sin duplicados.

**Versión 1.0.0:** podrás elegir moneda al crear cuentas, movimientos y presupuestos (incluido un código ISO propio), y crear una categoría desde el propio formulario del movimiento. Las categorías personalizadas tienen un ID estable y viajan por el mismo protocolo de operaciones; aparecen en los demás dispositivos tras sincronizar. La lista de cambios está en [CHANGELOG.md](CHANGELOG.md) y el cotejo de calidad en [docs/COTEJO.md](docs/COTEJO.md).

## Capturas

| Android | Escritorio |
|---|---|
| ![Inicio Android](docs/capturas/android/01-inicio.png) | ![Inicio escritorio](docs/capturas/desktop/01-inicio.png) |
| ![Ajustes Android](docs/capturas/android/04-ajustes.png) | ![Ajustes escritorio](docs/capturas/desktop/04-ajustes.png) |

Las capturas de Android se generan desde la interfaz Compose real con Robolectric; las de escritorio, desde el binario eframe real mediante su modo de captura. También hay capturas tomadas con `adb` en Android 14 real en [capturas/android-emulador](docs/capturas/android-emulador). Hay más evidencia en [docs/PRUEBAS.md](docs/PRUEBAS.md): primeras pantallas, formulario, [aviso de ruta de datos](docs/capturas/desktop/07-aviso-ruta.png) y la [primera ejecución del ejecutable release](docs/capturas/desktop/06-primera-vez.png).

## Arquitectura en una frase

**Rust** implementa el libro contable, SQLite, la exportación y el hub; **Kotlin** implementa la app Android y su propia base SQLite; ambos hablan el mismo protocolo de operaciones versionadas. La sincronización no depende de la nube ni de los bancos: el hub es un proceso local en tu laptop.

```text
SOLES/
├── Cargo.toml                         workspace Rust
├── crates/
│   ├── soles-core/                    libro, SQLite, presupuestos, CSV/JSON, sync
│   ├── soles-hub/                     servidor HTTP local + CLI + pruebas de API
│   └── soles-desktop/                 app nativa eframe (Rust)
├── android/                           app Kotlin + Jetpack Compose + SQLite
├── docs/                              arquitectura, funciones, sync, pruebas, capturas
├── scripts/                           arranque, compilación y prueba E2E
├── research/estudio_inicial_2026-12-30/  estudio que originó el proyecto
├── brand/                             sol, icono y wordmark de SOLES
└── artifacts/                         APK, escritorio y hub compilados
```

Lee [docs/ARQUITECTURA.md](docs/ARQUITECTURA.md) para las decisiones y [docs/PROTOCOLO_SYNC.md](docs/PROTOCOLO_SYNC.md) para el contrato exacto.

## Compilar y probar

Requisitos: Rust estable (se usó 1.101), JDK 21, Android SDK 36 y Gradle wrapper incluido. En esta máquina Windows se usó el toolchain **GNU de Rust** porque `cl.exe` de MSVC falló compilando el SQLite embebido:

```powershell
$env:PATH = "C:\Users\User\.cargo\bin;$env:PATH"
$env:TEMP = "$PWD\target"; $env:TMP = "$PWD\target"; $env:TMPDIR = "$PWD\target"

# Núcleo, hub y escritorio
cargo +stable-x86_64-pc-windows-gnu test --workspace
cargo +stable-x86_64-pc-windows-gnu run -p soles-desktop
```

Hay un `.cargo/config.toml` que mantiene los temporales del compilador C dentro de `target/`; si el entorno ignora esa configuración, exporta `TEMP/TMP/TMPDIR` como arriba.

### Android

```powershell
$env:JAVA_HOME = "C:\Users\User\.gradle\jdks\eclipse_adoptium-21-amd64-windows.2"
$env:ANDROID_HOME = "$env:LOCALAPPDATA\Android\Sdk"
cd android
.\gradlew.bat testDebugUnitTest assembleDebug
```

APK resultante: `android/app/build/outputs/apk/debug/app-debug.apk`.

### Hub local

```powershell
cargo +stable-x86_64-pc-windows-gnu run -p soles-hub -- `
  --db "$env:USERPROFILE\Documents\SOLES\datos\soles.sqlite" --host 0.0.0.0 --port 8787 --token "mi-token-largo"
```

En el emulador Android usa `http://10.0.2.2:8787`; en un teléfono físico, la IP Wi-Fi del PC. También puedes encender y apagar el hub desde **Ajustes → Hub local** en escritorio. El escritorio guarda por defecto en `Documents\SOLES\datos\soles.sqlite` (la ruta exacta se ve en **Ajustes → Carpeta de datos**); si falla, prueba otras carpetas y avisa en la interfaz.

### Prueba de interoperabilidad Android ↔ hub Rust

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\scripts\run-e2e.ps1
```

El script crea una base con datos de ejemplo, levanta el hub Rust, ejecuta `SyncClientE2ETest` contra el hub real y comprueba que una cuenta creada desde Android llega a la base canónica. El resultado del último corte está en [docs/PRUEBAS.md](docs/PRUEBAS.md).

Si PowerShell bloquea la ejecución de scripts locales, usa `powershell.exe -NoProfile -ExecutionPolicy Bypass -File …` (el comando anterior ya lo hace) o ejecuta los pasos manualmente.

**Verificado además en emuladores reales:** `Medium_Phone_2` (Android 14) con WHPX, APK instalado, pull de 14 cambios del hub, alta offline de S/ 24,90, push de ese gasto y lectura del resultado desde escritorio: 3 cuentas, 9 movimientos y saldo S/ 3.818,10. También se instaló y abrió el APK en `Medium_Phone` (Android 10) y `Medium_Phone_3` (Android 17.2). Los detalles y capturas están en [docs/PRUEBAS.md](docs/PRUEBAS.md) y en `docs/capturas/android-emulador/`.

Las rondas de borrado de cuentas y de 1.0.0 se validaron con Rust, JVM/Robolectric y la E2E JVM contra el hub real; no se repitió la instalación en un AVD. El alcance exacto está en [docs/PRUEBAS.md](docs/PRUEBAS.md).

## Artefactos listos para probar

- [APK debug para Android 1.0.0](artifacts/SOLES-1.0.0-android-debug.apk) — `minSdk 26`; compilado y probado con JVM/Robolectric. La prueba en emuladores reales (Android 10, 14 y 17.2) corresponde a la ronda 0.1.0.
- [Escritorio Windows x64 1.0.0](artifacts/SOLES-1.0.0-windows-x64.exe) — ejecutable release con SQLite, fuentes e ilustraciones embebidas, icono propio y sin ventana de consola.
- [Hub local Windows x64 1.0.0](artifacts/soles-hub-1.0.0-windows-x64.exe) — servidor para sincronizar.

En [GitHub Releases](https://github.com/eddydktslorp/SOLES/releases) están estos mismos archivos con sus hashes. El APK es una build debug firmada con clave de desarrollo. El hub debe usarse solo en una red local de confianza mientras no exista TLS.

## Todo gratis, de verdad

No hay `premium`, `pro`, compras integradas ni anuncios. **Cada función que exista será gratis para todos**; el proyecto se sostiene con donaciones o servicios opcionales que no bloquean el núcleo. La regla de financiación está en [docs/FUNCIONALIDADES.md](docs/FUNCIONALIDADES.md).

## Seguridad y límites de esta versión 1.0.0

- La app local funciona sin red y sin cuentas. En Android solo se pide `INTERNET` para el hub; la exportación CSV usa el selector del sistema.
- La sincronización es HTTP + token en la red local. El build debug permite tráfico HTTP para el emulador; el build release no. **Todavía no hay TLS con huella fijada, QR ni cifrado de base local**: están especificados para próximas versiones en [docs/ARQUITECTURA.md](docs/ARQUITECTURA.md). No expongas el hub a Internet.
- Las transferencias solo se permiten entre cuentas de **la misma moneda**; no se hacen conversiones implícitas ni se ha añadido una UI de tipo de cambio.
- Los conflictos de sincronización se detectan y no se pisan, pero la pantalla para resolverlos está pendiente. La app informa cuántos conflictos hay.
- El APK está firmado con clave debug. Para distribución se necesita un build release firmado.
- La licencia es **AGPL-3.0-or-later** ([LICENSE](LICENSE)). La marca y el nombre no se ceden automáticamente con el código.

## Documentación

- [Funcionalidades y flujos](docs/FUNCIONALIDADES.md)
- [Arquitectura, datos, seguridad y eficiencia](docs/ARQUITECTURA.md)
- [Protocolo de sincronización](docs/PROTOCOLO_SYNC.md)
- [Pruebas y resultados](docs/PRUEBAS.md)
- [Decisiones de ingeniería](docs/DECISIONES.md)
- [Cotejo de calidad 1.0.0](docs/COTEJO.md)
- [Resumen del estudio de oportunidad](docs/INVESTIGACION_A_SOLES.md)
- [Identidad de marca](brand/identidad.md)

## Licencia

Código: **GNU Affero General Public License v3.0 or later**. Puedes usar, estudiar, modificar y redistribuir el proyecto; si publicas una versión modificada —también como servicio de red— debes ofrecer el código correspondiente. Las contribuciones se reciben con DCO (`Signed-off-by`). Consulta [LICENSE](LICENSE).
