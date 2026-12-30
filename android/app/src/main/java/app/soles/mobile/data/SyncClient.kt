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
    fun sync(repo: LedgerDatabase, baseUrl: String, token: String): SyncSummary {
        val base = baseUrl.trim().trimEnd('/')
        if (base.isEmpty()) throw IOException("Escribe la dirección del hub")
        if (token.isBlank()) throw IOException("Escribe el token del hub")
        var cursor = repo.lastSyncSeq()
        var sent = 0
        var received = 0
        var conflicts = 0
        var first = true
        var rounds = 0
        while (rounds < 10) {
            rounds++
            val request = JSONObject()
                .put("device_id", repo.deviceId())
                .put("since", cursor)
                .put("ops", if (first) repo.pendingOps() else JSONArray())
            val response = postJson("$base/api/sync", token, request.toString())
            val applied = response.optJSONArray("applied") ?: JSONArray()
            val ids = (0 until applied.length()).map { applied.getString(it) }
            sent += ids.size
            repo.markOpsSynced(ids)
            conflicts += (response.optJSONArray("conflicts") ?: JSONArray()).length()
            val changes = response.optJSONArray("changes") ?: JSONArray()
            received += repo.applyRemoteChanges(changes)
            cursor = response.optLong("cursor", cursor).coerceAtLeast(cursor)
            repo.setLastSyncSeq(cursor)
            first = false
            if (!response.optBoolean("has_more", false)) break
        }
        return SyncSummary(sent = sent, received = received, conflicts = conflicts, cursor = cursor)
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

