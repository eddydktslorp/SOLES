package app.soles.mobile.data

import android.content.ContentValues
import android.content.Context
import android.database.Cursor
import android.database.sqlite.SQLiteDatabase
import android.database.sqlite.SQLiteOpenHelper
import app.soles.mobile.core.Account
import app.soles.mobile.core.AccountBalance
import app.soles.mobile.core.Budget
import app.soles.mobile.core.BudgetProgress
import app.soles.mobile.core.CashflowTotal
import app.soles.mobile.core.Category
import app.soles.mobile.core.CurrencyTotal
import app.soles.mobile.core.LedgerTransaction
import app.soles.mobile.core.TransactionView
import app.soles.mobile.core.TxKind
import app.soles.mobile.core.currentMonth
import app.soles.mobile.core.nowIso
import app.soles.mobile.core.todayIso
import app.soles.mobile.core.formatMinor
import org.json.JSONArray
import org.json.JSONObject
import java.time.LocalDate
import java.time.LocalDateTime
import java.time.format.DateTimeFormatter
import java.util.Locale
import java.util.UUID

/**
 * Persistencia local de SOLES. El esquema y las operaciones son deliberadamente
 * los mismos que usa `soles-core` en Rust para que el hub y Android hablen el
 * mismo protocolo JSON.
 */
data class PendingIncoming(val seq: Long, val entity: String, val label: String)

class LedgerDatabase(context: Context) : SQLiteOpenHelper(context.applicationContext, "soles.db", null, 3) {
    init {
        setWriteAheadLoggingEnabled(true)
    }

    override fun onConfigure(db: SQLiteDatabase) {
        db.setForeignKeyConstraintsEnabled(true)
    }

    override fun onCreate(db: SQLiteDatabase) {
        val schema = """
            CREATE TABLE meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
            CREATE TABLE accounts (
                id TEXT PRIMARY KEY, name TEXT NOT NULL, kind TEXT NOT NULL, currency TEXT NOT NULL,
                opening_balance_minor INTEGER NOT NULL DEFAULT 0, archived INTEGER NOT NULL DEFAULT 0,
                deleted INTEGER NOT NULL DEFAULT 0,
                version INTEGER NOT NULL DEFAULT 1, updated_at TEXT NOT NULL
            );
            CREATE TABLE categories (
                id TEXT PRIMARY KEY, name TEXT NOT NULL, kind TEXT NOT NULL, color TEXT NOT NULL,
                version INTEGER NOT NULL DEFAULT 1, updated_at TEXT NOT NULL
            );
            CREATE TABLE transactions (
                id TEXT PRIMARY KEY, kind TEXT NOT NULL CHECK(kind IN ('expense','income','transfer')),
                amount_minor INTEGER NOT NULL CHECK(amount_minor > 0), currency TEXT NOT NULL,
                account_id TEXT NOT NULL REFERENCES accounts(id), to_account_id TEXT REFERENCES accounts(id),
                category_id TEXT REFERENCES categories(id), note TEXT NOT NULL DEFAULT '',
                occurred_on TEXT NOT NULL, created_at TEXT NOT NULL, updated_at TEXT NOT NULL,
                version INTEGER NOT NULL DEFAULT 1, deleted INTEGER NOT NULL DEFAULT 0
            );
            CREATE INDEX idx_tx_date ON transactions(occurred_on DESC);
            CREATE INDEX idx_tx_account ON transactions(account_id);
            CREATE INDEX idx_tx_to_account ON transactions(to_account_id);
            CREATE INDEX idx_tx_category ON transactions(category_id);
            CREATE TABLE budgets (
                id TEXT PRIMARY KEY, month TEXT NOT NULL, category_id TEXT NOT NULL REFERENCES categories(id),
                limit_minor INTEGER NOT NULL CHECK(limit_minor > 0), currency TEXT NOT NULL,
                version INTEGER NOT NULL DEFAULT 1, updated_at TEXT NOT NULL,
                UNIQUE(month, category_id, currency)
            );
            CREATE TABLE outbox (
                seq INTEGER PRIMARY KEY AUTOINCREMENT, op_id TEXT NOT NULL UNIQUE, device_id TEXT NOT NULL,
                entity TEXT NOT NULL, entity_id TEXT NOT NULL, base_version INTEGER NOT NULL,
                new_version INTEGER NOT NULL, payload TEXT NOT NULL, created_at TEXT NOT NULL,
                synced INTEGER NOT NULL DEFAULT 0
            );
            CREATE INDEX idx_outbox_synced ON outbox(synced, seq);
            CREATE TABLE incoming (
                seq INTEGER PRIMARY KEY AUTOINCREMENT, op_id TEXT NOT NULL UNIQUE,
                entity TEXT NOT NULL, label TEXT NOT NULL, payload TEXT NOT NULL
            );
            """.trimIndent()
        for (statement in schema.split(';')) {
            if (statement.isNotBlank()) db.execSQL(statement)
        }
        ensureDefaults(db)
    }

    override fun onOpen(db: SQLiteDatabase) {
        ensureDefaults(db)
    }

    override fun onUpgrade(db: SQLiteDatabase, oldVersion: Int, newVersion: Int) {
        // La primera alpha no tenía lápidas de cuenta; las columnas con
        // DEFAULT mantienen intactos los datos existentes.
        if (oldVersion < 2) {
            db.execSQL("ALTER TABLE accounts ADD COLUMN deleted INTEGER NOT NULL DEFAULT 0")
        }
        if (oldVersion < 3) {
            db.execSQL(
                "CREATE TABLE IF NOT EXISTS incoming (" +
                    "seq INTEGER PRIMARY KEY AUTOINCREMENT, op_id TEXT NOT NULL UNIQUE, " +
                    "entity TEXT NOT NULL, label TEXT NOT NULL, payload TEXT NOT NULL)",
            )
        }
    }

