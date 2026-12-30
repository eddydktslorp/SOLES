package app.soles.mobile.data

import android.content.Context
import androidx.test.core.app.ApplicationProvider
import app.soles.mobile.core.TxKind
import app.soles.mobile.core.currentMonth
import app.soles.mobile.core.todayIso
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/**
 * Prueba de interoperabilidad real, opcional: requiere un `soles-hub` Rust
 * escuchando en la URL y token indicados por variables de entorno.
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36])
class SyncClientE2ETest {
    private lateinit var context: Context
    private lateinit var db: LedgerDatabase

    @Before
    fun setUp() {
        context = ApplicationProvider.getApplicationContext()
        context.deleteDatabase("soles.db")
        db = LedgerDatabase(context)
    }

    @After
    fun tearDown() {
        db.close()
        context.deleteDatabase("soles.db")
    }

    @Test
    fun pullsDesktopLedgerAndPushesAndroidAccountThroughRustHub() {
        val url = System.getenv("SOLES_E2E_HUB_URL")
        val token = System.getenv("SOLES_E2E_HUB_TOKEN")
        assumeTrue("SOLES_E2E_HUB_URL/TOKEN no configurados", !url.isNullOrBlank() && !token.isNullOrBlank())

        val first = SyncClient.sync(db, url!!, token!!)
        assertEquals(0, first.conflicts)
        val accounts = db.accountsWithBalances().associateBy { it.account.name }
        assertEquals(3, accounts.size)
        assertEquals(336550L, accounts.getValue("Cuenta principal").balanceMinor)
        assertEquals(8, db.listTransactions().size)
        assertEquals(3, db.listBudgets(currentMonth()).size)
        assertTrue(db.pendingOps().length() == 0)

        val newAccount = db.createAccount("Desde Android", "cash", "PEN", 12345)
        db.addTransaction(TxKind.Expense, 345, newAccount.id, null, "cat-exp-food", "Prueba sync", todayIso())
        val second = SyncClient.sync(db, url, token)
        assertEquals(0, second.conflicts)
        assertTrue(second.sent >= 2)
        assertTrue(db.pendingOps().length() == 0)
        // 123,45 de saldo inicial − 3,45 de almuerzo = 120,00
        assertEquals(12000L, db.accountsWithBalances().first { it.account.id == newAccount.id }.balanceMinor)
    }
}
