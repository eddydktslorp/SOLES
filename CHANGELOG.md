# Cambios de SOLES

El formato sigue [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/). El proyecto usa versiones semánticas.

## [1.0.0] — 2026-12-30

Primera versión estable. Escritorio Windows, app Android y hub local; todo gratis, sin anuncios.

### Añadido

- **Icono propio en ambas builds**: el APK usa un icono adaptativo con el Inti y el ejecutable de Windows lo lleva incrustado como icono de archivo y de ventana.
- **Actualizador desde Ajustes**: Android consulta GitHub Releases y abre la descarga del APK; escritorio consulta la última release y puede descargar el `.exe`, reemplazarse y reiniciarse.
- **Tema Studio** como nombre y punto de entrada del tema visual oscuro, compartido por Android y escritorio.
- **Apoyo económico opcional**: enlace a Ko-fi y tarjeta con el QR de Yape recortado, sin nombre ni textos externos. En Android, el botón **Abrir QR en Yape** comparte la imagen con Yape y, si esa versión no la recibe, la guarda en la galería y abre Yape para elegirla. En escritorio, el botón abre el PNG en el visor predeterminado. La interfaz y la documentación no muestran ningún número de teléfono.
- **Categorías propias** en Android y escritorio, con alta en línea desde el formulario de movimiento (“Otra categoría”→“Crear y usar”). Aparecen en la lista de categorías y se sincronizan como entidad `category`; el ID determinista evita duplicados entre dispositivos.
- **Selección de moneda** en los formularios de cuenta, presupuesto y movimiento: monedas frecuentes (PEN, USD, EUR, COP, MXN, BRL, GBP) o un código ISO 4217 de tres letras escrito a mano.
- En movimientos, la moneda filtra las cuentas compatibles; una transferencia exige origen y destino con la misma moneda. Cambiar de tipo actualiza las categorías y limpia una categoría propia a medio crear.
- Enlace “Buscar actualizaciones en GitHub” en Ajustes de Android y escritorio, apuntando a la página de releases.
- Metadatos del proyecto: `PRIVACY.md`, `AUTHORS.md`, `SUPPORT.md`, este changelog y `docs/COTEJO.md`.
- Pruebas nuevas de categorías (Rust, base de datos Android y UI) y de borrado/categorías en la interfaz.

### Cambiado

- Licencia a **PolyForm Noncommercial 1.0.0**, con atribución de autoría en NOTICE.
- Versión del workspace Rust, binarios y Android `versionName=1.0.0`, `versionCode=10000`.
- Los paquetes release de Windows se optimizan con `opt-level=3` y los recursos de fuentes usados incluyen solo los pesos necesarios.
- Android lee las consultas de solo lectura en `readableDatabase`, reutiliza las cuentas ya cargadas para calcular el patrimonio por moneda y filtra el mes de los presupuestos en SQL.
- SQLite en Rust añade `busy_timeout=5000`.
- Capturas y hoja de contacto actualizadas con la interfaz de Inicio que incluye la acción de borrar cuenta.

### Corregido

- El cambio de tipo de movimiento en escritorio podía conservar una categoría del tipo anterior; ahora se ajusta la selección.
- La categoría y la cuenta de un formulario se validan contra el tipo y la moneda elegidos.
- Los textos de versión y la seguridad local dejan de presentar la aplicación como alpha.

### Mantenido

- Todo gratis, sin anuncios, suscripciones ni funciones bloqueadas.
- Datos locales; sin TLS/QR ni cifrado de base todavía. HTTP + token solo en red local de confianza.

### Ronda de calidad (2027-01-01, misma versión y mismo release)

- **Hub y Android:** nuevo `GET /api/changes?since=` con token, ETag, `If-None-Match` y respuesta `304`; Android hace el POST de su cola y descarga las páginas con GET condicional. La base Android pasa a la versión 3: tabla `incoming` y meta `changes_etag`, con migración desde v2.
- **Cambios entrantes:** en Ajustes de Android se elige Guardar automático, Preguntar o Desactivar. «Preguntar» guarda los cambios en `incoming` con Guardar/Descartar por cambio y un contador en la pestaña Ajustes; Descartar deja el `op_id` aplicado para que no vuelva a llegar. «Desactivar» no aplica ni mueve el cursor, pero el envío y el sondeo siguen; al reactivar llegan los cambios pendientes. Las notificaciones del sistema son opcionales y solo se muestran con permiso.
- **Apoyo:** botón **Descargar QR** en ambas apps (Android lo guarda en `Pictures/SOLES` vía MediaStore; escritorio en `Pictures\SOLES`). En escritorio, Ajustes añade el inicio automático opcional en Windows (`HKCU\Run` con `--start-minimized`); Android no tiene inicio automático.
- **Licencia y metadatos:** el año de copyright de LICENSE, NOTICE y el recurso de versión de Windows pasa a 2027; los textos de atribución se conservan.
- **Pruebas:** 13 de núcleo + 1 de hub + 2 de escritorio; Android 19 activas (3 modelos + 9 base de datos + 7 UI), E2E opcional y capturas actualizadas. Se añadió la prueba Rust de ETag/304, pruebas Android de la cola entrante y de la pantalla de apoyo.

## [0.1.0] — 2026-12-30

- Aplicación de escritorio en Rust/egui, hub local en Rust y app Android Kotlin/Compose.
- Cuentas, gastos, ingresos, transferencias, presupuestos, CSV, respaldo JSON de escritorio, hub con token y sincronización versionada por outbox.
- Rediseño visual oscuro y logo del Inti con gafas.
- Entorno de pruebas, APK y binarios Windows iniciales.

[1.0.0]: https://github.com/eddydktslorp/SOLES/releases/tag/v1.0.0
[0.1.0]: https://github.com/eddydktslorp/SOLES/releases/tag/v0.1.0