    private fun ensureDefaults(db: SQLiteDatabase) {
        val categories = listOf(
            arrayOf("cat-exp-food", "Comida", "expense", "#E07A5F"),
            arrayOf("cat-exp-transport", "Transporte", "expense", "#3D8FA3"),
            arrayOf("cat-exp-home", "Hogar", "expense", "#B7791F"),
            arrayOf("cat-exp-fun", "Ocio", "expense", "#8B6FB0"),
            arrayOf("cat-exp-health", "Salud", "expense", "#C65D6F"),
            arrayOf("cat-exp-education", "Educación", "expense", "#4B8B6F"),
            arrayOf("cat-exp-other", "Otros gastos", "expense", "#6B7A8F"),
            arrayOf("cat-inc-salary", "Sueldo", "income", "#2F855A"),
            arrayOf("cat-inc-other", "Otros ingresos", "income", "#3D8FA3"),
        )
        for (category in categories) {
            db.execSQL(
                "INSERT OR IGNORE INTO categories (id,name,kind,color,version,updated_at) VALUES (?,?,?,?,1,?)",
                arrayOf<Any>(category[0], category[1], category[2], category[3], nowIso()),
            )
        }
        db.execSQL(
            "INSERT INTO meta (key,value) VALUES ('schema_version','3') " +
                "ON CONFLICT(key) DO UPDATE SET value=excluded.value",
        )
        val device = queryMeta(db, "device_id")
        if (device == null) {
            db.execSQL("INSERT OR IGNORE INTO meta (key,value) VALUES ('device_id',?)", arrayOf(UUID.randomUUID().toString()))
        }
        db.execSQL("INSERT OR IGNORE INTO meta (key,value) VALUES ('last_sync_seq','0')")
    }

    private fun queryMeta(db: SQLiteDatabase, key: String): String? =
        db.rawQuery("SELECT value FROM meta WHERE key=?", arrayOf(key)).use { c ->
            if (c.moveToFirst()) c.getString(0) else null
        }

    fun deviceId(): String = queryMeta(writableDatabase, "device_id") ?: ""
    fun lastSyncSeq(): Long = queryMeta(writableDatabase, "last_sync_seq")?.toLongOrNull() ?: 0L
    fun setLastSyncSeq(seq: Long) {
        writableDatabase.execSQL(
            "INSERT INTO meta (key,value) VALUES ('last_sync_seq',?) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            arrayOf(seq.toString()),
        )
    }
    fun lastChangesEtag(): String = queryMeta(writableDatabase, "changes_etag") ?: ""
    fun setLastChangesEtag(etag: String) {
        writableDatabase.execSQL(
            "INSERT INTO meta (key,value) VALUES ('changes_etag',?) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            arrayOf(etag),
        )
    }

    fun listCategories(): List<Category> {
        val result = mutableListOf<Category>()
        readableDatabase.rawQuery(
            "SELECT id,name,kind,color,version,updated_at FROM categories ORDER BY CASE kind WHEN 'expense' THEN 0 ELSE 1 END, rowid",
            null,
        ).use { c ->
            while (c.moveToNext()) {
                result += Category(c.getString(0), c.getString(1), c.getString(2), c.getString(3), c.getInt(4), c.getString(5))
            }
        }
        return result
    }

    fun accountsWithBalances(): List<AccountBalance> {
        val result = mutableListOf<AccountBalance>()
        readableDatabase.rawQuery(
            """
            SELECT a.id, a.name, a.kind, a.currency, a.opening_balance_minor, a.archived,
                   a.deleted, a.version, a.updated_at,
                   a.opening_balance_minor + COALESCE(SUM(
                     CASE
                       WHEN t.kind = 'income' AND t.account_id = a.id THEN t.amount_minor
                       WHEN t.kind = 'expense' AND t.account_id = a.id THEN -t.amount_minor
                       WHEN t.kind = 'transfer' AND t.account_id = a.id THEN -t.amount_minor
                       WHEN t.kind = 'transfer' AND t.to_account_id = a.id THEN t.amount_minor
                       ELSE 0
                     END
                   ), 0) AS balance_minor
            FROM accounts a
            LEFT JOIN transactions t ON (t.account_id = a.id OR t.to_account_id = a.id) AND t.deleted = 0
            WHERE a.archived = 0 AND a.deleted = 0
            GROUP BY a.id
            ORDER BY a.rowid
            """.trimIndent(),
            null,
        ).use { c ->
            while (c.moveToNext()) {
                val account = Account(
                    id = c.getString(0), name = c.getString(1), kind = c.getString(2), currency = c.getString(3),
                    openingBalanceMinor = c.getLong(4), archived = c.getInt(5) != 0,
                    deleted = c.getInt(6) != 0, version = c.getInt(7), updatedAt = c.getString(8),
                )
                result += AccountBalance(account, c.getLong(9))
            }
        }
        return result
    }

    fun netWorthByCurrency(accounts: List<AccountBalance> = accountsWithBalances()): List<CurrencyTotal> {
        val totals = linkedMapOf<String, Long>()
        for (item in accounts) {
            totals[item.account.currency] = (totals[item.account.currency] ?: 0L) + item.balanceMinor
        }
        return totals.map { CurrencyTotal(it.key, it.value) }.sortedBy { it.currency }
    }

