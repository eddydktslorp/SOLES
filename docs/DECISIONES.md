# Decisiones de ingeniería (ADR resumido)

| # | Decisión | Motivo | Consecuencia |
|---|---|---|---|
| 001 | **Rust para escritorio y hub** | Binario nativo, un solo lenguaje para dominio, CLI y servidor; SQLite embebido; bajo consumo | El equipo necesita toolchain Rust y compilación nativa; se eligió `eframe` para evitar WebView |
| 002 | **Kotlin + Jetpack Compose para Android** | Acceso nativo, UI declarativa, build estándar con Gradle; sin JNI ni WebView | La lógica de presentación y el esquema SQLite se mantienen en Kotlin, en paralelo a Rust |
| 003 | **SQLite como fuente de verdad local** | Transacciones ACID, agregados SQL, índices, respaldo portable; ya está en ambas plataformas | Hay que mantener migraciones y compatibilidad del esquema en dos implementaciones |
| 004 | **Importes en enteros de unidad mínima** | Evita errores de coma flotante en saldos y presupuestos | Cada importe se convierte al mostrar y se parsea sin `Double`; no se admiten fracciones menores al céntimo |
| 005 | **Transferencias como entidad de dos cuentas** | No deben inflar ingresos/gastos ni duplicarse como dos movimientos independientes | Origen y destino deben compartir moneda; tipos de cambio explícitos quedan para después |
| 006 | **Log de operaciones con versión y hub autoritativo** | El reloj del cliente no es una fuente de orden fiable; el conflicto debe ser visible | No se usa LWW por timestamp; se añade complejidad de conflictos/versiones y una UI pendiente |
| 007 | **Hub en la red local, sin nube obligatoria** | Privacidad, control y coste cero; coherente con las reseñas y el estudio | El usuario debe emparejar una vez; el hub solo está disponible cuando el PC está encendido o se usa la sincronización diferida |
| 008 | **AGPL-3.0-or-later** | Mantiene abierto el código incluso cuando se ofrece como servicio; alinea con la promesa de soberanía | No es compatible con cerrar el producto; antes de código GPL-2.0-only o no comercial hay que revisar caso a caso |
| 009 | **Sin anuncios, sin compras, todo gratis** | La confianza no se monetiza con la atención; las funciones de salida y seguridad nunca deben ser de pago | El proyecto depende de donaciones o servicios opcionales no esenciales; no hay modelo de crecimiento pagado |
| 010 | **Sin banca/IA/SMS en 1.0.0** | Son dependencias externas costosas y frágiles; el estudio mostró quejas por bancos y notificaciones | Se renuncia a parte del atractivo comercial inmediato para asegurar el libro local |
| 011 | **Prototipo de UI sin ViewModel en Android** | Menos dependencias y estado pequeño; la UI se recalcula desde `refreshKey` | Si las pantallas crecen, se extraerán ViewModels y casos de uso; no cambia el contrato de datos |
| 012 | **Datos de ejemplo explícitos, no automáticos en producción** | El usuario debe decidir qué datos entran en su libro | Se cargarán con un botón o variable de entorno; las pruebas usan bases aisladas |
| 013 | **Categorías propias con ID determinista y sync** | El usuario puede crear sus temas sin salir del formulario y sin cuentas en la nube | `id = cat-custom-{tipo}-{fnv64(nombre normalizado)}`; misma categoría en dos dispositivos converge sin duplicados. No hay edición/borrado todavía |
| 014 | **Moneda escrita o frecuente en la UI, sin tasa automática** | Cubre monedas distintas de PEN/USD/EUR sin inventar conversiones | Se valida ISO de tres letras; se filtra la cuenta por la moneda elegida y los presupuestos conservan su moneda por separado |

## Pendientes que son decisiones, no solo tareas

- **Editar movimientos:** ¿versión sobre el mismo ID con historial, o asiento de corrección? Propuesta: versión con auditoría visible y posibilidad de deshacer. No implementado.
- **Multi-moneda avanzada:** tasa manual por transferencia con fecha y origen, sin conversiones implícitas. No implementado.
- **Resolución de conflictos:** no hay LWW; hace falta una bandeja que muestre las dos propuestas y permita conservar una o crear una corrección.
- **Cifrado de base y TLS:** pendiente; no usar el hub en redes no confiables.
- **Perfiles/hogar:** separar primero una misma persona y sus dispositivos; los permisos y la atribución de gastos requieren otro nivel de diseño.
