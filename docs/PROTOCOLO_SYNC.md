# Protocolo de sincronización v1

Este es el contrato que implementan `soles-core`/`soles-hub` (Rust) y `SyncClient` (Kotlin). Es JSON sobre HTTP, sin dependencias de serialización específicas de plataforma.

> **Transporte 1.0.0:** HTTP + cabecera `X-Soles-Token`. Solo es aceptable en una red local de confianza; una versión futura debe sustituirlo por TLS con huella fijada y emparejamiento asistido por QR. El contrato de mensajes no cambia.

## 1. Endpoints

### `GET /api/ping`

Abierto, sin autenticación. Sirve para comprobar que el hub responde.

```json
{"app":"soles","version":"1.0.0","protocol":1,"auth_required":true}
```

### `GET /api/changes?since=N`

Requiere `X-Soles-Token`. Es la variante condicional de lectura: no escribe ni procesa `ops`. `since` debe ser un entero ≥ 0; si no, responde `400`.

```json
{
  "cursor": 14,
  "changes": [],
  "has_more": false
}
```

Devuelve hasta 200 cambios con `seq > since`, ordenados por la secuencia del log del hub. La respuesta incluye `ETag: "soles-{since}-{cursor}-{has_more}"`. Si el cliente envía ese valor en `If-None-Match` y no hay cambios en el tramo, el hub responde `304 Not Modified` con el mismo `ETag` y sin cuerpo; por eso el cliente debe conservar también el `since` que produjo el sello. Sin token la respuesta es `401`; sin cambios pero con sello distinto, `200` con `changes: []`.

### `POST /api/sync`

Requiere `X-Soles-Token` y `Content-Type: application/json`.

```powershell
$body = @{
  device_id = "88ecc84d-1548-497b-a102-4e9198dc6e5c"
  since = 0
  ops = @()
} | ConvertTo-Json -Depth 10

Invoke-RestMethod -Method Post -Uri "http://127.0.0.1:8787/api/sync" `
  -Headers @{ "X-Soles-Token" = "mi-token-largo" } `
  -ContentType "application/json" -Body $body
```

Respuesta:

```json
{
  "cursor": 14,
  "applied": [],
  "conflicts": [],
  "changes": [
    {
      "seq": 1,
      "op_id": "0c4a…",
      "entity": "account",
      "entity_id": "f1a3…",
      "base_version": 0,
      "new_version": 1,
      "created_at": "2026-12-30T11:20:01.000-05:00",
      "payload": {
        "id": "f1a3…",
        "name": "Efectivo",
        "kind": "cash",
        "currency": "PEN",
        "opening_balance_minor": 25000,
        "archived": false,
        "version": 1,
        "updated_at": "2026-12-30T11:20:01.000-05:00"
      }
    }
  ],
  "has_more": false
}
```

## 2. Petición de sincronización

| Campo | Tipo | Uso |
|---|---|---|
| `device_id` | string no vacío | Identidad estable del dispositivo; se guarda en la tabla `outbox` del hub |
| `since` | entero ≥ 0 | Último `seq` aplicado por el cliente. El hub devuelve solo cambios con `seq > since` |
| `ops` | array | Operaciones locales pendientes; puede ir vacío |

Cada operación (`SyncOp`) tiene:

| Campo | Tipo | Uso |
|---|---|---|
| `op_id` | UUID string | Clave de idempotencia; el hub responde igual si la recibe dos veces |
| `entity` | `account` / `transaction` / `category` / `budget` | Tabla lógica afectada |
| `entity_id` | string | Debe coincidir con `payload.id`; UUID para altas, o ID determinista de categoría/presupuesto |
| `base_version` | entero | Versión que el cliente tenía antes de su cambio (0 si es alta) |
| `new_version` | entero | Debe ser exactamente `base_version + 1` y coincidir con `payload.version` |
| `payload` | objeto | Estado completo de la entidad después del cambio |
| `created_at` | string ISO-8601 | Marca de creación de la operación |

## 3. Reglas del hub

Por cada operación, en este orden:

