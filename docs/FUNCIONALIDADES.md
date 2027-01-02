# Funciones, flujos y alcance

**Regla de producto:** todo lo que exista en SOLES es gratis para todos. No hay ediciones «premium», anuncios, compras integradas, límites de cuentas/movimientos ni exportación de pago. Si el proyecto necesita ingresos, se buscan donaciones o servicios opcionales que no bloqueen el núcleo.

## 1. Promesa y principio de diseño

> **SOLES registra tus gastos en segundos, sin internet, y mantiene tus cuentas claras entre tus dispositivos. Sin cuentas en la nube, sin anuncios, sin encerrar tus datos.**

La unidad de confianza es el **libro local**. El hub, la sincronización y cualquier función futura se construyen alrededor de él, nunca al revés. Si el hub está apagado, la app sigue creando, consultando y exportando.

### Los cuatro pilares

1. **Escribir cuesta menos que recordar.** Abrir “Nuevo movimiento”, escribir el importe y guardar. La cuenta y la categoría ya vienen preseleccionadas; la fecha es hoy. Sin red.
2. **Los números cuadran.** Los saldos se derivan de saldo inicial + movimientos. Una transferencia no es ingreso ni gasto. Cada moneda se muestra por separado.
3. **Los datos salen conmigo.** CSV completo, respaldo JSON completo (escritorio en 1.0.0) y el mismo esquema SQLite documentado.
4. **Nadie más los necesita.** Sin registro, sin publicidad, sin analítica; solo se abre la red cuando el usuario decide sincronizar.

## 2. Estado real de 1.0.0

La siguiente tabla diferencia lo **implementado y probado** de lo que es solo una meta. No se anuncia como terminado nada que no esté en la columna “Estado”.

| Función | Escritorio Rust | Android Kotlin | Estado |
|---|---|---|---|
| Crear cuentas: efectivo, banco, tarjeta, ahorros | Sí | Sí | Implementado |
| Saldo inicial por cuenta | Sí | Sí | Implementado |
| 9 categorías base (7 gasto, 2 ingreso) | Sí | Sí | Implementado |
| Categorías propias con alta en línea y sincronización | Sí | Sí | Implementado (ID estable por nombre y tipo) |
| Moneda al crear cuentas, movimientos y presupuestos | PEN/USD/EUR, otras frecuentes o ISO de 3 letras | Igual | Implementado |
| Añadir gasto, ingreso o transferencia | Sí | Sí | Implementado |
| Cuenta origen, cuenta destino, categoría, nota y fecha | Sí | Sí | Implementado |
| Transferencias entre cuentas de la misma moneda | Sí | Sí | Implementado |
| Saldo derivado por cuenta | Sí | Sí | Implementado |
| Total por moneda, sin conversión automática | Sí | Sí | Implementado |
| Ingresos y gastos del mes por moneda | Sí | Sí | Implementado |
| Presupuesto mensual por categoría y moneda | Sí | Sí | Implementado |
| Progreso, restante y excedido del presupuesto | Sí | Sí | Implementado |
| Búsqueda de movimientos | Sí | Sí | Implementado |
| Alta de cuenta desde la interfaz | Sí | Sí | Implementado |
| Eliminar cuenta con confirmación, aviso y cascada versionada | Sí (Inicio) | Sí (Inicio) | Implementado |
| Alta de presupuesto desde la interfaz | Sí | Sí | Implementado |
| Exportar CSV completo | Sí | Sí | Implementado |
| Respaldo JSON completo | Sí (Ajustes → Exportar respaldo JSON) | — | Solo escritorio en 1.0.0 |
| Restaurar respaldo JSON | Sí (Ajustes → Restaurar respaldo…) | — | Escritorio valida, guarda copia previa y reemplaza los datos locales; Android exporta CSV pero todavía no importa respaldos |
| Eliminar movimiento con lápida versionada | Núcleo + Movimientos | Núcleo | Núcleo listo; UI Android pendiente |
| Outbox persistente y versión por entidad | Sí | Sí | Implementado |
| Hub HTTP local con token | Rust (`soles-hub`) + embebido en escritorio | Cliente | Implementado (HTTP local sin TLS) |
| Orden por secuencia, idempotencia y convergencia LWW | Hub + Android + escritorio | Muestra conteo; recibe el cambio canónico | Implementado: gana `updated_at` (UTC) y desempata `op_id`; no hay historial de la versión perdedora |
| Lectura condicional `GET /api/changes` con `ETag`/`304` | — | Sí (guarda `changes_etag`) | Implementado en hub y Android; escritorio sigue con `/api/sync` |
| Política de cambios entrantes: Guardar, Preguntar o Desactivar | — | Ajustes → Cambios entrantes | Implementado; «Preguntar» guarda en cola `incoming` con Guardar/Descartar |
| Notificación local de cambios en espera | — | `SyncNotifier`, solo con permiso | Implementado; sin servicio en segundo plano |
| Inicio automático opcional en Windows | Ajustes → casilla `HKCU\...\Run` + `--start-minimized` | — | Implementado; arranca minimizado, sin icono de bandeja |
| Apoyo con QR: abrir en Yape / descargar PNG | Abrir visor y Descargar QR | Abrir QR en Yape y Descargar QR | Implementado; no se muestra número ni nombre |
| Actualizador con manifiesto y verificación SHA-256 | Ajustes → Buscar actualizaciones; descarga, verifica y reinicia | Ajustes → Buscar actualizaciones; abre el APK oficial | Implementado; si falta `updates.json` se usa la API de Releases |
| Datos de ejemplo | Botón / `SOLES_DEMO=1` | Botón en vacío/Ajustes | Implementado |
| Cifrado de base local, TLS con huella fijada y QR | — | — | Planificado v0.2 |
| Editar cuentas/movimientos desde la UI | — | — | Planificado v0.2 |
| Cuentas archivadas, fusionar cuentas | Modelo listo; sin UI | Modelo listo; sin UI | Parcial |
| Recurrentes, recordatorios, widgets | — | — | Planificado v0.2–v0.3 |
| Metas de ahorro, perfiles, tarjetas/cuotas | — | — | Planificado v0.3–v0.4 |
| Hogar compartido / solo lectura | — | — | Planificado v0.5 |
| Importación de notificaciones Yape/Plin | — | — | Experimento posterior, opt-in |
| Sincronización bancaria / IA | — | — | Fuera de 1.0.0 y del horizonte cercano |

