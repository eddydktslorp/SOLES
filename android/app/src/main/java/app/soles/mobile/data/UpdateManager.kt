package app.soles.mobile.data

import android.content.Context
import android.content.Intent
import android.net.Uri
import org.json.JSONObject
import java.net.HttpURLConnection
import java.net.URL

data class AvailableUpdate(val version: String, val downloadUrl: String, val sha256: String? = null)

/**
 * Comprobador de releases de SOLES. Lee primero `updates.json` (lo genera
 * `scripts/package-release.py`) y cae al API de GitHub si todavía no existe.
 * La descarga se abre en el navegador para que Android pida confirmación
 * antes de instalar el APK.
 */
class SolesUpdateManager(private val context: Context) {
    fun checkForUpdates(currentVersion: String): AvailableUpdate? {
        val metadata = fetchJson(UPDATES_URL, currentVersion)
        if (metadata != null) {
            val version = metadata.optString("version")
            if (version.isNotEmpty() && compareVersions(version, currentVersion) <= 0) return null
            parseUpdateMetadata(metadata, currentVersion)?.let { return it }
        }
        return fetchJson(RELEASES_API_URL, currentVersion)?.let { parseReleaseApi(it, currentVersion) }
    }

    fun openDownload(update: AvailableUpdate) {
        val intent = Intent(Intent.ACTION_VIEW, Uri.parse(update.downloadUrl)).apply {
            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        }
        context.startActivity(intent)
    }
}

private const val UPDATES_URL =
    "https://github.com/eddydktslorp/SOLES/releases/latest/download/updates.json"
private const val RELEASES_API_URL =
    "https://api.github.com/repos/eddydktslorp/SOLES/releases/latest"
private const val RELEASE_PREFIX =
    "https://github.com/eddydktslorp/SOLES/releases/download/"
private val SHA256 = Regex("^[0-9a-f]{64}$")

private fun fetchJson(url: String, currentVersion: String): JSONObject? {
    val connection = URL(url).openConnection() as HttpURLConnection
    return try {
        connection.connectTimeout = 8_000
        connection.readTimeout = 8_000
        connection.setRequestProperty("User-Agent", "SOLES/$currentVersion")
        connection.setRequestProperty("Accept", "application/vnd.github+json")
        if (connection.responseCode != 200) return null
        val body = connection.inputStream.bufferedReader().use { it.readText() }
        JSONObject(body)
    } catch (_: Exception) {
        null
    } finally {
        connection.disconnect()
    }
}

private fun officialHash(value: String?): String? =
    value?.trim()?.lowercase()?.removePrefix("sha256:")?.takeIf { SHA256.matches(it) }

internal fun parseUpdateMetadata(metadata: JSONObject, currentVersion: String): AvailableUpdate? {
    val version = metadata.optString("version").trim().trimStart('v')
    if (version.isEmpty() || compareVersions(version, currentVersion) <= 0) return null
    val assets = metadata.optJSONArray("assets") ?: return null
    for (index in 0 until assets.length()) {
        val asset = assets.optJSONObject(index) ?: continue
        if (asset.optString("platform") != "android") continue
        val name = asset.optString("name")
        val url = asset.optString("url")
        if (!name.endsWith(".apk", ignoreCase = true)) continue
        if (!url.startsWith(RELEASE_PREFIX)) continue
        val hash = officialHash(asset.optString("sha256")) ?: return null
        return AvailableUpdate(version, url, hash)
    }
    return null
}

private fun parseReleaseApi(release: JSONObject, currentVersion: String): AvailableUpdate? {
    val version = release.optString("tag_name").trim().trimStart('v')
    if (compareVersions(version, currentVersion) <= 0) return null
    val assets = release.optJSONArray("assets") ?: return null
    for (index in 0 until assets.length()) {
        val asset = assets.optJSONObject(index) ?: continue
        val name = asset.optString("name")
        if (!name.endsWith(".apk", ignoreCase = true)) continue
        val url = asset.optString("browser_download_url")
        if (url.startsWith(RELEASE_PREFIX)) {
            return AvailableUpdate(version, url, officialHash(asset.optString("digest")))
        }
    }
    return null
}

internal fun compareVersions(left: String, right: String): Int {
    val a = left.trim().trimStart('v').substringBefore('-').split('.').map { it.toIntOrNull() ?: 0 }
    val b = right.trim().trimStart('v').substringBefore('-').split('.').map { it.toIntOrNull() ?: 0 }
    for (index in 0 until maxOf(a.size, b.size, 3)) {
        val difference = (a.getOrNull(index) ?: 0).compareTo(b.getOrNull(index) ?: 0)
        if (difference != 0) return difference
    }
    return 0
}