    fun cashflow(month: String): List<CashflowTotal> {
        val result = mutableListOf<CashflowTotal>()
        readableDatabase.rawQuery(
            """
            SELECT t.currency,
                   COALESCE(SUM(CASE WHEN t.kind='income' THEN t.amount_minor ELSE 0 END),0),
                   COALESCE(SUM(CASE WHEN t.kind='expense' THEN t.amount_minor ELSE 0 END),0)
            FROM transactions t
            JOIN accounts a ON a.id=t.account_id AND a.deleted=0
            WHERE t.deleted=0 AND t.kind IN ('expense','income') AND substr(t.occurred_on,1,7)=?
            GROUP BY t.currency ORDER BY t.currency
            """.trimIndent(),
            arrayOf(month),
        ).use { c ->
            while (c.moveToNext()) result += CashflowTotal(c.getString(0), c.getLong(1), c.getLong(2))
        }
        return result
    }

    fun listTransactions(limit: Int = 300): List<TransactionView> {
        val result = mutableListOf<TransactionView>()
        readableDatabase.rawQuery(
            """
            SELECT t.id, t.kind, t.amount_minor, t.currency, t.account_id, t.to_account_id,
                   t.category_id, t.note, t.occurred_on, t.created_at, t.updated_at, t.version, t.deleted,
                   a.name, ta.name, c.name, c.color
            FROM transactions t
            JOIN accounts a ON a.id=t.account_id
            LEFT JOIN accounts ta ON ta.id=t.to_account_id
            LEFT JOIN categories c ON c.id=t.category_id
            WHERE t.deleted=0 AND a.deleted=0 AND (ta.id IS NULL OR ta.deleted=0)
            ORDER BY t.occurred_on DESC, t.created_at DESC LIMIT ?
            """.trimIndent(),
            arrayOf(limit.toString()),
        ).use { c ->
            while (c.moveToNext()) {
                val transaction = LedgerTransaction(
                    id = c.getString(0), kind = c.getString(1), amountMinor = c.getLong(2), currency = c.getString(3),
                    accountId = c.getString(4), toAccountId = if (c.isNull(5)) null else c.getString(5),
                    categoryId = if (c.isNull(6)) null else c.getString(6), note = c.getString(7), occurredOn = c.getString(8),
                    createdAt = c.getString(9), updatedAt = c.getString(10), version = c.getInt(11), deleted = c.getInt(12) != 0,
                )
                result += TransactionView(
                    transaction = transaction, accountName = c.getString(13),
                    toAccountName = if (c.isNull(14)) null else c.getString(14),
                    categoryName = if (c.isNull(15)) null else c.getString(15),
                    categoryColor = if (c.isNull(16)) null else c.getString(16),
                )
            }
        }
        return result
    }

    fun listBudgets(month: String? = null): List<BudgetProgress> {
        val result = mutableListOf<BudgetProgress>()
        val select = """
            SELECT b.id, b.month, b.category_id, c.name, c.color, b.limit_minor,
                   COALESCE((
                     SELECT SUM(t.amount_minor) FROM transactions t
                     WHERE t.deleted=0 AND t.kind='expense' AND t.category_id=b.category_id
                       AND substr(t.occurred_on,1,7)=b.month AND t.currency=b.currency
                       AND EXISTS (SELECT 1 FROM accounts a WHERE a.id=t.account_id AND a.deleted=0)
                    ),0), b.currency, b.version
            FROM budgets b JOIN categories c ON c.id=b.category_id
        """.trimIndent()
        val filter = if (month == null) "WHERE b.month IS NOT NULL" else "WHERE b.month = ?"
        readableDatabase.rawQuery(
            "$select $filter ORDER BY b.month DESC, c.name",
            if (month == null) null else arrayOf(month),
        ).use { c ->
            while (c.moveToNext()) {
                result += BudgetProgress(
                    c.getString(0), c.getString(1), c.getString(2), c.getString(3), c.getString(4),
                    c.getLong(5), c.getLong(6), c.getString(7), c.getInt(8),
                )
            }
        }
        return result
    }

    private fun validateAccountName(name: String) {
        require(name.trim().isNotEmpty() && name.trim().length <= 80) { "El nombre de la cuenta debe tener entre 1 y 80 caracteres" }
    }

    private fun validateCurrency(currency: String) {
        require(Regex("^[A-Z]{3}$").matches(currency)) { "La moneda debe ser un código ISO de tres letras, por ejemplo PEN o USD" }
    }

    private fun requireAccount(db: SQLiteDatabase, id: String): Account =
        getAccount(db, id) ?: throw IllegalArgumentException("Cuenta no encontrada")

    private fun getAccount(db: SQLiteDatabase, id: String): Account? =
        db.rawQuery("SELECT id,name,kind,currency,opening_balance_minor,archived,version,updated_at,deleted FROM accounts WHERE id=?", arrayOf(id)).use { c ->
            if (c.moveToFirst()) Account(
                c.getString(0), c.getString(1), c.getString(2), c.getString(3), c.getLong(4),
                c.getInt(5) != 0, c.getInt(6), c.getString(7), c.getInt(8) != 0,
            ) else null
        }

    private fun getCategory(db: SQLiteDatabase, id: String): Category? =
        db.rawQuery("SELECT id,name,kind,color,version,updated_at FROM categories WHERE id=?", arrayOf(id)).use { c ->
            if (c.moveToFirst()) Category(c.getString(0), c.getString(1), c.getString(2), c.getString(3), c.getInt(4), c.getString(5)) else null
        }