**Identidad y acabado visual (1.0.0, tema oscuro):** el logo del Inti con gafas de sol se conserva y actúa como acento; la interfaz usa fondo azul tinta, superficies agrupadas, texto marfil, un acento lima y tipografías Sora/Manrope. Las cuentas y movimientos son listas compactas y las acciones principales se concentran en una sola llamada a la vez. El icono Android y el icono de ventana de escritorio son propios. El detalle está en [brand/identidad.md](../brand/identidad.md). El release de escritorio no abre consola.

**Almacenamiento resistente:** el escritorio usa `Documents\SOLES\datos\soles.sqlite` por defecto. Si esa ruta falla, prueba `%LOCALAPPDATA%`, `%APPDATA%`, junto al ejecutable y temporal, en ese orden; Ajustes muestra la ruta activa y avisa si tuvo que cambiar. `SOLES_DATA_DIR` permite aislar una base para pruebas o una instalación portable.

## 3. El catálogo «todo gratis»

No hay funciones de pago que migrar a gratis: SOLES nace sin modelo de pago. Esta es la matriz de las funciones que en las apps comerciales revisadas suelen estar detrás de un plan o de publicidad, y el compromiso de SOLES con cada una.

| Función que suele monetizarse o restringirse | Apps comerciales revisadas | SOLES |
|---|---|---|
| Quitar anuncios | Gestor de gastos, Mis Gastos, Mis Finanzas | **No hay anuncios en ninguna versión.** |
| Exportación completa | Mis Finanzas limita formato/periodo y la hace de pago | **Siempre gratis, completa y en formatos abiertos.** |
| Presupuestos | Planes Premium / límites | **Gratis desde la primera versión.** |
| Multi-moneda | Premium o funciones avanzadas | **Gratis; separada por moneda y con moneda propia desde 1.0.0.** |
| Sincronización entre dispositivos | Suscripción / nube / anuncios | **Hub local gratis desde 1.0.0.** |
| Respaldo completo | Premium, nube o límites | **JSON gratuito de exportar y restaurar en escritorio; Android solo exporta CSV.** |
| Metas de ahorro, perfiles, cuotas | Funciones de pago en varios casos | **Gratis cuando se entreguen (v0.3–v0.4).** |
| Temas, widgets, bloqueo biométrico | Premium o anuncios en varios casos | **Gratis cuando se entreguen (v0.2–v0.3).** |
| Asistente de IA | IA como gancho de pago en rivals | **No está en 1.0.0.** Si llega, será opt-in, local o con clave propia, y no bloqueará el registro. |

**Compromiso de sostenibilidad:** donaciones voluntarias, patrocinio o un servicio gestionado opcional de alojamiento/soporte. Nunca se cobra por salir de los datos, recuperar un historial, proteger el dispositivo ni registrar el día a día. La regla es: *si es necesario para conservar o recuperar tus cuentas, no puede ser pago*.

## 4. Flujos implementados

### 4.1 Primera vez (Android y escritorio)

