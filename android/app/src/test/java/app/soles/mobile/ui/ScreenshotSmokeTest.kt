package app.soles.mobile.ui

import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.Canvas
import android.net.Uri
import androidx.activity.ComponentActivity
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextInput
import androidx.test.core.app.ApplicationProvider
import app.soles.mobile.data.LedgerDatabase
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
import java.io.File
import java.io.FileOutputStream

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [36], qualifiers = "w390dp-h844dp-xhdpi")
class ScreenshotSmokeTest {
    @get:Rule
    val compose = createAndroidComposeRule<ComponentActivity>()

    private fun seededDatabase(): LedgerDatabase {
        val context = ApplicationProvider.getApplicationContext<Context>()
        context.deleteDatabase("soles.db")
        return LedgerDatabase(context).also { it.seedDemo() }
    }

    @Test
    fun rendersFirstRunScreen() {
        val context = ApplicationProvider.getApplicationContext<Context>()
        context.deleteDatabase("soles.db")
        val db = LedgerDatabase(context)
        compose.setContent { SolesTheme { SolesApp(db) } }
        compose.waitForIdle()
        compose.onNodeWithText("Empieza con una cuenta").assertExists()
        compose.onNodeWithText("Todo queda en tu equipo.", substring = true).assertExists()
        capture("00-primera-vez")
    }

    @Test
    fun rendersAllTabsFromTheRealComposeUi() {
        val db = seededDatabase()
        compose.setContent { SolesTheme { SolesApp(db) } }
        compose.waitForIdle()
        compose.onNodeWithText("Tu dinero, claro.").assertExists()
        compose.onNodeWithText("Tus cuentas").assertExists()
        capture("01-inicio")

        compose.onNodeWithText("Movimientos").performClick()
        compose.waitForIdle()
        compose.onNodeWithText("Todo lo que entra, sale o cambia de cuenta.").assertExists()
        capture("02-movimientos")

        compose.onNodeWithText("Plan").performClick()
        compose.waitForIdle()
        compose.onNodeWithText("Plan mensual").assertExists()
        compose.onNodeWithText("Comida").assertExists()
        capture("03-plan")

        compose.onNodeWithText("Ajustes").performClick()
        compose.waitForIdle()
        compose.onNodeWithText("Tus datos, siempre tuyos").assertExists()
        compose.onNodeWithText("Hub local").assertExists()
        capture("04-ajustes")
    }

    @Test
    fun quickAddDialogStoresAMovementOffline() {
        val db = seededDatabase()
        compose.setContent { SolesTheme { SolesApp(db) } }
        compose.waitForIdle()
        compose.onNodeWithText("Nuevo movimiento").performClick()
        compose.waitForIdle()
        compose.onNodeWithTag("tx-amount").assertExists()
        compose.onNodeWithTag("tx-amount").performTextInput("24.90")
        compose.onNodeWithText("Guardar movimiento").performClick()
        compose.waitForIdle()
        compose.onNodeWithText("Guardar movimiento").assertDoesNotExist()
        assertEquals(9, db.listTransactions().size)
        capture("05-tras-guardar")
    }

    @Test
    fun deleteAccountAsksForConfirmationAndCascades() {
        val db = seededDatabase()
        compose.setContent { SolesTheme { SolesApp(db) } }
        compose.waitForIdle()
        compose.onNodeWithContentDescription("Eliminar Cuenta principal").performClick()
        compose.waitForIdle()
        compose.onNodeWithText("Se eliminarán también 4 movimientos de esta cuenta.").assertExists()
        compose.onNodeWithTag("confirm-delete-account").performClick()
        compose.waitForIdle()
        compose.onNodeWithText("Cuenta principal").assertDoesNotExist()
        assertEquals(2, db.accountsWithBalances().size)
        assertEquals(4, db.listTransactions().size)
    }

