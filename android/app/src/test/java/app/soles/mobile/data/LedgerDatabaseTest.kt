package app.soles.mobile.data

import android.content.Context
import android.database.sqlite.SQLiteDatabase
import androidx.test.core.app.ApplicationProvider
import app.soles.mobile.core.currentMonth
import app.soles.mobile.core.todayIso
import app.soles.mobile.core.TxKind
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.json.JSONArray
import org.json.JSONObject
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36])
class LedgerDatabaseTest {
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
    fun transferIsNotIncomeAndDemoMatchesSeededLedger() {
        assertTrue(db.seedDemo())
        assertFalse(db.seedDemo())
        val accounts = db.accountsWithBalances().associateBy { it.account.name }
        assertEquals(3, accounts.size)
        // 1.850,00 + 2.850,00 − 950,00 − 184,50 − 200,00 = 3.365,50
        assertEquals(336550L, accounts.getValue("Cuenta principal").balanceMinor)
        // 250,00 − 48,00 − 32,00 + 200,00 + 12,00 − 12,50 = 477,50
        assertEquals(47750L, accounts.getValue("Efectivo").balanceMinor)
        assertEquals(80000L, accounts.getValue("Ahorros").balanceMinor)
        val flow = db.cashflow(currentMonth()).single()
        assertEquals(297000L, flow.incomeMinor)
        assertEquals(122700L, flow.expenseMinor)
        assertEquals(8, db.listTransactions().size)
    }

    @Test
    fun budgetOnlyCountsMatchingCurrencyAndMonth() {
        val pen = db.createAccount("Soles", "cash", "PEN", 0)
        val usd = db.createAccount("Dólares", "bank", "USD", 0)
        val month = currentMonth()
        db.setBudget(month, "cat-exp-food", 30000, "PEN")
        db.addTransaction(TxKind.Expense, 1250, pen.id, null, "cat-exp-food", "Menú", todayIso())
        db.addTransaction(TxKind.Expense, 5000, usd.id, null, "cat-exp-food", "Café USD", todayIso())
        val budget = db.listBudgets(month).single()
        assertEquals(1250L, budget.spentMinor)
        assertEquals(30000L, budget.limitMinor)
    }

    @Test
    fun operationsLeaveVersionedOutboxAndExportableCsv() {
        val account = db.createAccount("Efectivo", "cash", "PEN", 5000)
        db.addTransaction(TxKind.Expense, 1800, account.id, null, "cat-exp-food", "Almuerzo, con nota", todayIso())
        val ops = db.pendingOps()
        assertEquals(2, ops.length())
        assertEquals("account", ops.getJSONObject(0).getString("entity"))
        assertEquals(1, ops.getJSONObject(0).getJSONObject("payload").getInt("version"))
        assertEquals("transaction", ops.getJSONObject(1).getString("entity"))
        assertEquals(0, ops.getJSONObject(1).getInt("base_version"))
        val csv = db.exportCsv()
        assertTrue(csv.contains("Almuerzo, con nota"))
        assertTrue(csv.contains("\"Almuerzo, con nota\""))
        assertEquals(5000L, db.accountsWithBalances().single().account.openingBalanceMinor)
        val after = db.accountsWithBalances().single()
        assertEquals(3200L, after.balanceMinor)
        assertEquals(2, db.listCategories().count { it.kind == "income" })
    }

    @Test
    fun applyingRemoteChangeIsIdempotentAndNeverOverwritesNewerLocalData() {
        val account = db.createAccount("Efectivo", "cash", "PEN", 5000)
        val remoteOp = db.pendingOps().getJSONObject(0)
        db.markOpsSynced(listOf(remoteOp.getString("op_id")))
        val remoteChange = org.json.JSONObject()
            .put("seq", 1).put("op_id", "remote-op")
            .put("entity", "account").put("entity_id", account.id)
            .put("base_version", 0).put("new_version", 1)
            .put("created_at", "2026-12-30T00:00:00Z")
            .put("payload", remoteOp.getJSONObject("payload").put("name", "Nombre remoto"))
        val changes = org.json.JSONArray().put(remoteChange)
        assertEquals(0, db.applyRemoteChanges(changes))
        assertEquals("Efectivo", db.accountsWithBalances().single().account.name)
    }