1. Se abre la app en **Inicio**; no hay cuentas. Se muestra una tarjeta de bienvenida con la promesa y dos salidas: **Crear cuenta** o **Cargar datos de ejemplo**.
2. “Crear cuenta” pide nombre, tipo (efectivo, banco, tarjeta, ahorros), moneda (PEN, USD, EUR, otras frecuentes o un código ISO de tres letras) y saldo inicial opcional; los importes se introducen en formato local (`1.234,56`) y se guardan como enteros de céntimos.
3. Al crear la primera cuenta, desaparece el estado vacío. El botón **Nuevo movimiento** está visible antes del saldo y la cuenta recién creada queda preseleccionada.
4. Los datos de ejemplo son opcionales y explícitos: tres cuentas, ocho movimientos del mes, dos transferencias propias que no alteran ingresos/gastos y tres presupuestos.
5. Cada cuenta de Inicio tiene la acción **Eliminar**. El diálogo indica cuántos movimientos se retirarán y advierte que no se puede deshacer. Al confirmar se marcan como borradas la cuenta y todas sus transacciones activas (como origen o destino); la operación queda en el outbox. Los presupuestos siguen existiendo, pero dejan de contar esos gastos.

### 4.2 Registrar un gasto o ingreso

1. Tocar **Nuevo movimiento** (botón visible en Inicio y “+ Nuevo” en Movimientos; en escritorio, botón superior).
2. El formulario abre con **Gasto**, la cuenta principal y la categoría de gasto preseleccionadas. Se escribe el importe; la fecha es hoy.
3. Si se cambia a **Ingreso**, la lista de categorías cambia a las de ingreso y se limpia cualquier categoría personalizada a medio escribir. Si se cambia a **Transferencia**, aparece la cuenta destino y desaparece la categoría.
4. Junto a **Categoría** se puede pulsar “Otra categoría”, escribir un nombre y pulsar “Crear y usar”. La categoría queda seleccionada y se sincroniza como una operación más; su ID es determinista a partir del nombre normalizado y del tipo, de modo que no se duplica entre dispositivos.
5. La moneda del formulario se elige entre las monedas de las cuentas existentes; al cambiarla se preselecciona una cuenta compatible o se avisa si no hay ninguna. Las cuentas de origen y destino de una transferencia siempre comparten moneda.
6. Al guardar, la validación devuelve mensajes en español si el importe es cero, el destino no es válido o la cuenta está eliminada. La inserción y el registro de la operación en el outbox ocurren en la **misma transacción SQLite**.
7. La UI refresca los saldos, el flujo del mes, la lista y el presupuesto afectado; nunca necesita red.

### 4.3 Transferencia

Se modela como un único movimiento con cuenta origen y destino. En la vista de movimientos aparece con el símbolo `↔` y sin signo `+`/`-`. En los cálculos:

- disminuye la cuenta origen;
- aumenta la cuenta destino;
- **no** suma al ingreso ni al gasto del mes;
- solo se permite entre cuentas con la misma moneda. No hay tasa implícita.

### 4.4 Revisar y buscar

La pestaña **Movimientos** muestra hasta 250 movimientos recientes, con búsqueda local por nota, categoría, cuenta o fecha. La app no página contra un servidor: la consulta se resuelve contra el índice local de SQLite. El escritorio permite además eliminar un movimiento desde la lista; Android expone la operación en el núcleo, pero la acción de UI de borrar un movimiento suelto está pospuesta. En ambas plataformas sí se puede eliminar una cuenta completa desde Inicio.

### 4.5 Planificar el mes

**Plan** muestra los presupuestos del mes actual. “+ Crear presupuesto” permite elegir categoría de gasto, límite y moneda (incluida una moneda propia). El progreso cuenta únicamente gastos no borrados, de la categoría, del mes y de la misma moneda. Si se supera el límite, la barra y el texto pasan a coral y muestran el exceso. Volver a guardar la misma combinación mes/categoría/moneda actualiza el límite e incrementa la versión; no duplica el registro.

### 4.6 Exportar y respaldar

- **CSV**: siempre disponible. Android genera `soles-movimientos-AAAAMMDD-HHMMSS.csv` en su carpeta privada y abre el selector del sistema para compartirlo. Escritorio lo guarda en `exportaciones/` junto a la base. Columnas: `id,fecha,tipo,importe,moneda,cuenta,cuenta_destino,categoria,nota,version`.
- **JSON**: en escritorio guarda un snapshot con cuentas, categorías, movimientos (incluidos los borrados lógicos), presupuestos y cursor de sync. **No está cifrado en 1.0.0**; el cifrado está planificado antes de llamarlo «respaldo seguro». Android todavía no ofrece esta exportación.

### 4.7 Sincronizar con el hub local

**Escritorio → Ajustes y hub:** botón “Iniciar hub”; usa el mismo archivo SQLite que la app, escucha en `0.0.0.0:8787` por defecto y genera un token. Muestra URL y token para copiar.

