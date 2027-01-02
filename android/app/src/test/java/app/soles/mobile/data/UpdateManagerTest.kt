package app.soles.mobile.data

import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36])
class UpdateManagerTest {
    private val hash = "a".repeat(64)

    @Test
    fun metadataSelectsAndroidAssetAndChecksIntegrity() {
        val metadata = JSONObject()
            .put("version", "1.2.0")
            .put(
                "assets",
                org.json.JSONArray()
                    .put(JSONObject().put("platform", "windows-x64").put("name", "SOLES.exe").put("url", "https://example.invalid/SOLES.exe"))
                    .put(
                        JSONObject()
                            .put("platform", "android")
                            .put("name", "SOLES-1.2.0-android-debug.apk")
                            .put("url", "https://github.com/eddydktslorp/SOLES/releases/download/v1.2.0/SOLES-1.2.0-android-debug.apk")
                            .put("sha256", hash),
                    ),
            )
        val update = parseUpdateMetadata(metadata, "1.0.0")!!
        assertEquals("1.2.0", update.version)
        assertEquals(hash, update.sha256)
        assertNull(parseUpdateMetadata(metadata, "1.2.0"))
    }

    @Test
    fun metadataRejectsAnAssetFromAnotherHost() {
        val metadata = JSONObject()
            .put("version", "2.0.0")
            .put(
                "assets",
                org.json.JSONArray().put(
                    JSONObject()
                        .put("platform", "android")
                        .put("name", "SOLES.apk")
                        .put("url", "https://example.invalid/SOLES.apk")
                        .put("sha256", hash),
                ),
            )
        assertNull(parseUpdateMetadata(metadata, "1.0.0"))
    }
}