1. **Idempotencia.** Si `op_id` ya existe en el log del hub, no se vuelve a aplicar; se devuelve en `applied`. Esto hace seguros los reintentos tras una caída de red.
2. **Versión esperada.** Se lee la versión canónica de la entidad. Si no existe, es 0. Se exige `base_version == versión canónica` y `new_version == versión canónica + 1`.
3. **Conflicto.** Si la versión no coincide, no se modifica nada: se añade a `conflicts` con `op_id`, entidad, `server_version`, `server_payload` y un motivo legible. El servidor conserva la versión canónica.
4. **Validación.** `payload.id == entity_id`, `payload.version == new_version`; cada entidad valida importes, monedas, fechas, etc. Un payload inválido devuelve HTTP 422 y no se aplica.
5. **Aplicación atómica.** En una transacción `BEGIN IMMEDIATE` se hace *upsert* de la entidad y se inserta la operación en el log canónico con el mismo `op_id`; el `seq` lo asigna SQLite (`AUTOINCREMENT`).
6. **Pull.** Tras procesar todas las operaciones, el hub devuelve hasta 200 cambios con `seq > since`, ordenados por `seq`. `has_more=true` indica que el cliente debe pedir otra página usando el nuevo cursor.

El orden de los cambios es el del log del hub, **no** el reloj de los dispositivos. La fecha de creación solo sirve para auditoría.

## 4. Reglas del cliente

1. Parte de `since = meta.last_sync_seq` (0 en una instalación nueva).
2. Construye `ops` con las filas `outbox.synced = 0` en orden de `seq` local. Cada op local tiene un `op_id` UUID.
3. Envía `POST /api/sync`.
4. Marca como `synced = 1` solo los `op_id` que aparecen en `applied`; los conflictos quedan pendientes y visibles.
5. Aplica cada `change` recibido:
   - si su `op_id` ya existe en el outbox local, no hace nada (es un eco de su propia operación o un cambio ya aplicado);
   - si `change.new_version <= versión local`, no lo pisa;
   - si es más nuevo, hace *upsert* de la entidad y registra el cambio con `synced = 1` y el mismo `op_id`.
6. Guarda `cursor` como nuevo `last_sync_seq` y repite si `has_more=true` (máximo 10 rondas en el cliente Android actual).

El cliente conserva su cola si no hay red. La UI no bloquea el registro por una sincronización fallida.

### Cliente Android 1.0.0: ETag, cola entrante y política

1. Primero completa la cola con `POST /api/sync` (pasos 2–5). Este POST sigue siendo la ruta de escritura; el `GET /api/changes` posterior solo lee.
2. Para leer, envía `If-None-Match` con `changes_etag` guardado en `meta`. Un `304` no trae cambios y termina la página. Un `200` trae `cursor`, `changes`, `has_more` y un `ETag` nuevo; el cliente guarda el sello solo cuando la página se aplica o se encola con «Preguntar».
3. Política **Guardar automático**: aplica cada cambio en el orden recibido como hasta ahora y registra `op_id` para que el eco no se duplique.
4. Política **Preguntar**: inserta el cambio en la tabla local `incoming` (`op_id` único, `entity`, `label` legible y `payload`), sin aplicarlo ni mover `last_sync_seq` ni el `ETag`. La UI de Ajustes muestra la cola y el contador de la pestaña; **Guardar** aplica el payload con las reglas de versión y **Descartar** borra la fila y añade su `op_id` a los descartados para que el hub no lo resucite. Un `pending` en la respuesta indica cuántos esperan decisión.
5. Política **Desactivar**: no aplica cambios ni guarda el cursor/ETag, pero mantiene el POST de la cola y las lecturas condicionales. Si el usuario reactiva la política, el hub vuelve a ofrecer lo que no se había aplicado.
6. Si hay cambios en espera y la app no está visible, `SyncNotifier` puede mostrar una notificación local; antes el usuario debe conceder `POST_NOTIFICATIONS` (Android 13+). No hay servicio en segundo plano: la notificación no se vuelve a comprobar hasta otra sincronización o apertura.

## 5. Payloads por entidad

### `account`

```json
{
  "id": "…", "name": "Cuenta principal", "kind": "bank", "currency": "PEN",
  "opening_balance_minor": 185000, "archived": false, "deleted": false,
  "version": 1, "updated_at": "2026-12-30T11:20:01.000-05:00"
}
```

`kind`: `cash`, `bank`, `card`, `savings`. `currency`: tres letras mayúsculas (ISO 4217). `deleted=true` es la lápida de la cuenta: el hub marca en cascada sus movimientos activos (como origen o destino) y acepta sin conflicto las mismas lápidas si otro dispositivo ya las había generado.

### `transaction`