    private fun getTransaction(db: SQLiteDatabase, id: String): LedgerTransaction? =
        db.rawQuery(
            "SELECT id,kind,amount_minor,currency,account_id,to_account_id,category_id,note,occurred_on,created_at,updated_at,version,deleted FROM transactions WHERE id=?",
            arrayOf(id),
        ).use { c ->
            if (!c.moveToFirst()) null else LedgerTransaction(
                c.getString(0), c.getString(1), c.getLong(2), c.getString(3), c.getString(4),
                if (c.isNull(5)) null else c.getString(5), if (c.isNull(6)) null else c.getString(6),
                c.getString(7), c.getString(8), c.getString(9), c.getString(10), c.getInt(11), c.getInt(12) != 0,
            )
        }

    private fun jsonAccount(account: Account) = JSONObject()
        .put("id", account.id).put("name", account.name).put("kind", account.kind).put("currency", account.currency)
        .put("opening_balance_minor", account.openingBalanceMinor).put("archived", account.archived)
        .put("deleted", account.deleted)
        .put("version", account.version).put("updated_at", account.updatedAt)

    private fun jsonTransaction(t: LedgerTransaction) = JSONObject()
        .put("id", t.id).put("kind", t.kind).put("amount_minor", t.amountMinor).put("currency", t.currency)
        .put("account_id", t.accountId).put("to_account_id", t.toAccountId ?: JSONObject.NULL)
        .put("category_id", t.categoryId ?: JSONObject.NULL).put("note", t.note).put("occurred_on", t.occurredOn)
        .put("created_at", t.createdAt).put("updated_at", t.updatedAt).put("version", t.version).put("deleted", t.deleted)

    private fun jsonBudget(b: Budget) = JSONObject()
        .put("id", b.id).put("month", b.month).put("category_id", b.categoryId).put("limit_minor", b.limitMinor)
        .put("currency", b.currency).put("version", b.version).put("updated_at", b.updatedAt)

    private fun jsonCategory(c: Category) = JSONObject()
        .put("id", c.id).put("name", c.name).put("kind", c.kind).put("color", c.color)
        .put("version", c.version).put("updated_at", c.updatedAt)

    private fun logOutbox(
        db: SQLiteDatabase,
        entity: String,
        entityId: String,
        baseVersion: Int,
        newVersion: Int,
        payload: JSONObject,
        createdAt: String = nowIso(),
        opId: String = UUID.randomUUID().toString(),
        synced: Boolean = false,
    ) {
        val values = ContentValues().apply {
            put("op_id", opId)
            put("device_id", deviceId())
            put("entity", entity)
            put("entity_id", entityId)
            put("base_version", baseVersion)
            put("new_version", newVersion)
            put("payload", payload.toString())
            put("created_at", createdAt)
            put("synced", if (synced) 1 else 0)
        }
        db.insertOrThrow("outbox", null, values)
    }

    /**
     * Crea una categoría propia o devuelve la existente. Usa un id estable
     * derivado del nombre y del tipo para que dos equipos que escriben el
     * mismo nombre no la dupliquen al sincronizar con el hub.
     */
    fun createCategory(name: String, kind: String): Category {
        require(kind == "expense" || kind == "income") { "Tipo de categoría no válido" }
        val clean = name.trim().split(Regex("\\s+")).filter { it.isNotEmpty() }.joinToString(" ")
        require(clean.isNotEmpty() && clean.codePointCount(0, clean.length) <= 48) {
            "El nombre de la categoría debe tener entre 1 y 48 caracteres"
        }
        val folded = clean.lowercase(Locale.ROOT)
        listCategories().firstOrNull { it.kind == kind && it.name.lowercase(Locale.ROOT) == folded }?.let { return it }
        val hash = categoryHash(kind, folded)
        val prefix = if (kind == "expense") "exp" else "inc"
        val id = "cat-custom-$prefix-${String.format(Locale.US, "%016x", hash)}"
        val palette = listOf("#FF7E8C", "#9B8CFF", "#FFD166", "#5FD6A5", "#FF9F6E", "#7CC8FF")
        val color = palette[java.lang.Long.remainderUnsigned(hash, palette.size.toLong()).toInt()]
        val now = nowIso()
        val category = Category(id, clean, kind, color, 1, now)
        val db = writableDatabase
        var created = false
        db.beginTransaction()
        try {
            val rowId = db.insertWithOnConflict(
                "categories", null,
                ContentValues().apply {
                    put("id", category.id); put("name", category.name); put("kind", category.kind)
                    put("color", category.color); put("version", 1); put("updated_at", now)
                },
                SQLiteDatabase.CONFLICT_IGNORE,
            )
            if (rowId != -1L) {
                logOutbox(db, "category", category.id, 0, 1, jsonCategory(category), now)
                created = true
                db.setTransactionSuccessful()
            }
        } finally {
            db.endTransaction()
        }
        return if (created) category else (getCategory(db, id) ?: error("No se pudo recuperar la categoría"))
    }

    fun createAccount(name: String, kind: String, currency: String, openingBalanceMinor: Long): Account {
        val cleanName = name.trim()
        validateAccountName(cleanName)
        require(kind in setOf("cash", "bank", "card", "savings")) { "Tipo de cuenta no válido" }
        val cleanCurrency = currency.trim().uppercase(Locale.ROOT)
        validateCurrency(cleanCurrency)
        val now = nowIso()
        val account = Account(UUID.randomUUID().toString(), cleanName, kind, cleanCurrency, openingBalanceMinor, false, 1, now, false)
        val db = writableDatabase
        db.beginTransaction()
        try {
            db.insertOrThrow("accounts", null, ContentValues().apply {
                put("id", account.id); put("name", account.name); put("kind", account.kind); put("currency", account.currency)
                put("opening_balance_minor", account.openingBalanceMinor); put("archived", 0); put("deleted", 0)
                put("version", 1); put("updated_at", now)
            })
            logOutbox(db, "account", account.id, 0, 1, jsonAccount(account), now)
            db.setTransactionSuccessful()
        } finally {
            db.endTransaction()
        }
        return account
    }

