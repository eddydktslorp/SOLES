package app.soles.mobile.data

import android.content.Context
import android.content.Intent
import android.net.Uri
import org.json.JSONObject
import java.net.HttpURLConnection
import java.net.URL

data class AvailableUpdate(val version: String, val downloadUrl: String)

/**
 * Comprobador de releases de SOLES. La descarga se abre en el navegador para
 * que Android pida confirmación antes de instalar el APK.
 */
class SolesUpdateManager(private val context: Context) {
    fun checkForUpdates(currentVersion: String): AvailableUpdate? {
        val connection = URL("https://api.github.com/repos/eddydktslorp/SOLES/releases/latest")
            .openConnection() as HttpURLConnection
        return try {
            connection.connectTimeout = 8_000
            connection.readTimeout = 8_000
            connection.setRequestProperty("User-Agent", "SOLES/$currentVersion")
            connection.setRequestProperty("Accept", "application/vnd.github+json")
            if (connection.responseCode != 200) return null
            val body = connection.inputStream.bufferedReader().use { it.readText() }
            val release = JSONObject(body)
            val version = release.optString("tag_name").trim().trimStart('v')
            if (compareVersions(version, currentVersion) <= 0) return null
            val assets = release.optJSONArray("assets") ?: return null
            for (index in 0 until assets.length()) {
                val asset = assets.optJSONObject(index) ?: continue
                val name = asset.optString("name")
                if (name.endsWith(".apk", ignoreCase = true)) {
                    val url = asset.optString("browser_download_url")
                    if (url.startsWith("https://github.com/eddydktslorp/SOLES/releases/download/")) {
                        return AvailableUpdate(version, url)
                    }
                }
            }
            null
        } finally {
            connection.disconnect()
        }
    }

    fun openDownload(update: AvailableUpdate) {
        val intent = Intent(Intent.ACTION_VIEW, Uri.parse(update.downloadUrl)).apply {
            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        }
        context.startActivity(intent)
    }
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
