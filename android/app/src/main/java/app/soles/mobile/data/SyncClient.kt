package app.soles.mobile.data

import org.json.JSONArray
import org.json.JSONObject
import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL

data class SyncSummary(
    val sent: Int,
    val received: Int,
    val conflicts: Int,
    val cursor: Long,
    val pending: Int = 0,
)

/**
 * Cliente HTTP mínimo para el hub local.
 *
 * Solo usa conexiones salientes al hub que el usuario indica. En debug se
 * permite HTTP para el emulador (10.0.2.2); un build release no permite
 * cleartext y deberá apuntar a un transporte con TLS.
 */
object SyncClient {
    @Throws(IOException::class)
    fun sync(repo: LedgerDatabase, baseUrl: String, token: String, incomingPolicy: String = "auto"): SyncSummary {
        val base = baseUrl.trim().trimEnd('/')
        if (base.isEmpty()) throw IOException("Escribe la dirección del hub")
        if (token.isBlank()) throw IOException("Escribe el token del hub")
        var cursor = repo.lastSyncSeq()
        var sent = 0
        var received = 0
        var pendingCount = 0
        var conflicts = 0
        val pending = JSONObject()
            .put("device_id", repo.deviceId())
            .put("since", cursor)
            .put("ops", repo.pendingOps())
        val push = postJson("$base/api/sync", token, pending.toString())
        val applied = push.optJSONArray("applied") ?: JSONArray()
        val ids = (0 until applied.length()).map { applied.getString(it) }
        sent += ids.size
        repo.markOpsSynced(ids)
        conflicts += (push.optJSONArray("conflicts") ?: JSONArray()).length()

        // El POST solo envía la cola. La descarga usa GET condicional: si el
        // ETag coincide, el hub responde 304 y no se reenvía la página.
        var rounds = 0
        while (rounds < 10) {
            rounds++
            val page = getChanges(base, token, cursor, repo.lastChangesEtag()) ?: break
            // Desactivar no corta el sondeo, pero tampoco avanza el cursor ni
            // el ETag: al reactivarlo deben llegar los cambios del hub.
            if (incomingPolicy == "off") break
            val changes = page.body.optJSONArray("changes") ?: JSONArray()
            when (incomingPolicy) {
                "ask" -> pendingCount += repo.stageIncomingChanges(changes)
                else -> received += repo.applyRemoteChanges(changes)
            }
            cursor = page.body.optLong("cursor", cursor).coerceAtLeast(cursor)
            repo.setLastSyncSeq(cursor)
            page.etag?.takeIf { it.isNotBlank() }?.let { repo.setLastChangesEtag(it) }
            if (!page.body.optBoolean("has_more", false)) break
        }
        return SyncSummary(sent = sent, received = received, conflicts = conflicts, cursor = cursor, pending = pendingCount)
    }

    private data class ChangesPage(val body: JSONObject, val etag: String?)

    @Throws(IOException::class)
    private fun getChanges(base: String, token: String, since: Long, etag: String): ChangesPage? {
        val url = try {
            URL("$base/api/changes?since=$since")
        } catch (error: Exception) {
            throw IOException("Dirección del hub no válida", error)
        }
        if (url.protocol != "http" && url.protocol != "https") {
            throw IOException("La dirección debe empezar por http:// o https://")
        }
        val connection = (url.openConnection() as HttpURLConnection).apply {
            requestMethod = "GET"
            connectTimeout = 5000
            readTimeout = 12000
            setRequestProperty("Accept", "application/json")
            setRequestProperty("X-Soles-Token", token.trim())
            if (etag.isNotBlank()) setRequestProperty("If-None-Match", etag)
        }
        return try {
            val status = connection.responseCode
            if (status == HttpURLConnection.HTTP_NOT_MODIFIED) {
                null
            } else {
                val stream = if (status in 200..299) connection.inputStream else connection.errorStream
                val text = stream?.bufferedReader(Charsets.UTF_8)?.use { it.readText() }.orEmpty()
                if (status !in 200..299) {
                    val reason = runCatching { JSONObject(text).optString("error") }.getOrNull().orEmpty()
                    throw IOException(if (status == 401) "Token rechazado por el hub" else "El hub respondió $status ${reason}".trim())
                }
                val body = try { JSONObject(text) } catch (error: Exception) { throw IOException("Respuesta del hub no válida", error) }
                ChangesPage(body, connection.getHeaderField("ETag"))
            }
        } catch (error: IOException) {
            throw error
        } catch (error: Exception) {
            throw IOException("No se pudo conectar con el hub: ${error.message ?: "error de red"}", error)
        } finally {
            connection.disconnect()
        }
    }

    @Throws(IOException::class)
    private fun postJson(urlText: String, token: String, body: String): JSONObject {
        val url = try {
            URL(urlText)
        } catch (error: Exception) {
            throw IOException("Dirección del hub no válida", error)
        }
        if (url.protocol != "http" && url.protocol != "https") {
            throw IOException("La dirección debe empezar por http:// o https://")
        }
        val connection = (url.openConnection() as HttpURLConnection).apply {
            requestMethod = "POST"
            connectTimeout = 5000
            readTimeout = 12000
            doOutput = true
            setRequestProperty("Content-Type", "application/json; charset=utf-8")
            setRequestProperty("Accept", "application/json")
            setRequestProperty("X-Soles-Token", token.trim())
        }
        return try {
            connection.outputStream.use { it.write(body.toByteArray(Charsets.UTF_8)) }
            val status = connection.responseCode
            val stream = if (status in 200..299) connection.inputStream else connection.errorStream
            val text = stream?.bufferedReader(Charsets.UTF_8)?.use { it.readText() }.orEmpty()
            if (status !in 200..299) {
                val reason = runCatching { JSONObject(text).optString("error") }.getOrNull().orEmpty()
                throw IOException(if (status == 401) "Token rechazado por el hub" else "El hub respondió $status ${reason}".trim())
            }
            try { JSONObject(text) } catch (error: Exception) { throw IOException("Respuesta del hub no válida", error) }
        } catch (error: IOException) {
            throw error
        } catch (error: Exception) {
            throw IOException("No se pudo conectar con el hub: ${error.message ?: "error de red"}", error)
        } finally {
            connection.disconnect()
        }
    }
}