    fun addTransaction(
        kind: TxKind,
        amountMinor: Long,
        accountId: String,
        toAccountId: String?,
        categoryId: String?,
        note: String,
        occurredOn: String,
    ): LedgerTransaction {
        require(amountMinor > 0) { "El importe debe ser mayor que cero" }
        require(runCatching { LocalDate.parse(occurredOn) }.isSuccess) { "La fecha debe tener formato YYYY-MM-DD" }
        val cleanNote = note.trim()
        require(cleanNote.length <= 500) { "La nota no puede superar 500 caracteres" }
        val db = writableDatabase
        val account = requireAccount(db, accountId)
        require(!account.deleted) { "La cuenta fue eliminada" }
        require(!account.archived) { "La cuenta está archivada" }
        val targetId: String?
        val categoryForSave: String?
        when (kind) {
            TxKind.Transfer -> {
                targetId = toAccountId?.takeIf { it.isNotBlank() } ?: throw IllegalArgumentException("Elige la cuenta de destino")
                require(targetId != accountId) { "La cuenta de destino debe ser distinta" }
                val target = requireAccount(db, targetId)
                require(!target.deleted) { "La cuenta de destino fue eliminada" }
                require(!target.archived) { "La cuenta de destino está archivada" }
                require(target.currency == account.currency) { "Por ahora las transferencias deben ser entre cuentas de la misma moneda" }
                categoryForSave = null
            }
            TxKind.Expense, TxKind.Income -> {
                targetId = null
                categoryForSave = categoryId?.takeIf { it.isNotBlank() } ?: throw IllegalArgumentException("Elige una categoría")
                val category = getCategory(db, categoryForSave) ?: throw IllegalArgumentException("Categoría no encontrada")
                require(category.kind == kind.wire) { "La categoría no corresponde al tipo de movimiento" }
            }
        }
        val now = nowIso()
        val transaction = LedgerTransaction(
            UUID.randomUUID().toString(), kind.wire, amountMinor, account.currency, accountId, targetId,
            categoryForSave, cleanNote, occurredOn, now, now, 1, false,
        )
        db.beginTransaction()
        try {
            db.insertOrThrow("transactions", null, ContentValues().apply {
                put("id", transaction.id); put("kind", transaction.kind); put("amount_minor", transaction.amountMinor)
                put("currency", transaction.currency); put("account_id", transaction.accountId)
                put("to_account_id", transaction.toAccountId); put("category_id", transaction.categoryId)
                put("note", transaction.note); put("occurred_on", transaction.occurredOn)
                put("created_at", transaction.createdAt); put("updated_at", transaction.updatedAt); put("version", 1); put("deleted", 0)
            })
            logOutbox(db, "transaction", transaction.id, 0, 1, jsonTransaction(transaction), now)
            db.setTransactionSuccessful()
        } finally {
            db.endTransaction()
        }
        return transaction
    }

    fun deleteTransaction(id: String) {
        val db = writableDatabase
        val current = getTransaction(db, id) ?: throw IllegalArgumentException("Movimiento no encontrado")
        if (current.deleted) return
        val updated = current.copy(deleted = true, version = current.version + 1, updatedAt = nowIso())
        db.beginTransaction()
        try {
            db.update("transactions", ContentValues().apply { put("deleted", 1); put("version", updated.version); put("updated_at", updated.updatedAt) }, "id=?", arrayOf(id))
            logOutbox(db, "transaction", id, current.version, updated.version, jsonTransaction(updated), updated.updatedAt)
            db.setTransactionSuccessful()
        } finally {
            db.endTransaction()
        }
    }

    /**
     * Retira una cuenta y todos sus movimientos activos con lápidas versionadas.
     * El orden es importante: primero los movimientos y después la cuenta, para
     * que un corte a mitad de camino nunca deje gastos sin cuenta visible.
     */
    fun deleteAccount(id: String): Int {
        val db = writableDatabase
        val account = requireAccount(db, id)
        if (account.deleted) return 0
        val now = nowIso()
        db.beginTransaction()
        try {
            val moved = tombstoneTransactionsForAccount(db, id, now, synced = false)
            val updated = account.copy(deleted = true, version = account.version + 1, updatedAt = now)
            db.update(
                "accounts",
                ContentValues().apply {
                    put("deleted", 1); put("version", updated.version); put("updated_at", updated.updatedAt)
                },
                "id=?", arrayOf(id),
            )
            logOutbox(db, "account", id, account.version, updated.version, jsonAccount(updated), now)
            db.setTransactionSuccessful()
            return moved
        } finally {
            db.endTransaction()
        }
    }

    /** Movimientos activos que saldrían en cascada si se elimina la cuenta. */
    fun accountTransactionCount(accountId: String): Int = readableDatabase.rawQuery(
        "SELECT COUNT(*) FROM transactions WHERE deleted=0 AND (account_id=? OR to_account_id=?)",
        arrayOf(accountId, accountId),
    ).use { cursor -> if (cursor.moveToFirst()) cursor.getInt(0) else 0 }