    @Test
    fun movementDialogFiltersByCurrencyAndCreatesACategoryInline() {
        val db = seededDatabase()
        compose.setContent { SolesTheme { SolesApp(db) } }
        compose.waitForIdle()
        compose.onNodeWithText("Nuevo movimiento").performClick()
        compose.waitForIdle()
        // Al elegir otra divisa solo quedan visibles las cuentas de esa moneda.
        compose.onNodeWithText("USD").performClick()
        compose.waitForIdle()
        compose.onNodeWithText("Ahorros · USD").assertExists()
        compose.onNodeWithText("Cuenta principal · PEN").assertDoesNotExist()
        compose.onNodeWithText("PEN").performClick()
        compose.waitForIdle()
        compose.onNodeWithText("Cuenta principal · PEN").assertExists()

        compose.onNodeWithText("＋ Otra categoría").performClick()
        compose.onNodeWithTag("new-category-name").performTextInput("Mascotas")
        compose.onNodeWithText("Crear y usar").performClick()
        compose.waitForIdle()
        compose.onNodeWithText("Mascotas").assertExists()
        compose.onNodeWithTag("new-category-name").assertDoesNotExist()

        compose.onNodeWithTag("tx-amount").performScrollTo().performTextInput("12.50")
        compose.onNodeWithText("Guardar movimiento").performScrollTo().performClick()
        compose.waitForIdle()
        compose.onNodeWithText("Guardar movimiento").assertDoesNotExist()
        val mascotas = db.listCategories().first { it.name == "Mascotas" }
        assertEquals("expense", mascotas.kind)
        assertTrue(db.listTransactions().any { it.transaction.categoryId == mascotas.id && it.transaction.amountMinor == 1250L })
    }

    @Test
    fun supportCardShowsQrAndYapeButtonWithoutTransferNumber() {
        val db = seededDatabase()
        compose.setContent { SolesTheme { SolesApp(db) } }
        compose.waitForIdle()
        compose.onNodeWithText("Ajustes").performClick()
        compose.waitForIdle()
        compose.onNodeWithText("Ko-fi · eddydktslorp").performScrollTo().assertExists()
        compose.onNodeWithText("Abrir QR en Yape").assertExists()
        compose.onNodeWithText("Descargar QR").assertExists()
        compose.onNodeWithContentDescription("Código QR de apoyo").assertExists()
        compose.onNodeWithText("Número para transferencia").assertDoesNotExist()
        capture("06-apoyo")
    }

    @Test
    fun supportQrPreparesPngAndTargetsYapeIntent() {
        val context = ApplicationProvider.getApplicationContext<Context>()
        val file = supportQrFile(context)
        val bytes = file.readBytes()
        assertTrue(bytes.size > 10_000)
        assertEquals(0x89.toByte(), bytes[0])
        assertEquals('P'.code.toByte(), bytes[1])
        assertEquals('N'.code.toByte(), bytes[2])
        assertEquals('G'.code.toByte(), bytes[3])

        val uri = Uri.parse("content://${context.packageName}.files/exports/apoyo/${file.name}")
        val intent = buildSupportQrShareIntent(context, uri)
        assertEquals(Intent.ACTION_SEND, intent.action)
        assertEquals("image/png", intent.type)
        assertEquals(YAPE_PACKAGE, intent.`package`)
        assertTrue(intent.flags and Intent.FLAG_GRANT_READ_URI_PERMISSION != 0)
        @Suppress("DEPRECATION")
        val shared = intent.getParcelableExtra<Uri>(Intent.EXTRA_STREAM)
        assertEquals(uri, shared)
        assertEquals(uri, intent.clipData?.getItemAt(0)?.uri)
    }

    private fun capture(name: String) {
        compose.waitForIdle()
        val view = compose.activity.window.decorView
        val bitmap = Bitmap.createBitmap(view.width, view.height, Bitmap.Config.ARGB_8888)
        view.draw(Canvas(bitmap))
        val directory = File("build/screenshots").apply { mkdirs() }
        FileOutputStream(File(directory, "$name.png")).use { bitmap.compress(Bitmap.CompressFormat.PNG, 100, it) }
    }
}
