# Cotejo de calidad de SOLES 1.0.0

**Fecha:** 30 de diciembre de 2026  
**Alcance:** aplicación de escritorio Windows (Rust/egui), hub local (Rust) y app Android (Kotlin/Compose).  
**Referencia:** lista de 12 criterios aportada por el propietario del proyecto, contrastada con el código, las pruebas y los artefactos de esta versión.

El cotejo separa lo que está implementado y verificado de lo que queda pendiente. Un criterio parcial no se presenta como terminado.

| Criterio | Estado | Evidencia y límite |
|---|---|---|
| Optimizado | Parcial | Se eliminaron consultas y asignaciones redundantes, se añadió `busy_timeout` a SQLite, se usan conexiones de solo lectura en Android y se redujo el APK al quitar fuentes no usadas. No hay benchmark reproducible ni una comparación de rendimiento medida. |
| Depurado | Cumple | `cargo test --workspace`: 13/13 en `soles-core` y 1/1 en `soles-hub`. Android: 16/16 pruebas activas con JVM/Robolectric. `scripts/run-e2e.ps1` pasa contra el hub real. Véase [PRUEBAS.md](PRUEBAS.md). |
| Privacidad | Cumple en el alcance local | Sin cuentas, telemetría, publicidad ni rastreadores. Los datos se guardan en el dispositivo. La sincronización usa HTTP + token en red local y todavía no tiene TLS; está documentado en [PRIVACY.md](../PRIVACY.md) y el hub no debe exponerse a Internet. |
| Autoría | Cumple | El proyecto conserva la autoría del propietario y el historial de contribuciones con DCO en [AUTHORS.md](../AUTHORS.md). Las fuentes de terceros tienen su licencia OFL. |
| Apoyo | Cumple con el canal disponible | [SUPPORT.md](../SUPPORT.md) explica cómo reportar errores con pasos claros. No hay donaciones configuradas ni SLA; no se promete atención de soporte que no exista. |
| Licencia | Cumple | El código se publica bajo AGPL-3.0-or-later en [LICENSE](../LICENSE); las fuentes usadas incluyen sus licencias OFL. |
| Diseño | Cumple | Interfaz «Noche serrana» con el Inti original como marca, tipografías Sora/Manrope, listas agrupadas y una paleta común en Android y escritorio. Capturas actuales en [capturas/android](capturas/android/contacto.png) y [capturas/desktop](capturas/desktop/). |
| Release | Cumple | Versión 1.0.0 en Cargo, Android `versionName=1.0.0`/`versionCode=10000` y artefactos con tamaño y SHA-256 en [PRUEBAS.md](PRUEBAS.md#6-artefactos-construidos). Tag `v1.0.0`, código y tres binarios publicados en [GitHub Releases](https://github.com/eddydktslorp/SOLES/releases/tag/v1.0.0). |
| Recursos | Cumple | Icono, wordmark, ilustraciones y fuentes usadas están dentro del repositorio; se eliminaron fuentes antiguas sin uso. Las fuentes OFL que quedan están en `assets/fonts` y `res/font`, con sus licencias. |
| Imágenes | Parcial | Hay 6 capturas Android de Robolectric/contacto y 5 de escritorio de la build 1.0.0 (01–04 y 06). Las capturas reales de emulador y las imágenes 05/07 del escritorio son de la ronda 0.1.0 y no se volvieron a capturar en 1.0.0. |
| Actualizador | Parcial | Ajustes incluye un enlace a la página de releases de GitHub. No hay comprobación automática en segundo plano ni descarga/instalación automática. |
| Marca app | Cumple | Nombre SOLES, icono e Inti documentados en [identidad.md](../brand/identidad.md); la app Android usa icono propio y el escritorio muestra el lockup y la versión 1.0.0. |

## Lo que no incluye esta versión

- TLS, QR, cifrado local, respaldo cifrado y resolución visual de conflictos.
- Autoactualización, instalación forzada o dependencia de servicios externos.
- Monedas con tipo de cambio automático, presupuestos con categorías propias, edición/borrado de categorías.
- Una build Android release firmada con clave de publicación; el APK entregado es debug.
- Prueba funcional nueva en emulador real para 1.0.0. La evidencia real corresponde a la ronda 0.1.0; esta ronda se validó con Rust, JVM/Robolectric y E2E JVM.

## Reproducir

Los comandos, cantidades y SHA-256 están en [PRUEBAS.md](PRUEBAS.md). Los binarios publicados se enlazan desde [README.md](../README.md#artefactos-listos-para-probar).