    /** Debe llamarse dentro de una transacción ya abierta. */
    private fun tombstoneTransactionsForAccount(
        db: SQLiteDatabase,
        accountId: String,
        now: String,
        synced: Boolean,
    ): Int {
        val ids = mutableListOf<String>()
        db.rawQuery(
            "SELECT id FROM transactions WHERE deleted=0 AND (account_id=? OR to_account_id=?) ORDER BY created_at",
            arrayOf(accountId, accountId),
        ).use { c -> while (c.moveToNext()) ids += c.getString(0) }
        var moved = 0
        for (id in ids) {
            val current = getTransaction(db, id) ?: continue
            if (current.deleted) continue
            val updated = current.copy(deleted = true, version = current.version + 1, updatedAt = now)
            db.update(
                "transactions",
                ContentValues().apply { put("deleted", 1); put("version", updated.version); put("updated_at", now) },
                "id=?", arrayOf(id),
            )
            logOutbox(
                db, "transaction", id, current.version, updated.version, jsonTransaction(updated),
                createdAt = now, synced = synced,
            )
            moved++
        }
        return moved
    }

    fun setBudget(month: String, categoryId: String, limitMinor: Long, currency: String): Budget {
        require(Regex("^\\d{4}-\\d{2}$").matches(month) && runCatching { java.time.YearMonth.parse(month) }.isSuccess) { "El mes debe tener formato YYYY-MM" }
        require(limitMinor > 0) { "El límite debe ser mayor que cero" }
        val cleanCurrency = currency.trim().uppercase(Locale.ROOT)
        validateCurrency(cleanCurrency)
        val db = writableDatabase
        val category = getCategory(db, categoryId) ?: throw IllegalArgumentException("Categoría no encontrada")
        require(category.kind == "expense") { "El presupuesto debe usar una categoría de gasto" }
        val existing = db.rawQuery("SELECT id,version FROM budgets WHERE month=? AND category_id=? AND currency=?", arrayOf(month, categoryId, cleanCurrency)).use { c ->
            if (c.moveToFirst()) c.getString(0) to c.getInt(1) else null
        }
        val now = nowIso()
        val budget = if (existing == null) {
            // El mes, la categoría y la moneda forman la identidad del
            // presupuesto. Un id determinista hace que dos dispositivos que
            // crean el mismo presupuesto converjan sin duplicados.
            Budget("budget:$month:$categoryId:$cleanCurrency", month, categoryId, limitMinor, cleanCurrency, 1, now)
        } else Budget(existing.first, month, categoryId, limitMinor, cleanCurrency, existing.second + 1, now)
        db.beginTransaction()
        try {
            if (existing == null) {
                db.insertOrThrow("budgets", null, ContentValues().apply {
                    put("id", budget.id); put("month", budget.month); put("category_id", budget.categoryId)
                    put("limit_minor", budget.limitMinor); put("currency", budget.currency); put("version", 1); put("updated_at", budget.updatedAt)
                })
                logOutbox(db, "budget", budget.id, 0, 1, jsonBudget(budget), now)
            } else {
                db.update("budgets", ContentValues().apply { put("limit_minor", budget.limitMinor); put("version", budget.version); put("updated_at", now) }, "id=?", arrayOf(budget.id))
                logOutbox(db, "budget", budget.id, budget.version - 1, budget.version, jsonBudget(budget), now)
            }
            db.setTransactionSuccessful()
        } finally {
            db.endTransaction()
        }
        return budget
    }

    fun seedDemo(): Boolean {
        if (accountsWithBalances().isNotEmpty()) return false
        val today = LocalDate.now()
        fun day(d: Int): String = LocalDate.of(today.year, today.month, d.coerceIn(1, today.dayOfMonth)).toString()
        val cash = createAccount("Efectivo", "cash", "PEN", 25000)
        val main = createAccount("Cuenta principal", "bank", "PEN", 185000)
        createAccount("Ahorros", "savings", "USD", 80000)
        addTransaction(TxKind.Income, 285000, main.id, null, "cat-inc-salary", "Sueldo del mes", day(1))
        addTransaction(TxKind.Expense, 95000, main.id, null, "cat-exp-home", "Alquiler", day(2))
        addTransaction(TxKind.Expense, 18450, main.id, null, "cat-exp-food", "Supermercado", day(3))
        addTransaction(TxKind.Expense, 4800, cash.id, null, "cat-exp-transport", "Metro y bus", day(4))
        addTransaction(TxKind.Expense, 3200, cash.id, null, "cat-exp-fun", "Café y cine", day(5))
        addTransaction(TxKind.Transfer, 20000, main.id, cash.id, null, "Retiro para la semana", day(5))
        addTransaction(TxKind.Income, 12000, cash.id, null, "cat-inc-other", "Venta de usados", day(6))
        addTransaction(TxKind.Expense, 1250, cash.id, null, "cat-exp-food", "Menú del día", day(7))
        val month = currentMonth()
        setBudget(month, "cat-exp-food", 60000, "PEN")
        setBudget(month, "cat-exp-transport", 18000, "PEN")
        setBudget(month, "cat-exp-fun", 20000, "PEN")
        return true
    }

    fun exportCsv(): String {
        fun esc(value: String): String = "\"" + value.replace("\"", "\"\"") + "\""
        val builder = StringBuilder("id,fecha,tipo,importe,moneda,cuenta,cuenta_destino,categoria,nota,version\n")
        for (view in listTransactions(100000)) {
            val t = view.transaction
            val amount = String.format(Locale.US, "%d.%02d", t.amountMinor / 100, t.amountMinor % 100)
            builder.append(listOf(
                esc(t.id), esc(t.occurredOn), esc(t.kind), amount, esc(t.currency), esc(view.accountName),
                esc(view.toAccountName.orEmpty()), esc(view.categoryName.orEmpty()), esc(t.note), t.version.toString(),
            ).joinToString(",")).append('\n')
        }
        return builder.toString()
    }