    @Test
    fun deletingAnAccountCascadesAndLeavesIdempotentTombstones() {
        assertTrue(db.seedDemo())
        val main = db.accountsWithBalances().first { it.account.name == "Cuenta principal" }.account
        val before = db.pendingOps().length()
        assertEquals(4, db.accountTransactionCount(main.id))

        assertEquals(4, db.deleteAccount(main.id))
        assertEquals(0, db.accountTransactionCount(main.id))
        assertTrue(db.accountsWithBalances().none { it.account.id == main.id })
        assertEquals(4, db.listTransactions().size)
        assertTrue(db.listTransactions().none {
            it.transaction.accountId == main.id || it.transaction.toAccountId == main.id
        })
        // El retiro de 200,00 era una transferencia desde la cuenta eliminada:
        // también se retira de Efectivo. 477,50 − 200,00 = 277,50.
        assertEquals(27750L, db.accountsWithBalances().first { it.account.name == "Efectivo" }.balanceMinor)

        val ops = db.pendingOps()
        assertEquals(before + 5, ops.length())
        assertEquals(5, (0 until ops.length()).count {
            ops.getJSONObject(it).getJSONObject("payload").optBoolean("deleted")
        })
        val accountTombstone = (0 until ops.length()).map { ops.getJSONObject(it) }.single {
            it.getString("entity") == "account" && it.getString("entity_id") == main.id &&
                it.getInt("new_version") == 2
        }
        assertEquals(2, accountTombstone.getInt("new_version"))
        assertTrue(accountTombstone.getJSONObject("payload").getBoolean("deleted"))

        assertEquals(0, db.deleteAccount(main.id))
        assertEquals(before + 5, db.pendingOps().length())
    }

    @Test
    fun remoteAccountTombstoneCascadesAndIsIgnoredTwice() {
        assertTrue(db.seedDemo())
        val main = db.accountsWithBalances().first { it.account.name == "Cuenta principal" }.account
        val localOps = db.pendingOps()
        val accountPayload = (0 until localOps.length()).map { localOps.getJSONObject(it) }.single {
            it.getString("entity") == "account" && it.getString("entity_id") == main.id &&
                it.getInt("new_version") == 1
        }.getJSONObject("payload")
        val tombstone = org.json.JSONObject(accountPayload.toString())
            .put("deleted", true).put("version", 2).put("updated_at", "2026-12-30T12:00:00Z")
        val change = org.json.JSONObject()
            .put("seq", 99).put("op_id", "remote-account-delete").put("entity", "account")
            .put("entity_id", main.id).put("base_version", 1).put("new_version", 2)
            .put("created_at", "2026-12-30T12:00:00Z").put("payload", tombstone)
        val changes = org.json.JSONArray().put(change)

        assertEquals(1, db.applyRemoteChanges(changes))
        assertTrue(db.accountsWithBalances().none { it.account.id == main.id })
        assertEquals(0, db.accountTransactionCount(main.id))
        assertEquals(4, db.listTransactions().size)
        assertTrue(db.listTransactions().none {
            it.transaction.accountId == main.id || it.transaction.toAccountId == main.id
        })
        // El hub ya trae la cascada; repetir el cambio no debe duplicar nada.
        assertEquals(0, db.applyRemoteChanges(changes))
        assertEquals(4, db.listTransactions().size)
    }

    @Test
    fun customCategoriesPersistReuseAndSyncExactlyOnce() {
        val category = db.createCategory("  Mascotas   favoritas ", "expense")
        assertEquals("Mascotas favoritas", category.name)
        assertTrue(category.id.startsWith("cat-custom-exp-"))
        assertEquals(category.id, db.createCategory("MASCOTAS favoritas", "expense").id)
        val upsert = db.pendingOps()
        assertEquals(1, upsert.length())
        assertEquals("category", upsert.getJSONObject(0).getString("entity"))
        assertEquals(category.id, upsert.getJSONObject(0).getJSONObject("payload").getString("id"))
        db.markOpsSynced(listOf(upsert.getJSONObject(0).getString("op_id")))

        val cash = db.createAccount("Efectivo", "cash", "PEN", 10000)
        db.addTransaction(TxKind.Expense, 2000, cash.id, null, category.id, "Arena", todayIso())
        assertTrue(db.exportCsv().contains("Mascotas favoritas"))
        val local = db.listTransactions().first { it.transaction.note == "Arena" }
        assertEquals("Mascotas favoritas", local.categoryName)
        assertTrue(db.listCategories().any { it.name == "Mascotas favoritas" })

        val remoteId = "cat-custom-inc-regalos"
        val payload = org.json.JSONObject()
            .put("id", remoteId).put("name", "Regalos").put("kind", "income")
            .put("color", "#FFD166").put("version", 1).put("updated_at", "2026-12-30T00:00:00Z")
        val change = org.json.JSONObject()
            .put("seq", 50).put("op_id", "remote-category").put("entity", "category")
            .put("entity_id", remoteId).put("base_version", 0).put("new_version", 1)
            .put("created_at", "2026-12-30T00:00:00Z").put("payload", payload)
        val changes = org.json.JSONArray().put(change)
        assertEquals(1, db.applyRemoteChanges(changes))
        assertEquals(0, db.applyRemoteChanges(changes))
        assertTrue(db.listCategories().any { it.id == remoteId && it.name == "Regalos" })
        val count = db.listCategories().size
        assertEquals(remoteId, db.createCategory("regalos", "income").id)
        assertEquals(count, db.listCategories().size)
    }