**Android → Ajustes → Sincronizar con tu PC:** URL (`http://10.0.2.2:8787` en Emulator; IP Wi-Fi en un equipo físico), token y “Guardar y sincronizar”. La app envía el outbox, aplica los cambios del hub, guarda el cursor y muestra cuántos enviados/recibidos hubo. Si dos dispositivos editan la misma entidad, el hub decide con la versión canónica LWW y devuelve el cambio ganador; la app lo aplica en la misma sincronización. El contrato exacto está en [PROTOCOLO_SYNC.md](PROTOCOLO_SYNC.md).

Las categorías personalizadas y las lápidas de cuentas borradas forman parte del mismo protocolo. El hub aplica las operaciones de categoría de forma idempotente y, al borrar una cuenta, retira en cascada sus movimientos activos para que el resto de dispositivos converja.

**Lectura condicional y cambios entrantes:** tras enviar el outbox, Android consulta `GET /api/changes?since=…` con `If-None-Match`; si el hub responde `304`, no hay nada nuevo y no se gasta una página. En **Ajustes → Cambios entrantes** se elige **Guardar automático** (aplica al recibir), **Preguntar** (guarda cada cambio en una cola local; la pestaña Ajustes muestra un contador y cada elemento ofrece Guardar o Descartar) o **Desactivar** (no aplica ni avanza cursor/ETag, pero el sondeo continúa; al reactivar llegan los pendientes). Si hay cambios esperando decisión y la app no está visible, se puede avisar con una notificación local, siempre que el usuario conceda el permiso; no hay sondeo en segundo plano. El escritorio no tiene esta política: su hub local refresca la pantalla y vuelve a aplicar cambios en la siguiente sincronización.

### 4.8 Apoyo en Ajustes

La tarjeta **Apoyar SOLES** muestra el QR recortado y el enlace a Ko-fi; no muestra el nombre ni el número del destinatario. En Android, **Abrir QR en Yape** pasa el PNG a Yape mediante un intent de imagen; si esa versión de Yape no lo acepta, guarda el QR en la galería y abre Yape con un aviso para escogerlo desde el escáner. **Descargar QR** guarda el PNG en `Pictures/SOLES`. En escritorio no hay Yape para Windows: el botón abre el PNG en el visor predeterminado y **Descargar QR** lo guarda en `Pictures\SOLES`. El apoyo es siempre voluntario y no bloquea ninguna función.

## 5. Mejoras concretas frente a las apps estudiadas

| Problema observado en la investigación | Respuesta de SOLES | Estado |
|---|---|---|
| Rediseños que vuelven lento el teclado o el guardado | Rust nativo y Compose; sin SDK publicitario; guardado local antes de cualquier red; pruebas de UI y benchmark pendientes | Base implementada; benchmark de latencia aún sin medir |
| Conversión de moneda no pedida (ARS→USD) | Monedas separadas en totales y presupuestos; nunca se convierte un importe existente | Implementado |
| Transferencias entre cuentas propias contadas como ingreso | Tipo `transfer` con origen/destino, excluido de ingreso/gasto | Implementado |
| Exportación limitada a una cuenta por mes o de pago | CSV completo, sin límite de cuentas/meses | Implementado |
| Publicidad como peaje | Sin anuncios ni SDK de terceros | Implementado |
| Falta de perfiles/metas en la app simple | El modelo separa cuentas, monedas y presupuestos; los perfiles/metas se especifican para v0.3 sin candado | Planificado |
| Sincronización bancaria frágil | No se promete banca; el hub local es la única sincronización y se puede apagar | Decisión de alcance |
| Datos atrapados en la nube | Sin cuenta; SQLite + export abierto | Implementado |

## 6. Decisiones de alcance que se mantienen

- **No** sincronización bancaria u Open Finance en el horizonte cercano.
- **No** lectura amplia de SMS ni de todas las notificaciones. Un detector opt-in de Yape/Plin sería un experimento posterior, local, con confirmación y sin permisos amplios por defecto.
- **No** IA conversacional en 1.0.0; no se usa como gancho ni se envía información a terceros.
- **No** hogar compartido con permisos hasta estabilizar el sync de una misma persona y su recuperación de conflictos.
- **No** se promete «cero fricción»: la sincronización por LAN exige emparejar una vez. El objetivo es que ese coste sea explícito, no oculto.

## 7. Criterios de experiencia que guían las siguientes versiones

- Primer gasto sin ayuda en menos de 30 s.
- Guardado local p95 < 100 ms con 20.000 movimientos.
- Restauración exacta de un respaldo, probada de forma automática.
- Cero operaciones perdidas o pisadas en el simulador de sync.
- Cualquier acción destructiva puede deshacerse o confirmarse.
- Todo mensaje de error dice qué pasó y qué hacer; nunca se culpa al usuario.