    fun pendingOps(): JSONArray {
        val json = JSONArray()
        readableDatabase.rawQuery(
            "SELECT op_id,entity,entity_id,base_version,new_version,payload,created_at FROM outbox WHERE synced=0 ORDER BY seq",
            null,
        ).use { c ->
            while (c.moveToNext()) {
                json.put(JSONObject().put("op_id", c.getString(0)).put("entity", c.getString(1)).put("entity_id", c.getString(2))
                    .put("base_version", c.getInt(3)).put("new_version", c.getInt(4)).put("payload", JSONObject(c.getString(5))).put("created_at", c.getString(6)))
            }
        }
        return json
    }

    fun markOpsSynced(opIds: List<String>) {
        if (opIds.isEmpty()) return
        val db = writableDatabase
        db.beginTransaction()
        try {
            for (id in opIds) db.execSQL("UPDATE outbox SET synced=1 WHERE op_id=?", arrayOf(id))
            db.setTransactionSuccessful()
        } finally {
            db.endTransaction()
        }
    }

    private fun opsExists(db: SQLiteDatabase, opId: String): Boolean =
        db.rawQuery("SELECT 1 FROM outbox WHERE op_id=? LIMIT 1", arrayOf(opId)).use { it.moveToFirst() }

    private fun currentVersion(db: SQLiteDatabase, entity: String, id: String): Int {
        val table = when (entity) {
            "account" -> "accounts"; "transaction" -> "transactions"; "budget" -> "budgets"
            "category" -> "categories"; else -> return 0
        }
        return db.rawQuery("SELECT version FROM $table WHERE id=?", arrayOf(id)).use { c -> if (c.moveToFirst()) c.getInt(0) else 0 }
    }

    fun applyRemoteChanges(changes: JSONArray): Int {
        val db = writableDatabase
        var applied = 0
        for (i in 0 until changes.length()) {
            val change = changes.getJSONObject(i)
            val opId = change.getString("op_id")
            if (opsExists(db, opId)) continue
            val entity = change.getString("entity")
            val entityId = change.getString("entity_id")
            val newVersion = change.getInt("new_version")
            if (newVersion <= currentVersion(db, entity, entityId)) continue
            val payload = change.getJSONObject("payload")
            db.beginTransaction()
            try {
                upsertPayload(db, entity, payload)
                logOutbox(
                    db, entity, entityId, change.getInt("base_version"), newVersion, payload,
                    createdAt = change.optString("created_at", nowIso()), opId = opId, synced = true,
                )
                if (entity == "account" && payload.optBoolean("deleted")) {
                    tombstoneTransactionsForAccount(
                        db, entityId, change.optString("created_at", nowIso()), synced = true,
                    )
                }
                db.setTransactionSuccessful()
                applied++
            } finally {
                db.endTransaction()
            }
        }
        return applied
    }

    private fun incomingLabel(entity: String, payload: JSONObject): String = when (entity) {
        "account" -> "Cuenta · ${payload.optString("name", "sin nombre")}"
        "transaction" -> "Movimiento · ${payload.optString("note", "sin nota")}"
        "category" -> "Categoría · ${payload.optString("name", "sin nombre")}"
        "budget" -> "Presupuesto · ${payload.optString("month", "sin mes")}"
        else -> entity
    }

    /**
     * Guarda cambios entrantes para que la persona decida con Guardar o
     * Descartar. El cursor del hub avanza, así que los pendientes sobreviven
     * aunque se cierre la app. Descartar registra el op_id como aplicado para
     * que un reenvío del hub no lo resucite.
     */
    fun stageIncomingChanges(changes: JSONArray): Int {
        val db = writableDatabase
        var staged = 0
        db.beginTransaction()
        try {
            for (i in 0 until changes.length()) {
                val change = changes.getJSONObject(i)
                val opId = change.getString("op_id")
                val entity = change.getString("entity")
                val entityId = change.getString("entity_id")
                if (opsExists(db, opId)) continue
                if (change.getInt("new_version") <= currentVersion(db, entity, entityId)) continue
                val payload = change.getJSONObject("payload")
                val row = ContentValues().apply {
                    put("op_id", opId)
                    put("entity", entity)
                    put("label", incomingLabel(entity, payload))
                    put("payload", change.toString())
                }
                if (db.insertWithOnConflict("incoming", null, row, SQLiteDatabase.CONFLICT_IGNORE) != -1L) staged++
            }
            db.setTransactionSuccessful()
        } finally {
            db.endTransaction()
        }
        return staged
    }

    fun pendingIncoming(limit: Int = 20): List<PendingIncoming> {
        val list = mutableListOf<PendingIncoming>()
        readableDatabase.rawQuery("SELECT seq,entity,label FROM incoming ORDER BY seq LIMIT ?", arrayOf(limit.toString())).use { c ->
            while (c.moveToNext()) list.add(PendingIncoming(c.getLong(0), c.getString(1), c.getString(2)))
        }
        return list
    }

    fun pendingIncomingCount(): Int =
        readableDatabase.rawQuery("SELECT COUNT(*) FROM incoming", null).use { if (it.moveToFirst()) it.getInt(0) else 0 }