    @Test
    fun upgradeFromV1AddsAccountTombstonesAndKeepsExistingData() {
        val path = context.getDatabasePath("soles.db")
        path.parentFile?.mkdirs()
        val legacy = SQLiteDatabase.openOrCreateDatabase(path, null)
        legacy.execSQL("CREATE TABLE meta (key TEXT PRIMARY KEY, value TEXT NOT NULL)")
        legacy.execSQL(
            "CREATE TABLE categories (id TEXT PRIMARY KEY, name TEXT NOT NULL, kind TEXT NOT NULL, " +
                "color TEXT NOT NULL, version INTEGER NOT NULL DEFAULT 1, updated_at TEXT NOT NULL)",
        )
        legacy.execSQL(
            "CREATE TABLE accounts (id TEXT PRIMARY KEY, name TEXT NOT NULL, kind TEXT NOT NULL, " +
                "currency TEXT NOT NULL, opening_balance_minor INTEGER NOT NULL DEFAULT 0, " +
                "archived INTEGER NOT NULL DEFAULT 0, version INTEGER NOT NULL DEFAULT 1, updated_at TEXT NOT NULL)",
        )
        legacy.execSQL(
            "INSERT INTO accounts (id,name,kind,currency,opening_balance_minor,archived,version,updated_at) " +
                "VALUES ('a1','Cuenta anterior','cash','PEN',12500,0,1,'2026-12-29T00:00:00Z')",
        )
        legacy.execSQL("INSERT INTO meta (key,value) VALUES ('schema_version','1')")
        legacy.version = 1
        legacy.close()

        val upgraded = LedgerDatabase(context)
        try {
            val readable = upgraded.readableDatabase
            assertEquals(3, readable.version)
            readable.rawQuery("SELECT deleted FROM accounts WHERE id='a1'", null).use { c ->
                assertTrue(c.moveToFirst())
                assertEquals(0, c.getInt(0))
            }
            readable.rawQuery("SELECT value FROM meta WHERE key='schema_version'", null).use { c ->
                assertTrue(c.moveToFirst())
                assertEquals("3", c.getString(0))
            }
        } finally {
            upgraded.close()
        }
    }

    @Test
    fun incomingChangesCanBeAcceptedOrDiscardedWithoutResurrecting() {
        fun remoteAccount(id: String, name: String, opId: String): JSONArray = JSONArray().put(
            JSONObject()
                .put("seq", 99).put("op_id", opId).put("entity", "account").put("entity_id", id)
                .put("base_version", 0).put("new_version", 1).put("created_at", "2027-01-01T00:00:00Z")
                .put(
                    "payload",
                    JSONObject().put("id", id).put("name", name).put("kind", "cash").put("currency", "PEN")
                        .put("opening_balance_minor", 0).put("archived", false).put("deleted", false)
                        .put("version", 1).put("updated_at", "2027-01-01T00:00:00Z"),
                ),
        )

        val accept = remoteAccount("remote-ok", "Cuenta remota", "incoming-ok")
        assertEquals(1, db.stageIncomingChanges(accept))
        assertEquals(1, db.pendingIncomingCount())
        assertFalse(db.accountsWithBalances().any { it.account.id == "remote-ok" })
        assertEquals("Cuenta · Cuenta remota", db.pendingIncoming().single().label)
        val seq = db.pendingIncoming().single().seq
        assertEquals(1, db.acceptIncomingChange(seq))
        assertEquals(0, db.pendingIncomingCount())
        assertTrue(db.accountsWithBalances().any { it.account.id == "remote-ok" })
        assertEquals(0, db.applyRemoteChanges(accept))

        val discard = remoteAccount("remote-no", "No quiero esta", "incoming-no")
        assertEquals(1, db.stageIncomingChanges(discard))
        val discardSeq = db.pendingIncoming().single().seq
        assertTrue(db.discardIncomingChange(discardSeq))
        assertEquals(0, db.pendingIncomingCount())
        assertFalse(db.accountsWithBalances().any { it.account.id == "remote-no" })
        // El hub puede reenviar la misma operación: descartarla es persistente.
        assertEquals(0, db.applyRemoteChanges(discard))
        assertEquals(0, db.stageIncomingChanges(discard))
    }
}
