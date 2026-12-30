# Cotejo de calidad de SOLES 1.0.0

**Fecha:** 30 de diciembre de 2026  
**Alcance:** escritorio Windows (Rust/egui), hub local (Rust) y app Android (Kotlin/Compose).  
**Referencia:** lista de 13 criterios aportada por el propietario, contrastada con el código, las pruebas y los artefactos de esta versión.

| Criterio | Estado | Evidencia y límite |
|---|---|---|
| Optimizado | Cumple | `load_data` reutiliza las cuentas para el saldo; presupuestos se filtran por mes en SQL; SQLite usa `busy_timeout`; Android usa consultas de solo lectura donde aplica y se quitaron fuentes sin uso. No hay benchmark reproducible; no se promete una mejora porcentual. |
| Depurado | Cumple | `cargo test --workspace`: 13/13 `soles-core` y 1/1 `soles-hub`. Android: 18/18 pruebas activas con JVM/Robolectric; `assembleDebug` OK. `run-e2e.ps1` pasó contra el hub real. Evidencia en [PRUEBAS.md](PRUEBAS.md). |
| Privacidad | Cumple | Sin cuentas, telemetría, publicidad ni rastreadores. No hay rutas personales, correos, teléfonos, tokens ni secretos en el texto versionado (escáner en PASS). La interfaz y la documentación no muestran ningún número de teléfono; el apoyo por transferencia se ofrece solo mediante el QR. La sincronización sigue siendo HTTP + token en red local sin TLS; está documentado en [PRIVACY.md](../PRIVACY.md). El actualizador solo consulta GitHub al pulsar el botón. |
| Autoría | Cumple | README, LICENSE, NOTICE, `authors` en Cargo y los créditos de build reconocen a `eddydktslorp`; [AUTHORS.md](../AUTHORS.md) mantiene el historial y el DCO. Las fuentes de terceros conservan su licencia OFL. |
| Apoyo | Cumple | Ajustes de Android y escritorio muestran el QR de apoyo aportado por el propietario (recortado para dejar solo el QR) y el enlace a Ko-fi. En Android, el botón **Abrir QR en Yape** intenta compartir la imagen con Yape y, como alternativa, la guarda en la galería y abre la app; en escritorio abre el PNG en el visor del sistema. [SUPPORT.md](../SUPPORT.md) explica los canales y que el apoyo es voluntario. |
| Licencia | Cumple | PolyForm Noncommercial 1.0.0 en [LICENSE](../LICENSE) y atribución en [NOTICE](../NOTICE). Se corrigió la documentación para no llamarla AGPL ni «open source»; las fuentes incluyen sus licencias OFL. |
| Diseño | Cumple | Interfaz oscura con el Inti como marca, tipografías Sora/Manrope, listas agrupadas y paleta común; `StudioTheme` es el punto de entrada en Android. Capturas vigentes en [capturas/android](capturas/android/contacto.png) y [capturas/desktop](capturas/desktop/). |
| Release | Cumple | Versión 1.0.0 en Cargo, Android `versionName=1.0.0`/`versionCode=10000`, artefactos con tamaño y SHA-256 en [PRUEBAS.md](PRUEBAS.md). Tag `v1.0.0`, código en `main` y tres binarios en [GitHub Releases](https://github.com/eddydktslorp/SOLES/releases/tag/v1.0.0). |
| Recursos | Cumple | El icono del Inti, wordmark, ilustraciones, QR de apoyo y fuentes usadas están versionados; fuentes OFL con sus licencias; recursos antiguos sin uso eliminados. El EXE lleva el icono PE incrustado y el APK usa mipmap adaptativo propio. |
| Imágenes | Cumple con evidencia histórica señalada | Capturas Android de Robolectric y hoja de contacto actualizadas; 01–04 de escritorio regeneradas con la build 1.0.0. `06-primera-vez.png` y `05-tras-sync-android.png`/`07-aviso-ruta.png` son de rondas anteriores; las capturas reales de emulador y el flujo `adb` son de 0.1.0, no de 1.0.0. |
| Actualizador | Cumple | Ajustes de ambas apps consulta la API de GitHub Releases. Android compara semver y abre el APK oficial; escritorio descarga el EXE oficial, lo sustituye y reinicia. Se comprobó el contrato real de la API (`latest` y assets con los nombres esperados) y la compilación; no se hizo una instalación de actualización completa en un AVD. |
| Marca app | Cumple | Nombre SOLES, Inti e identidad documentados en [identidad.md](../brand/identidad.md); icono adaptativo en Android, icono PE y metadatos de producto/versión/empresa verificados en el EXE. |
| README y commits con voz propia | Cumple | README con inicio rápido copiable, propósito concreto, sección «Cuándo no usarlo», límites de seguridad, licencia y enlaces; sin frases de relleno. Los últimos commits usan prefijos Conventional, tienen asunto de 72 caracteres o menos y cuerpo que explica el porqué. |

## Límites que siguen vigentes

- TLS, cifrado local, respaldo cifrado y resolución visual de conflictos.
- Tipos de cambio automáticos, edición/borrado de categorías y una build Android release firmada con clave de publicación; el APK entregado es debug.
- Prueba funcional nueva en emulador real para 1.0.0. La evidencia real de sincronización `adb` corresponde a 0.1.0; esta ronda se validó con Rust, JVM/Robolectric, E2E JVM previa y comprobaciones del APK/EXE.

## Reproducir

Los comandos, cantidades y SHA-256 están en [PRUEBAS.md](PRUEBAS.md). Los binarios publicados se enlazan desde [README.md](../README.md#capturas-y-artefactos).