    fun acceptIncomingChange(seq: Long): Int {
        val change = readableDatabase.rawQuery("SELECT payload FROM incoming WHERE seq=?", arrayOf(seq.toString())).use { c ->
            if (c.moveToFirst()) JSONObject(c.getString(0)) else return 0
        }
        val applied = applyRemoteChanges(JSONArray().put(change))
        writableDatabase.delete("incoming", "seq=?", arrayOf(seq.toString()))
        return applied
    }

    fun discardIncomingChange(seq: Long): Boolean {
        val db = writableDatabase
        db.beginTransaction()
        try {
            val change = db.rawQuery("SELECT payload FROM incoming WHERE seq=?", arrayOf(seq.toString())).use { c ->
                if (c.moveToFirst()) JSONObject(c.getString(0)) else null
            } ?: return false
            val opId = change.getString("op_id")
            if (!opsExists(db, opId)) {
                val entity = change.getString("entity")
                val payload = change.getJSONObject("payload")
                logOutbox(
                    db, entity, change.getString("entity_id"), change.optInt("base_version", 0),
                    change.getInt("new_version"), payload, createdAt = change.optString("created_at", nowIso()),
                    opId = opId, synced = true,
                )
            }
            db.delete("incoming", "seq=?", arrayOf(seq.toString()))
            db.setTransactionSuccessful()
            return true
        } finally {
            db.endTransaction()
        }
    }

    private fun nullableText(payload: JSONObject, key: String): String? =
        if (payload.isNull(key)) null else payload.optString(key).takeIf { it.isNotEmpty() }

    private fun upsertPayload(db: SQLiteDatabase, entity: String, payload: JSONObject) {
        when (entity) {
            "account" -> {
                require(payload.getString("id").isNotEmpty() && payload.getString("name").isNotBlank()) { "Payload de cuenta inválido" }
                validateCurrency(payload.getString("currency"))
                val values = ContentValues().apply {
                    put("id", payload.getString("id")); put("name", payload.getString("name")); put("kind", payload.getString("kind"))
                    put("currency", payload.getString("currency")); put("opening_balance_minor", payload.getLong("opening_balance_minor"))
                    put("archived", if (payload.optBoolean("archived")) 1 else 0)
                    put("deleted", if (payload.optBoolean("deleted")) 1 else 0)
                    put("version", payload.getInt("version")); put("updated_at", payload.getString("updated_at"))
                }
                // update + insert (no REPLACE): así no se borra la fila padre
                // que referencian los movimientos ni cambia su posición.
                if (db.update("accounts", values, "id=?", arrayOf(payload.getString("id"))) == 0) {
                    db.insertOrThrow("accounts", null, values)
                }
            }
            "transaction" -> {
                require(payload.getLong("amount_minor") > 0) { "Payload de movimiento inválido" }
                db.insertWithOnConflict("transactions", null, ContentValues().apply {
                    put("id", payload.getString("id")); put("kind", payload.getString("kind")); put("amount_minor", payload.getLong("amount_minor"))
                    put("currency", payload.getString("currency")); put("account_id", payload.getString("account_id"))
                    put("to_account_id", nullableText(payload, "to_account_id")); put("category_id", nullableText(payload, "category_id"))
                    put("note", payload.optString("note")); put("occurred_on", payload.getString("occurred_on"))
                    put("created_at", payload.getString("created_at")); put("updated_at", payload.getString("updated_at"))
                    put("version", payload.getInt("version")); put("deleted", if (payload.optBoolean("deleted")) 1 else 0)
                }, SQLiteDatabase.CONFLICT_REPLACE)
            }
            "budget" -> {
                require(payload.getLong("limit_minor") > 0) { "Payload de presupuesto inválido" }
                db.insertWithOnConflict("budgets", null, ContentValues().apply {
                    put("id", payload.getString("id")); put("month", payload.getString("month")); put("category_id", payload.getString("category_id"))
                    put("limit_minor", payload.getLong("limit_minor")); put("currency", payload.getString("currency"))
                    put("version", payload.getInt("version")); put("updated_at", payload.getString("updated_at"))
                }, SQLiteDatabase.CONFLICT_REPLACE)
            }
            "category" -> {
                val id = payload.getString("id")
                val name = payload.getString("name").trim()
                require(id.isNotEmpty() && name.isNotEmpty() && payload.getInt("version") > 0) { "Payload de categoría inválido" }
                require(payload.getString("kind") in setOf("expense", "income")) { "Payload de categoría inválido" }
                val values = ContentValues().apply {
                    put("id", id); put("name", name); put("kind", payload.getString("kind"))
                    put("color", payload.optString("color", "#9B8CFF")); put("version", payload.getInt("version"))
                    put("updated_at", payload.getString("updated_at"))
                }
                if (db.update("categories", values, "id=?", arrayOf(id)) == 0) db.insertOrThrow("categories", null, values)
            }
            else -> throw IllegalArgumentException("Entidad no sincronizable: $entity")
        }
    }

    private fun categoryHash(kind: String, foldedName: String): Long {
        val bytes = "$kind\u0000$foldedName".toByteArray(Charsets.UTF_8)
        var hash = -3750763034362895579L // FNV-1a 64 bits, igual que soles-core.
        for (byte in bytes) {
            hash = hash xor (byte.toLong() and 0xffL)
            hash *= 0x100000001b3L
        }
        return hash
    }

    /** Bombea un movimiento de ejemplo adicional, útil para probar pull desde el hub. */
    fun addSyncedMarker(name: String): Account = createAccount(name, "cash", "PEN", 0)
}
