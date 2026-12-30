# Cambios de SOLES

El formato sigue [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/). El proyecto usa versiones semánticas.

## [1.0.0] — 2026-12-30

Primera versión estable del proyecto local y sin anuncios.

### Añadido

- **Categorías propias** en Android y escritorio, con alta en línea desde el formulario de movimiento (“Otra categoría”→“Crear y usar”). Aparecen en la lista de categorías y se sincronizan como entidad `category`; el ID determinista evita duplicados entre dispositivos.
- **Selección de moneda** en los formularios de cuenta, presupuesto y movimiento: monedas frecuentes (PEN, USD, EUR, COP, MXN, BRL, GBP) o un código ISO 4217 de tres letras escrito a mano.
- En movimientos, la moneda filtra las cuentas compatibles; una transferencia exige origen y destino con la misma moneda. Cambiar de tipo actualiza las categorías y limpia una categoría propia a medio crear.
- Enlace “Buscar actualizaciones en GitHub” en Ajustes de Android y escritorio, apuntando a la página de releases.
- Metadatos del proyecto: `PRIVACY.md`, `AUTHORS.md`, `SUPPORT.md`, este changelog y `docs/COTEJO.md`.
- Pruebas nuevas de categorías (Rust, base de datos Android y UI) y de borrado/categorías en la interfaz.

### Cambiado

- Versión del workspace Rust, binarios, Android `versionName=1.0.0` y `versionCode=10000`.
- Los paquetes release de Windows se optimizan con `opt-level=3` y los recursos de fuentes usados incluyen solo los pesos necesarios.
- Android lee las consultas de solo lectura en `readableDatabase`, reutiliza las cuentas ya cargadas para calcular el patrimonio por moneda y filtra el mes de los presupuestos en SQL.
- SQLite en Rust añade `busy_timeout=5000`.
- Capturas y hoja de contacto actualizadas con la interfaz de Inicio que incluye la acción de borrar cuenta.

### Corregido

- El cambio de tipo de movimiento en escritorio podía conservar una categoría del tipo anterior; ahora se ajusta la selección.
- La categoría y la cuenta de un formulario se validan contra el tipo y la moneda elegidos.
- Los textos de versión y la seguridad local dejan de presentar 1.0.0 como alpha.

### Mantenido

- Todo gratis, sin anuncios, suscripciones ni funciones bloqueadas.
- Datos locales; sin TLS/QR ni cifrado de base todavía. HTTP + token solo en red local de confianza.

## [0.1.0] — 2026-12-30

- Aplicación de escritorio en Rust/egui, hub local en Rust y app Android Kotlin/Compose.
- Cuentas, gastos, ingresos, transferencias, presupuestos, CSV, respaldo JSON de escritorio, hub con token y sincronización versionada por outbox.
- Rediseño visual “Noche serrana” y logo del Inti con gafas.
- Entorno de pruebas, APK y binarios Windows iniciales.

[1.0.0]: https://github.com/eddydktslorp/SOLES/releases/tag/v1.0.0
[0.1.0]: https://github.com/eddydktslorp/SOLES/releases/tag/v0.1.0
