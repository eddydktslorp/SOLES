package app.soles.mobile.core

import java.time.LocalDate
import java.time.YearMonth
import java.time.format.DateTimeFormatter
import java.util.Locale
import kotlin.math.abs

enum class TxKind(val wire: String) {
    Expense("expense"),
    Income("income"),
    Transfer("transfer");

    companion object {
        fun fromWire(value: String): TxKind = entries.firstOrNull { it.wire == value } ?: Expense
    }
}

data class Account(
    val id: String,
    val name: String,
    val kind: String,
    val currency: String,
    val openingBalanceMinor: Long,
    val archived: Boolean,
    val version: Int,
    val updatedAt: String,
    /** Lápida versionada: el borrado viaja por el hub como cualquier cambio. */
    val deleted: Boolean = false,
)

data class Category(
    val id: String,
    val name: String,
    val kind: String,
    val color: String,
    val version: Int,
    val updatedAt: String,
)

data class LedgerTransaction(
    val id: String,
    val kind: String,
    val amountMinor: Long,
    val currency: String,
    val accountId: String,
    val toAccountId: String?,
    val categoryId: String?,
    val note: String,
    val occurredOn: String,
    val createdAt: String,
    val updatedAt: String,
    val version: Int,
    val deleted: Boolean,
)

data class Budget(
    val id: String,
    val month: String,
    val categoryId: String,
    val limitMinor: Long,
    val currency: String,
    val version: Int,
    val updatedAt: String,
)

data class AccountBalance(val account: Account, val balanceMinor: Long)
data class CurrencyTotal(val currency: String, val balanceMinor: Long)
data class CashflowTotal(val currency: String, val incomeMinor: Long, val expenseMinor: Long)

data class TransactionView(
    val transaction: LedgerTransaction,
    val accountName: String,
    val toAccountName: String?,
    val categoryName: String?,
    val categoryColor: String?,
)

data class BudgetProgress(
    val id: String,
    val month: String,
    val categoryId: String,
    val categoryName: String,
    val categoryColor: String,
    val limitMinor: Long,
    val spentMinor: Long,
    val currency: String,
    val version: Int,
)

fun nowIso(): String = java.time.OffsetDateTime.now().format(DateTimeFormatter.ISO_OFFSET_DATE_TIME)
fun todayIso(): String = LocalDate.now().format(DateTimeFormatter.ISO_LOCAL_DATE)
fun currentMonth(): String = YearMonth.now().toString()

fun parseAmountToMinor(raw: String): Long? {
    val cleaned = raw.trim().replace(" ", "")
    if (cleaned.isEmpty() || cleaned.startsWith("-")) return null
    val normalized = if (cleaned.contains(',') && cleaned.contains('.')) {
        cleaned.replace(".", "").replace(',', '.')
    } else {
        cleaned.replace(',', '.')
    }
    if (!Regex("^\\d+(\\.\\d{1,2})?$").matches(normalized)) return null
    val parts = normalized.split('.')
    val whole = parts[0].toLongOrNull() ?: return null
    val cents = (parts.getOrNull(1).orEmpty()).padEnd(2, '0').toLongOrNull() ?: 0L
    val total = whole * 100L + cents
    return if (total > 0L) total else null
}

fun formatMinor(amountMinor: Long, currency: String): String {
    val negative = amountMinor < 0
    val absolute = abs(amountMinor)
    val whole = absolute / 100
    val cents = absolute % 100
    val grouped = String.format(Locale.US, "%,d", whole).replace(',', '.')
    val symbol = when (currency) {
        "PEN" -> "S/ "
        "USD" -> "US$ "
        "EUR" -> "€ "
        else -> ""
    }
    val number = "$grouped,${cents.toString().padStart(2, '0')}"
    return buildString {
        if (negative) append('-')
        if (symbol.isNotEmpty()) append(symbol).append(number) else append(number).append(' ').append(currency)
    }
}

fun monthLabel(month: String): String {
    val parsed = runCatching { YearMonth.parse(month) }.getOrNull() ?: return month
    val names = arrayOf("enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre")
    return "${names[parsed.monthValue - 1]} ${parsed.year}"
}

fun shortDate(value: String): String {
    val parsed = runCatching { LocalDate.parse(value) }.getOrNull() ?: return value
    val months = arrayOf("ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic")
    return "${parsed.dayOfMonth} ${months[parsed.monthValue - 1]}"
}

fun kindLabel(kind: String): String = when (kind) {
    "cash" -> "Efectivo"
    "bank" -> "Cuenta bancaria"
    "card" -> "Tarjeta"
    "savings" -> "Ahorros"
    else -> "Cuenta"
}
