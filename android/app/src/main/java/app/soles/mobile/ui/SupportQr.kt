package app.soles.mobile.ui

import android.content.ClipData
import android.content.ContentValues
import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.net.Uri
import android.os.Build
import android.os.Environment
import android.provider.MediaStore
import android.widget.Toast
import androidx.core.content.FileProvider
import app.soles.mobile.R
import java.io.File
import java.io.FileOutputStream

/** Paquete de la app Yape para Android. */
const val YAPE_PACKAGE = "com.bcp.innovacxion.yapeapp"

/**
 * Guarda el QR embebido como PNG y devuelve un intent para compartirlo con Yape.
 * El FileProvider concede lectura solo a la imagen mientras dure el intent.
 */
internal fun supportQrShareIntent(context: Context): Intent =
    buildSupportQrShareIntent(context, supportQrUri(context))

internal fun buildSupportQrShareIntent(context: Context, uri: Uri): Intent {
    return Intent(Intent.ACTION_SEND).apply {
        type = "image/png"
        putExtra(Intent.EXTRA_STREAM, uri)
        // newRawUri no consulta el MIME a través del FileProvider; en Robolectric
        // (Windows) esa consulta choca con el comprobador de raíces. El intent
        // ya declara image/png y el clip conserva el URI para el permiso temporal.
        clipData = ClipData.newRawUri("QR de apoyo SOLES", uri)
        addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_ACTIVITY_NEW_TASK)
        setPackage(YAPE_PACKAGE)
    }
}

internal fun supportQrFile(context: Context): File {
    val bitmap = BitmapFactory.decodeResource(context.resources, R.drawable.apoyo_qr)
        ?: error("No se pudo leer el QR de apoyo")
    val directory = File(File(context.filesDir, "exports"), "apoyo").apply { mkdirs() }
    val file = File(directory, "soles-apoyo-qr.png")
    FileOutputStream(file).use { output ->
        check(bitmap.compress(Bitmap.CompressFormat.PNG, 100, output)) {
            "No se pudo preparar el QR de apoyo"
        }
    }
    bitmap.recycle()
    return file
}

internal fun supportQrUri(context: Context): Uri {
    val file = supportQrFile(context)
    return FileProvider.getUriForFile(context, "${context.packageName}.files", file)
}

/**
 * Intenta pasar la imagen directamente a Yape. Si esa versión de Yape no
 * acepta imágenes por intent, guarda el QR en la galería y abre Yape para que
 * se elija desde «Escanear QR». Nunca inventa un esquema ni un número de teléfono.
 */
fun openSupportQrInYape(context: Context): Boolean {
    val share = runCatching { supportQrShareIntent(context) }.getOrNull()
    if (share != null && share.resolveActivity(context.packageManager) != null) {
        if (runCatching { context.startActivity(share) }.isSuccess) return true
    }
    val yape = context.packageManager.getLaunchIntentForPackage(YAPE_PACKAGE)
    if (yape != null) {
        val inGallery = saveSupportQrToGallery(context)
        yape.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        if (runCatching { context.startActivity(yape) }.isSuccess) {
            val message = if (inGallery) {
                "En Yape, toca «Escanear QR» y elige «soles-apoyo-qr» de tu galería."
            } else {
                "En Yape, toca «Escanear QR» y elige la imagen del QR."
            }
            Toast.makeText(context, message, Toast.LENGTH_LONG).show()
            return true
        }
    }
    Toast.makeText(context, "No se pudo abrir Yape. Instálalo y vuelve a intentarlo.", Toast.LENGTH_LONG).show()
    return false
}

/**
 * Descarga el QR a la galería del usuario. En Android 10+ usa MediaStore sin
 * permisos; en Android 8–9 la interfaz pide WRITE_EXTERNAL_STORAGE al pulsar.
 */
fun downloadSupportQr(context: Context): Boolean {
    val bitmap = BitmapFactory.decodeResource(context.resources, R.drawable.apoyo_qr) ?: return false
    return try {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            saveSupportQrToGallery(context, bitmap)
        } else {
            saveSupportQrToLegacyGallery(context, bitmap)
        }
    } finally {
        bitmap.recycle()
    }
}

/** Versión para el botón que abre Yape: en Android 8–9 no se pide permiso aquí. */
private fun saveSupportQrToGallery(context: Context): Boolean {
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.Q) return false
    val bitmap = BitmapFactory.decodeResource(context.resources, R.drawable.apoyo_qr) ?: return false
    return try {
        saveSupportQrToGallery(context, bitmap)
    } finally {
        bitmap.recycle()
    }
}

private fun saveSupportQrToGallery(context: Context, bitmap: Bitmap): Boolean {
    val values = ContentValues().apply {
        put(MediaStore.Images.Media.DISPLAY_NAME, "soles-apoyo-qr.png")
        put(MediaStore.Images.Media.MIME_TYPE, "image/png")
        put(MediaStore.Images.Media.RELATIVE_PATH, "${Environment.DIRECTORY_PICTURES}/SOLES")
        put(MediaStore.Images.Media.IS_PENDING, 1)
    }
    return runCatching {
        val resolver = context.contentResolver
        val uri = resolver.insert(MediaStore.Images.Media.EXTERNAL_CONTENT_URI, values)
            ?: error("Sin salida para la imagen")
        resolver.openOutputStream(uri)?.use { output ->
            check(bitmap.compress(Bitmap.CompressFormat.PNG, 100, output))
        } ?: error("Sin salida para la imagen")
        values.clear()
        values.put(MediaStore.Images.Media.IS_PENDING, 0)
        resolver.update(uri, values, null, null)
        true
    }.getOrDefault(false)
}

@Suppress("DEPRECATION")
private fun saveSupportQrToLegacyGallery(context: Context, bitmap: Bitmap): Boolean {
    val values = ContentValues().apply {
        put(MediaStore.Images.Media.DISPLAY_NAME, "soles-apoyo-qr.png")
        put(MediaStore.Images.Media.MIME_TYPE, "image/png")
        put(MediaStore.Images.Media.DATE_ADDED, System.currentTimeMillis() / 1000)
    }
    return runCatching {
        val resolver = context.contentResolver
        val uri = resolver.insert(MediaStore.Images.Media.EXTERNAL_CONTENT_URI, values)
            ?: error("Sin salida para la imagen")
        resolver.openOutputStream(uri)?.use { output ->
            check(bitmap.compress(Bitmap.CompressFormat.PNG, 100, output))
        } ?: error("Sin salida para la imagen")
        true
    }.getOrDefault(false)
}