```json
{
  "id": "…", "kind": "expense", "amount_minor": 18450, "currency": "PEN",
  "account_id": "…", "to_account_id": null, "category_id": "cat-exp-food",
  "note": "Supermercado", "occurred_on": "2026-12-03",
  "created_at": "…", "updated_at": "…", "version": 1, "deleted": false
}
```

`kind`: `expense`, `income`, `transfer`. En `transfer`, `to_account_id` es obligatorio y distinto de `account_id`; `category_id` es `null`. En gasto/ingreso, `category_id` es obligatorio y su tipo coincide. `amount_minor` es siempre positivo. `deleted=true` es una lápida; su versión debe crecer.

### `category`

```json
{
  "id": "cat-custom-exp-6bb0e2f13b0e3998", "name": "Mascotas", "kind": "expense",
  "color": "#FFD23F", "version": 1, "updated_at": "2026-12-30T11:20:01.000-05:00"
}
```

Las 9 categorías base son locales y no viajan. Crear una categoría propia genera una operación de alta (`base_version=0`); el hub acepta una operación idéntica repetida como ya aplicada, sin duplicar ID ni marcar conflicto. El `id` se deriva del nombre normalizado y del tipo, por lo que dos dispositivos que crean «Mascotas» convergen. No hay todavía renombrado, recoloreado ni borrado de categorías.

### `budget`

```json
{
  "id": "…", "month": "2026-12", "category_id": "cat-exp-food",
  "limit_minor": 60000, "currency": "PEN", "version": 1, "updated_at": "…"
}
```

`month` es `YYYY-MM`; la categoría es de gasto. La combinación `(month, category_id, currency)` es única.

## 6. Ejemplo de un push con dos dispositivos

1. **Teléfono** crea cuenta `A` con versión 0→1, `op_id = op1`.
2. **Hub** no tiene `A`: aplica, guarda `seq = 1`, responde `applied:[op1]`, `cursor=1`.
3. **Tableta** sincroniza con `since=0`: recibe el cambio `seq=1` y crea `A` localmente con `version=1`.
4. **Teléfono** edita `A` a versión 2 (`op2`, base 1). **Tableta**, sin red, edita `A` a versión 2 (`op3`, base 1).
5. **Teléfono** sincroniza primero: hub acepta `op2`, guarda `seq=2`, `version=2`.
6. **Tableta** sincroniza después: `op3` tiene `base_version=1`, pero el hub está en 2. El hub **no** la aplica; devuelve un conflicto con el payload canónico de la versión 2. La tableta conserva su propuesta pendiente y la UI informa el conflicto.
7. La resolución manual (próxima versión) consistirá en crear una operación con base 2→3 o descartar la propuesta local; nunca un LWW silencioso.

## 7. Errores y estados

| HTTP | Significado |
|---|---|
| 200 | Sincronización procesada (puede incluir conflictos; revisar `conflicts`) |
| 400 | JSON inválido, falta `device_id` o cuerpo ilegible |
| 401 | Token incorrecto o ausente |
| 404 | Ruta desconocida |
| 422 | Payload semánticamente inválido (`version` que no coincide, importe ≤ 0, etc.) |
| Error de red | El cliente lo muestra y conserva intacto el outbox local |

## 8. Limitaciones conocidas de este corte

- Las 9 categorías base tienen IDs fijos; las categorías propias se sincronizan como `category`. Todavía no se pueden editar ni eliminar.
- No hay resolución de conflictos en la UI; solo el aviso del número de conflictos.
- No hay «last write wins» silencioso: el hub rechaza con conflicto una operación con versión anterior y conserva el payload canónico. La fusión o elección manual de versiones sigue pendiente.
- El cliente Android limita el pull a 10 páginas por sincronización (2.000 cambios). Si hay más, la siguiente sincronización continúa desde el cursor guardado. El `ETag` se guarda en `meta` como `changes_etag`; el cursor es `last_sync_seq`.
- No hay borrado físico de entidades; las lápidas viajan como `deleted=true`. Borrar una cuenta retira en cascada sus movimientos activos (también las transferencias, de ambas cuentas) y esa cascada se reproduce en el hub y en los demás dispositivos.
- El token no expira ni está atado a un dispositivo; es una credencial compartida de la red local.
- No hay TLS, QR ni cifrado de la base. No exponer el puerto a Internet.

Las pruebas que cubren estas reglas están descritas en [PRUEBAS.md](PRUEBAS.md): `soles-hub` prueba ping, auth, push, pull, idempotencia, ETag/304 y conflicto; `SyncClientE2ETest` usa el hub Rust real desde Android.
