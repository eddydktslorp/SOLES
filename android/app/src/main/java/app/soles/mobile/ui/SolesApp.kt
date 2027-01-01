@file:OptIn(ExperimentalLayoutApi::class)

package app.soles.mobile.ui

import android.Manifest
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.systemBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.AccountBalanceWallet
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.CloudSync
import androidx.compose.material.icons.rounded.DeleteOutline
import androidx.compose.material.icons.rounded.FileDownload
import androidx.compose.material.icons.rounded.Home
import androidx.compose.material.icons.rounded.ReceiptLong
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material.icons.rounded.Settings
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Badge
import androidx.compose.material3.BadgedBox
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.NavigationBarItemDefaults
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import androidx.core.content.FileProvider
import app.soles.mobile.BuildConfig
import app.soles.mobile.R
import app.soles.mobile.core.AccountBalance
import app.soles.mobile.core.BudgetProgress
import app.soles.mobile.core.CashflowTotal
import app.soles.mobile.core.Category
import app.soles.mobile.core.CurrencyTotal
import app.soles.mobile.core.TransactionView
import app.soles.mobile.core.TxKind
import app.soles.mobile.core.currentMonth
import app.soles.mobile.core.formatMinor
import app.soles.mobile.core.kindLabel
import app.soles.mobile.core.monthLabel
import app.soles.mobile.core.parseAmountToMinor
import app.soles.mobile.core.shortDate
import app.soles.mobile.core.todayIso
import app.soles.mobile.data.LedgerDatabase
import app.soles.mobile.data.PendingIncoming
import app.soles.mobile.data.SolesUpdateManager
import app.soles.mobile.data.SyncClient
import app.soles.mobile.data.SyncNotifier
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.io.File
import java.time.LocalDateTime
import java.time.format.DateTimeFormatter
import java.util.Locale
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.sin

private data class SolesData(
    val accounts: List<AccountBalance>,
    val transactions: List<TransactionView>,
    val categories: List<Category>,
    val budgets: List<BudgetProgress>,
    val cashflow: List<CashflowTotal>,
    val netWorth: List<CurrencyTotal>,
    val syncSeq: Long,
    val pendingIncoming: List<PendingIncoming>,
)

private fun loadData(db: LedgerDatabase): SolesData {
    val month = currentMonth()
    val accounts = db.accountsWithBalances()
    return SolesData(
        accounts = accounts,
        transactions = db.listTransactions(250),
        categories = db.listCategories(),
        budgets = db.listBudgets(month),
        cashflow = db.cashflow(month),
        netWorth = db.netWorthByCurrency(accounts),
        syncSeq = db.lastSyncSeq(),
        pendingIncoming = db.pendingIncoming(20),
    )
}

private data class NavTab(val label: String, val icon: ImageVector)

@Composable
fun SolesApp(db: LedgerDatabase) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val prefs = remember { context.getSharedPreferences("soles_prefs", Context.MODE_PRIVATE) }
    var refreshKey by remember { mutableIntStateOf(0) }
    val data = remember(refreshKey) { loadData(db) }
    var selectedTab by rememberSaveable { mutableIntStateOf(0) }
    var showTransaction by remember { mutableStateOf(false) }
    var showAccount by remember { mutableStateOf(false) }
    var showBudget by remember { mutableStateOf(false) }
    var accountToDelete by remember { mutableStateOf<AccountBalance?>(null) }
    var toast by remember { mutableStateOf<String?>(null) }
    val refresh = { refreshKey++ }
    val tabs = listOf(
        NavTab("Inicio", Icons.Rounded.Home),
        NavTab("Movimientos", Icons.Rounded.ReceiptLong),
        NavTab("Plan", Icons.Rounded.AccountBalanceWallet),
        NavTab("Ajustes", Icons.Rounded.Settings),
    )
    val openTransaction = {
        toast = null
        if (data.accounts.isEmpty()) showAccount = true else showTransaction = true
    }
    Scaffold(
        containerColor = SolesBg,
        topBar = { SolesTopBar() },
        bottomBar = {
            NavigationBar(containerColor = SolesSurface, tonalElevation = 0.dp) {
                tabs.forEachIndexed { index, tab ->
                    NavigationBarItem(
                        selected = selectedTab == index,
                        onClick = { selectedTab = index; toast = null },
                        icon = {
                            if (index == 3 && data.pendingIncoming.isNotEmpty()) {
                                BadgedBox(badge = { Badge { Text(data.pendingIncoming.size.toString()) } }) {
                                    Icon(tab.icon, contentDescription = tab.label)
                                }
                            } else {
                                Icon(tab.icon, contentDescription = tab.label)
                            }
                        },
                        label = { Text(tab.label, fontFamily = SolesBody, fontSize = 11.sp, fontWeight = FontWeight.SemiBold) },
                        colors = NavigationBarItemDefaults.colors(
                            selectedIconColor = SolesAccentInk,
                            selectedTextColor = SolesAccent,
                            indicatorColor = SolesAccent,
                            unselectedIconColor = SolesMuted,
                            unselectedTextColor = SolesMuted,
                        ),
                    )
                }
            }
        },
    ) { padding ->
        Box(Modifier.fillMaxSize().padding(padding)) {
            when (selectedTab) {
                0 -> HomeScreen(
                    data = data,
                    onAddTransaction = openTransaction,
                    onAddAccount = { showAccount = true },
                    onDeleteAccount = { accountToDelete = it },
                    onSeedDemo = {
                        if (db.seedDemo()) { refresh(); toast = "Datos de ejemplo cargados" } else toast = "Ya tienes cuentas"
                    },
                    onSeeAll = { selectedTab = 1 },
                )
                1 -> MovementsScreen(data, onAddTransaction = openTransaction)
                2 -> PlanScreen(data, onAddBudget = { showBudget = true })
                else -> SettingsScreen(
                    db = db,
                    data = data,
                    hubUrl = prefs.getString("hub_url", "http://10.0.2.2:8787") ?: "http://10.0.2.2:8787",
                    hubToken = prefs.getString("hub_token", "") ?: "",
                    initialMessage = prefs.getString("last_sync_message", "") ?: "",
                    onSaveHub = { url, token ->
                        prefs.edit().putString("hub_url", url).putString("hub_token", token).apply()
                    },
                    syncing = false,
                    syncNow = { url, token, onProgress, onResult ->
                        prefs.edit().putString("hub_url", url).putString("hub_token", token).apply()
                        onProgress()
                        scope.launch {
                            val result = withContext(Dispatchers.IO) {
                                runCatching {
                                    SyncClient.sync(
                                        db, url, token,
                                        prefs.getString("incoming_policy", "auto") ?: "auto",
                                    )
                                }
                            }
                            result.onSuccess { summary ->
                                fun count(n: Int, singular: String, plural: String) =
                                    if (n == 1) "1 $singular" else "$n $plural"
                                val sent = count(summary.sent, "enviado", "enviados")
                                val received = count(summary.received, "recibido", "recibidos")
                                val conflicts = count(summary.conflicts, "conflicto requiere", "conflictos requieren")
                                val message = if (summary.pending > 0) {
                                    val waiting = count(summary.pending, "cambio espera", "cambios esperan")
                                    "Sincronizado: $sent. $waiting tu decisión en Ajustes."
                                } else if (summary.conflicts > 0) {
                                    "Sincronizado: $sent, $received. $conflicts revisión."
                                } else if (summary.sent == 0 && summary.received == 0) {
                                    "Todo al día. No hay cambios pendientes."
                                } else {
                                    "Sincronizado: $sent, $received."
                                }
                                prefs.edit().putString("last_sync_message", message).apply()
                                onResult(message, false)
                                if (summary.pending > 0 && !SyncNotifier.isAppVisible()) {
                                    SyncNotifier.notifyPending(context, summary.pending)
                                }
                                refresh()
                            }.onFailure { error ->
                                val message = error.message ?: "No se pudo sincronizar"
                                prefs.edit().putString("last_sync_message", "Error: $message").apply()
                                onResult("Error: $message", true)
                            }
                        }
                    },
                    onExportCsv = {
                        runCatching { shareCsv(context, db) }.fold(
                            onSuccess = { file -> toast = "CSV listo: ${file.name}" },
                            onFailure = { error -> toast = "No se pudo exportar: ${error.message}" },
                        )
                    },
                    onSeedDemo = {
                        if (db.seedDemo()) { refresh(); toast = "Datos de ejemplo cargados" } else toast = "Ya tienes cuentas"
                    },
                    incomingPolicy = prefs.getString("incoming_policy", "auto") ?: "auto",
                    pendingIncoming = data.pendingIncoming,
                    onIncomingPolicyChange = { policy ->
                        prefs.edit().putString("incoming_policy", policy).apply()
                    },
                    onIncomingChanged = { refresh() },
                )
            }
            toast?.let { message ->
                Surface(
                    color = SolesSurface2,
                    shape = RoundedCornerShape(50),
                    border = BorderStroke(1.dp, SolesBorder),
                    modifier = Modifier.align(Alignment.BottomCenter).padding(horizontal = 18.dp, vertical = 12.dp),
                ) { Text(message, color = SolesInk, fontFamily = SolesBody, fontWeight = FontWeight.SemiBold, fontSize = 12.sp, modifier = Modifier.padding(horizontal = 16.dp, vertical = 10.dp)) }
            }
        }
    }
    if (showTransaction) {
        TransactionDialog(
            data = data,
            onDismiss = { showTransaction = false },
            onSave = { kind, amount, accountId, toAccountId, categoryId, note, date ->
                try {
                    db.addTransaction(kind, amount, accountId, toAccountId, categoryId, note, date)
                    refresh(); null
                } catch (error: Exception) { error.message ?: "No se pudo guardar el movimiento" }
            },
            onCreateCategory = { name, kind ->
                runCatching { db.createCategory(name, kind) }.also { if (it.isSuccess) refresh() }
            },
        )
    }
    if (showAccount) {
        AccountDialog(
            onDismiss = { showAccount = false },
            onSave = { name, kind, currency, opening ->
                try { db.createAccount(name, kind, currency, opening); refresh(); null }
                catch (error: Exception) { error.message ?: "No se pudo crear la cuenta" }
            },
        )
    }
    accountToDelete?.let { doomed ->
        val transactionCount = remember(refreshKey, doomed.account.id) { db.accountTransactionCount(doomed.account.id) }
        AccountDeleteDialog(
            account = doomed,
            transactionCount = transactionCount,
            onDismiss = { accountToDelete = null },
            onConfirm = {
                runCatching { db.deleteAccount(doomed.account.id) }
                    .fold(
                        onSuccess = { deleted ->
                            accountToDelete = null
                            refresh()
                            toast = when (deleted) {
                                0 -> "Cuenta eliminada"
                                1 -> "Cuenta eliminada · 1 movimiento"
                                else -> "Cuenta eliminada · $deleted movimientos"
                            }
                            null
                        },
                        onFailure = { error -> error.message ?: "No se pudo eliminar la cuenta" },
                    )
            },
        )
    }
    if (showBudget) {
        BudgetDialog(
            data = data,
            onDismiss = { showBudget = false },
            onSave = { categoryId, limit, currency ->
                try { db.setBudget(currentMonth(), categoryId, limit, currency); refresh(); null }
                catch (error: Exception) { error.message ?: "No se pudo crear el presupuesto" }
            },
        )
    }
}

@Composable
private fun SolesTopBar() {
    Surface(color = SolesBg, modifier = Modifier.fillMaxWidth()) {
        Row(
            Modifier.fillMaxWidth().statusBarsPadding().padding(start = 20.dp, end = 20.dp, top = 6.dp, bottom = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Image(
                painter = painterResource(R.drawable.soles_lockup),
                contentDescription = "SOLES · Tu dinero, sin vueltas",
                modifier = Modifier.height(46.dp),
                contentScale = ContentScale.Fit,
            )
            Spacer(Modifier.weight(1f))
            Surface(color = SolesSurface, shape = RoundedCornerShape(50), border = BorderStroke(1.dp, SolesBorder)) {
                Row(Modifier.padding(horizontal = 11.dp, vertical = 6.dp), verticalAlignment = Alignment.CenterVertically) {
                    Box(Modifier.size(6.dp).clip(CircleShape).background(SolesAccent))
                    Spacer(Modifier.width(6.dp))
                    Text("LOCAL", color = SolesMuted, fontFamily = SolesBody, fontSize = 10.5.sp, fontWeight = FontWeight.SemiBold, letterSpacing = 0.7.sp)
                }
            }
        }
    }
}

@Composable
private fun PageHeading(title: String, subtitle: String, action: String? = null, onAction: (() -> Unit)? = null) {
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.Bottom) {
        Column(Modifier.weight(1f)) {
            Text(title, style = MaterialTheme.typography.headlineLarge, color = SolesInk)
            Spacer(Modifier.height(4.dp))
            Text(subtitle, style = MaterialTheme.typography.bodyMedium, color = SolesMuted)
        }
        if (action != null && onAction != null) {
            Spacer(Modifier.width(12.dp))
            PrimaryButton(action, onAction)
        }
    }
}

@Composable
private fun SolesCard(modifier: Modifier = Modifier, fill: Color = SolesSurface, content: @Composable () -> Unit) {
    Surface(
        modifier = modifier,
        shape = RoundedCornerShape(24.dp),
        color = fill,
        border = BorderStroke(1.dp, SolesBorder),
        content = content,
    )
}

@Composable
private fun PrimaryButton(text: String, onClick: () -> Unit, modifier: Modifier = Modifier, enabled: Boolean = true) {
    Button(
        onClick = onClick,
        enabled = enabled,
        modifier = modifier,
        shape = RoundedCornerShape(16.dp),
        colors = ButtonDefaults.buttonColors(
            containerColor = SolesAccent,
            contentColor = SolesAccentInk,
            disabledContainerColor = SolesSurface3,
            disabledContentColor = SolesMuted,
        ),
        elevation = ButtonDefaults.buttonElevation(0.dp, 0.dp, 0.dp, 0.dp, 0.dp),
        contentPadding = PaddingValues(horizontal = 16.dp, vertical = 11.dp),
    ) {
        Text(text, fontFamily = SolesBody, fontWeight = FontWeight.Bold, fontSize = 13.5.sp, maxLines = 1)
    }
}

@Composable
private fun SecondaryButton(text: String, onClick: () -> Unit, modifier: Modifier = Modifier) {
    OutlinedButton(
        onClick = onClick,
        modifier = modifier,
        shape = RoundedCornerShape(16.dp),
        border = BorderStroke(1.dp, SolesBorder),
        colors = ButtonDefaults.outlinedButtonColors(contentColor = SolesInk),
        contentPadding = PaddingValues(horizontal = 16.dp, vertical = 11.dp),
    ) {
        Text(text, fontFamily = SolesBody, fontWeight = FontWeight.SemiBold, fontSize = 13.5.sp, maxLines = 1)
    }
}

@Composable
private fun GhostButton(text: String, onClick: () -> Unit, modifier: Modifier = Modifier) {
    TextButton(
        onClick = onClick,
        modifier = modifier,
        colors = ButtonDefaults.textButtonColors(contentColor = SolesAccent),
        contentPadding = PaddingValues(horizontal = 8.dp, vertical = 4.dp),
    ) { Text(text, fontFamily = SolesBody, fontWeight = FontWeight.Bold, fontSize = 12.5.sp) }
}

@Composable
private fun ChoicePill(text: String, selected: Boolean, onClick: () -> Unit) {
    Surface(
        shape = RoundedCornerShape(50),
        color = if (selected) SolesAccent else SolesSurface2,
        border = if (selected) null else BorderStroke(1.dp, SolesBorder),
        modifier = Modifier.clickable(onClick = onClick),
    ) {
        Text(
            text,
            color = if (selected) SolesAccentInk else SolesInk,
            fontFamily = SolesBody,
            fontWeight = FontWeight.SemiBold,
            fontSize = 12.5.sp,
            modifier = Modifier.padding(horizontal = 14.dp, vertical = 9.dp),
        )
    }
}

@Composable
private fun SectionHeader(title: String, action: String? = null, onAction: (() -> Unit)? = null) {
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
        Text(title, style = MaterialTheme.typography.titleLarge, color = SolesInk, modifier = Modifier.weight(1f))
        if (action != null && onAction != null) GhostButton(action, onAction)
    }
}

@Composable
private fun HintCard(text: String) {
    SolesCard(Modifier.fillMaxWidth()) {
        Text(text, color = SolesMuted, style = MaterialTheme.typography.bodyMedium, modifier = Modifier.padding(18.dp))
    }
}

@Composable
private fun HomeScreen(
    data: SolesData,
    onAddTransaction: () -> Unit,
    onAddAccount: () -> Unit,
    onDeleteAccount: (AccountBalance) -> Unit,
    onSeedDemo: () -> Unit,
    onSeeAll: () -> Unit,
) {
    if (data.accounts.isEmpty()) {
        EmptyHome(onAddAccount = onAddAccount, onSeedDemo = onSeedDemo)
        return
    }
    Column(
        Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(horizontal = 20.dp).padding(top = 8.dp, bottom = 28.dp),
        verticalArrangement = Arrangement.spacedBy(22.dp),
    ) {
        Column(verticalArrangement = Arrangement.spacedBy(14.dp)) {
            PageHeading("Tu dinero, claro.", "Resumen de ${monthLabel(currentMonth())} · sin conexión")
            PrimaryButton("Nuevo movimiento", onAddTransaction, Modifier.fillMaxWidth())
        }
        HeroCard(data)
        AccountsSection(data.accounts, onAddAccount, onDeleteAccount)
        RecentSection(data.transactions.take(4), onSeeAll)
    }
}

@Composable
private fun EmptyHome(onAddAccount: () -> Unit, onSeedDemo: () -> Unit) {
    Column(
        Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(horizontal = 20.dp, vertical = 30.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Spacer(Modifier.height(18.dp))
        Image(painterResource(R.drawable.ic_launcher_soles), contentDescription = "Logo de SOLES", modifier = Modifier.size(148.dp))
        Spacer(Modifier.height(24.dp))
        Text("Empieza con una cuenta", style = MaterialTheme.typography.headlineLarge, color = SolesInk, textAlign = TextAlign.Center)
        Spacer(Modifier.height(8.dp))
        Text(
            "Todo queda en tu equipo. Sin registro, sin anuncios y sin funciones bloqueadas.",
            style = MaterialTheme.typography.bodyMedium, color = SolesMuted, textAlign = TextAlign.Center,
            modifier = Modifier.widthIn(max = 310.dp),
        )
        Spacer(Modifier.height(26.dp))
        PrimaryButton("Crear cuenta", onAddAccount, Modifier.fillMaxWidth())
        Spacer(Modifier.height(4.dp))
        TextButton(onClick = onSeedDemo) {
            Text("Probar con datos de ejemplo", color = SolesAccent, fontFamily = SolesBody, fontWeight = FontWeight.Bold, fontSize = 13.sp)
        }
    }
}

@Composable
private fun HeroCard(data: SolesData) {
    val shape = RoundedCornerShape(28.dp)
    val flow = data.cashflow.firstOrNull()
    Box(
        Modifier.fillMaxWidth().clip(shape)
            .background(Brush.linearGradient(listOf(SolesHeroTop, SolesHeroBottom)))
            .border(1.dp, SolesBorder, shape),
    ) {
        Box(Modifier.matchParentSize().background(Brush.radialGradient(listOf(SolesAccent.copy(alpha = 0.16f), Color.Transparent), radius = 620f)))
        Column(Modifier.padding(20.dp)) {
            Text("SALDO TOTAL", color = SolesAccent, style = MaterialTheme.typography.labelSmall, letterSpacing = 1.15.sp)
            Spacer(Modifier.height(6.dp))
            data.netWorth.forEach { total ->
                Text(formatMinor(total.balanceMinor, total.currency), fontFamily = SolesDisplay, fontWeight = FontWeight.Bold, fontSize = 34.sp, lineHeight = 40.sp, color = SolesInk)
            }
            Spacer(Modifier.height(3.dp))
            Text("Cada moneda, por separado.", color = SolesMuted, fontSize = 11.5.sp)
            if (flow != null) {
                Spacer(Modifier.height(20.dp))
                Row(horizontalArrangement = Arrangement.spacedBy(20.dp)) {
                    FlowMetric("Ingresos", flow.incomeMinor, flow.currency, SolesAccent, Modifier.weight(1f))
                    FlowMetric("Gastos", flow.expenseMinor, flow.currency, SolesInk, Modifier.weight(1f))
                }
                Spacer(Modifier.height(12.dp))
                val total = (flow.incomeMinor + flow.expenseMinor).coerceAtLeast(1L).toFloat()
                val target = (flow.incomeMinor / total).coerceIn(0.02f, 0.98f)
                val share by animateFloatAsState(targetValue = target, animationSpec = tween(700), label = "flujo-mes")
                Box(Modifier.fillMaxWidth().height(8.dp).clip(RoundedCornerShape(50)).background(SolesSurface3)) {
                    Box(Modifier.fillMaxWidth(share).fillMaxHeight().clip(RoundedCornerShape(50)).background(SolesAccent))
                }
            }
        }
    }
}

@Composable
private fun FlowMetric(label: String, minor: Long, currency: String, accent: Color, modifier: Modifier = Modifier) {
    Column(modifier) {
        Text(label, color = SolesMuted, fontSize = 11.5.sp, fontWeight = FontWeight.SemiBold)
        Text(formatMinor(minor, currency), color = accent, fontFamily = SolesDisplay, fontWeight = FontWeight.SemiBold, fontSize = 18.sp)
    }
}

@Composable
private fun AccountsSection(
    accounts: List<AccountBalance>,
    onAddAccount: () -> Unit,
    onDeleteAccount: (AccountBalance) -> Unit,
) {
    Column {
        SectionHeader("Tus cuentas", "Nueva cuenta", onAddAccount)
        Spacer(Modifier.height(8.dp))
        SolesCard(Modifier.fillMaxWidth()) {
            Column {
                accounts.forEachIndexed { index, item ->
                    AccountRow(item, onDeleteAccount = { onDeleteAccount(item) })
                    if (index < accounts.lastIndex) HorizontalDivider(Modifier.padding(horizontal = 16.dp), thickness = 1.dp, color = SolesBorder.copy(alpha = 0.55f))
                }
            }
        }
    }
}

@Composable
private fun AccountRow(item: AccountBalance, onDeleteAccount: () -> Unit) {
    Row(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 13.dp), verticalAlignment = Alignment.CenterVertically) {
        Box(Modifier.size(38.dp).clip(CircleShape).background(SolesSurface2), contentAlignment = Alignment.Center) {
            Text(item.account.name.take(1).uppercase(Locale("es", "PE")), color = SolesAccent, fontFamily = SolesDisplay, fontWeight = FontWeight.SemiBold, fontSize = 15.sp)
        }
        Spacer(Modifier.width(12.dp))
        Column(Modifier.weight(1f)) {
            Text(item.account.name, fontWeight = FontWeight.Bold, fontSize = 14.5.sp, color = SolesInk)
            Text(kindLabel(item.account.kind), color = SolesMuted, fontSize = 11.5.sp, fontWeight = FontWeight.Medium)
        }
        Text(
            formatMinor(item.balanceMinor, item.account.currency),
            fontFamily = SolesDisplay, fontWeight = FontWeight.SemiBold, fontSize = 15.sp,
            color = if (item.balanceMinor < 0) SolesDanger else SolesInk,
        )
        IconButton(onClick = onDeleteAccount, modifier = Modifier.size(34.dp)) {
            Icon(
                Icons.Rounded.DeleteOutline,
                contentDescription = "Eliminar ${item.account.name}",
                tint = SolesMuted,
                modifier = Modifier.size(19.dp),
            )
        }
    }
}

@Composable
private fun RecentSection(transactions: List<TransactionView>, onSeeAll: () -> Unit) {
    Column {
        SectionHeader("Movimientos recientes", "Ver todos", onSeeAll)
        Spacer(Modifier.height(8.dp))
        if (transactions.isEmpty()) {
            HintCard("Aún no hay movimientos. Registra el primero para verlo aquí.")
        } else {
            SolesCard(Modifier.fillMaxWidth()) {
                Column {
                    transactions.forEachIndexed { index, view ->
                        TransactionRow(view)
                        if (index < transactions.lastIndex) HorizontalDivider(Modifier.padding(horizontal = 16.dp), thickness = 1.dp, color = SolesBorder.copy(alpha = 0.55f))
                    }
                }
            }
        }
    }
}

@Composable
private fun TransactionRow(view: TransactionView) {
    val tx = view.transaction
    val title = tx.note.ifBlank { view.categoryName ?: if (tx.kind == "transfer") "Transferencia" else "Movimiento" }
    val subtitle = if (tx.kind == "transfer") {
        "${shortDate(tx.occurredOn)} · ${view.accountName} → ${view.toAccountName.orEmpty()}"
    } else {
        "${shortDate(tx.occurredOn)} · ${view.categoryName.orEmpty()} · ${view.accountName}"
    }
    val amount = when (tx.kind) {
        "income" -> "+${formatMinor(tx.amountMinor, tx.currency)}"
        "expense" -> "-${formatMinor(tx.amountMinor, tx.currency)}"
        else -> formatMinor(tx.amountMinor, tx.currency)
    }
    val accent = when (tx.kind) { "income" -> SolesAccent; "transfer" -> SolesViolet; else -> SolesInk }
    Row(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 12.dp), verticalAlignment = Alignment.CenterVertically) {
        Box(Modifier.size(38.dp).clip(CircleShape).background(accent.copy(alpha = 0.12f)), contentAlignment = Alignment.Center) {
            Text(when (tx.kind) { "income" -> "+"; "expense" -> "−"; else -> "↔" }, color = accent, fontWeight = FontWeight.Bold, fontSize = 17.sp)
        }
        Spacer(Modifier.width(12.dp))
        Column(Modifier.weight(1f)) {
            Text(title, fontWeight = FontWeight.Bold, fontSize = 13.5.sp, color = SolesInk, maxLines = 1, overflow = TextOverflow.Ellipsis)
            Text(subtitle, color = SolesMuted, fontSize = 10.8.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)
        }
        Spacer(Modifier.width(8.dp))
        Text(amount, fontFamily = SolesDisplay, fontWeight = FontWeight.SemiBold, fontSize = 13.sp, color = if (tx.kind == "income") SolesAccent else SolesInk)
    }
}

@Composable
private fun MovementsScreen(data: SolesData, onAddTransaction: () -> Unit) {
    var search by rememberSaveable { mutableStateOf("") }
    val filtered = remember(data, search) {
        val needle = search.trim().lowercase(Locale("es", "PE"))
        if (needle.isEmpty()) data.transactions else data.transactions.filter { view ->
            listOf(view.transaction.note, view.categoryName.orEmpty(), view.accountName, view.transaction.occurredOn).any { it.lowercase(Locale("es", "PE")).contains(needle) }
        }
    }
    LazyColumn(
        Modifier.fillMaxSize(),
        contentPadding = PaddingValues(start = 20.dp, end = 20.dp, top = 8.dp, bottom = 28.dp),
        verticalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        item { PageHeading("Movimientos", "Todo lo que entra, sale o cambia de cuenta.", if (data.accounts.isNotEmpty()) "Nuevo" else null, onAddTransaction) }
        item {
            OutlinedTextField(
                value = search,
                onValueChange = { search = it },
                modifier = Modifier.fillMaxWidth(),
                singleLine = true,
                leadingIcon = { Icon(Icons.Rounded.Search, contentDescription = null, tint = SolesMuted) },
                placeholder = { Text("Buscar por nota, categoría o cuenta", color = SolesMuted, fontSize = 13.sp) },
                shape = RoundedCornerShape(16.dp),
                colors = OutlinedTextFieldDefaults.colors(
                    focusedTextColor = SolesInk, unfocusedTextColor = SolesInk,
                    focusedContainerColor = SolesSurface, unfocusedContainerColor = SolesSurface,
                    focusedBorderColor = SolesAccent, unfocusedBorderColor = SolesBorder,
                    cursorColor = SolesAccent,
                ),
            )
        }
        when {
            data.accounts.isEmpty() -> item { HintCard("Primero crea una cuenta desde Inicio.") }
            filtered.isEmpty() -> item { HintCard("No hay movimientos que coincidan con tu búsqueda.") }
            else -> item {
                SolesCard(Modifier.fillMaxWidth()) {
                    Column {
                        filtered.forEachIndexed { index, view ->
                            TransactionRow(view)
                            if (index < filtered.lastIndex) HorizontalDivider(Modifier.padding(horizontal = 16.dp), thickness = 1.dp, color = SolesBorder.copy(alpha = 0.55f))
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun PlanScreen(data: SolesData, onAddBudget: () -> Unit) {
    Column(
        Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(horizontal = 20.dp).padding(top = 8.dp, bottom = 28.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        Column(verticalArrangement = Arrangement.spacedBy(14.dp)) {
            PageHeading("Plan mensual", "Presupuestos de ${monthLabel(currentMonth())}")
            if (data.accounts.isNotEmpty()) {
                PrimaryButton("Crear presupuesto", onAddBudget, Modifier.fillMaxWidth())
            }
        }
        if (data.budgets.isEmpty()) {
            SolesCard(Modifier.fillMaxWidth()) {
                Column(Modifier.padding(18.dp)) {
                    Text("Todavía no tienes presupuestos", style = MaterialTheme.typography.titleLarge, color = SolesInk)
                    Spacer(Modifier.height(4.dp))
                    Text("Ponle un límite a una categoría y verás cuánto te queda este mes. Puedes cambiarlo cuando quieras.", color = SolesMuted, style = MaterialTheme.typography.bodyMedium)
                }
            }
        } else {
            SolesCard(Modifier.fillMaxWidth()) {
                Column {
                    data.budgets.forEachIndexed { index, budget ->
                        BudgetRow(budget)
                        if (index < data.budgets.lastIndex) HorizontalDivider(Modifier.padding(horizontal = 16.dp), thickness = 1.dp, color = SolesBorder.copy(alpha = 0.55f))
                    }
                }
            }
        }
    }
}

@Composable
private fun BudgetRow(budget: BudgetProgress) {
    val ratio = if (budget.limitMinor <= 0) 0f else (budget.spentMinor.toFloat() / budget.limitMinor).coerceIn(0f, 1f)
    val animated by animateFloatAsState(targetValue = ratio, animationSpec = tween(650), label = "presupuesto-${budget.id}")
    val tone = when { ratio >= 0.9f -> SolesDanger; ratio >= 0.75f -> SolesViolet; else -> SolesAccent }
    val remaining = (budget.limitMinor - budget.spentMinor).coerceAtLeast(0L)
    Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 14.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Box(Modifier.size(8.dp).clip(CircleShape).background(parseHexColor(budget.categoryColor)))
            Spacer(Modifier.width(9.dp))
            Text(budget.categoryName, style = MaterialTheme.typography.titleMedium, color = SolesInk, modifier = Modifier.weight(1f))
            Text("${(ratio * 100).toInt()}%", color = tone, fontFamily = SolesDisplay, fontWeight = FontWeight.SemiBold, fontSize = 13.sp)
        }
        Spacer(Modifier.height(10.dp))
        Box(Modifier.fillMaxWidth().height(8.dp).clip(RoundedCornerShape(50)).background(SolesSurface3)) {
            Box(Modifier.fillMaxWidth(animated).fillMaxHeight().clip(RoundedCornerShape(50)).background(tone))
        }
        Spacer(Modifier.height(7.dp))
        Row {
            Text("${formatMinor(budget.spentMinor, budget.currency)} de ${formatMinor(budget.limitMinor, budget.currency)}", color = SolesMuted, fontSize = 11.5.sp, modifier = Modifier.weight(1f))
            Text("Quedan ${formatMinor(remaining, budget.currency)}", color = SolesInk, fontSize = 11.5.sp, fontWeight = FontWeight.SemiBold)
        }
    }
}

@Composable
private fun SettingsScreen(
    db: LedgerDatabase,
    data: SolesData,
    hubUrl: String,
    hubToken: String,
    initialMessage: String,
    onSaveHub: (String, String) -> Unit,
    syncing: Boolean,
    syncNow: (String, String, () -> Unit, (String, Boolean) -> Unit) -> Unit,
    onExportCsv: () -> Unit,
    onSeedDemo: () -> Unit,
    incomingPolicy: String,
    pendingIncoming: List<PendingIncoming>,
    onIncomingPolicyChange: (String) -> Unit,
    onIncomingChanged: () -> Unit,
) {
    var url by rememberSaveable { mutableStateOf(hubUrl) }
    var token by rememberSaveable { mutableStateOf(hubToken) }
    var running by remember { mutableStateOf(false) }
    var message by remember { mutableStateOf(initialMessage) }
    var isError by remember { mutableStateOf(false) }
    val uriHandler = LocalUriHandler.current
    val context = LocalContext.current
    val updateScope = rememberCoroutineScope()
    var updateMessage by remember { mutableStateOf("") }
    var updateAvailable by remember { mutableStateOf<app.soles.mobile.data.AvailableUpdate?>(null) }
    var checkingUpdate by remember { mutableStateOf(false) }
    var supportMessage by remember { mutableStateOf("") }
    var policy by remember { mutableStateOf(incomingPolicy) }
    var incomingMessage by remember { mutableStateOf("") }
    val notificationPermission = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { granted ->
        incomingMessage = if (granted) {
            "Permiso concedido. SOLES podrá avisarte de cambios pendientes."
        } else {
            "Sin permiso de notificaciones. Aun así verás los pendientes en Ajustes."
        }
    }
    val qrPermission = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { granted ->
        supportMessage = if (!granted) {
            "Sin permiso para guardar el QR en la galería."
        } else if (downloadSupportQr(context)) {
            "QR guardado en Pictures/SOLES."
        } else {
            "No se pudo guardar el QR."
        }
    }
    val fieldColors = OutlinedTextFieldDefaults.colors(
        focusedTextColor = SolesInk, unfocusedTextColor = SolesInk,
        focusedBorderColor = SolesAccent, unfocusedBorderColor = SolesBorder,
        focusedLabelColor = SolesAccent, unfocusedLabelColor = SolesMuted,
        cursorColor = SolesAccent,
    )
    Column(
        Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(horizontal = 20.dp).padding(top = 8.dp, bottom = 28.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        PageHeading("Ajustes", "Datos, respaldo y conexión local.")
        SolesCard(Modifier.fillMaxWidth()) {
            Column(Modifier.padding(18.dp)) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Box(Modifier.size(38.dp).clip(RoundedCornerShape(12.dp)).background(SolesAccent.copy(alpha = 0.12f)), contentAlignment = Alignment.Center) {
                        Icon(Icons.Rounded.FileDownload, contentDescription = null, tint = SolesAccent, modifier = Modifier.size(20.dp))
                    }
                    Spacer(Modifier.width(11.dp))
                    Column(Modifier.weight(1f)) {
                        Text("Tus datos, siempre tuyos", style = MaterialTheme.typography.titleLarge, color = SolesInk)
                        Text("Llévate tus movimientos en CSV cuando quieras.", color = SolesMuted, fontSize = 12.sp)
                    }
                }
                Spacer(Modifier.height(14.dp))
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    PrimaryButton("Exportar CSV", onExportCsv, Modifier.weight(1f))
                    if (data.accounts.isEmpty()) SecondaryButton("Datos de ejemplo", onSeedDemo, Modifier.weight(1f))
                }
            }
        }
        SolesCard(Modifier.fillMaxWidth()) {
            Column(Modifier.padding(18.dp)) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Box(Modifier.size(38.dp).clip(RoundedCornerShape(12.dp)).background(SolesViolet.copy(alpha = 0.14f)), contentAlignment = Alignment.Center) {
                        Icon(Icons.Rounded.CloudSync, contentDescription = null, tint = SolesViolet, modifier = Modifier.size(20.dp))
                    }
                    Spacer(Modifier.width(11.dp))
                    Column(Modifier.weight(1f)) {
                        Text("Hub local", style = MaterialTheme.typography.titleLarge, color = SolesInk)
                        Text("Sincroniza con tu PC por la red local.", color = SolesMuted, fontSize = 12.sp)
                    }
                }
                Spacer(Modifier.height(14.dp))
                OutlinedTextField(value = url, onValueChange = { url = it }, label = { Text("Dirección del hub") }, placeholder = { Text("http://10.0.2.2:8787") }, singleLine = true, modifier = Modifier.fillMaxWidth(), shape = RoundedCornerShape(14.dp), colors = fieldColors)
                Spacer(Modifier.height(8.dp))
                OutlinedTextField(value = token, onValueChange = { token = it }, label = { Text("Token de emparejamiento") }, placeholder = { Text("soles-…") }, singleLine = true, modifier = Modifier.fillMaxWidth(), shape = RoundedCornerShape(14.dp), colors = fieldColors)
                Spacer(Modifier.height(8.dp))
                Text("Emulador: 10.0.2.2 apunta a este PC. Teléfono físico: IP Wi-Fi de la laptop, puerto 8787.", color = SolesMuted, fontSize = 11.sp)
                Spacer(Modifier.height(12.dp))
                PrimaryButton(
                    if (running) "Sincronizando…" else "Guardar y sincronizar",
                    onClick = {
                        running = true; message = "Conectando con el hub…"; isError = false
                        syncNow(url, token, {}) { result, error ->
                            message = result; isError = error; running = false
                        }
                    },
                    modifier = Modifier.fillMaxWidth(),
                    enabled = !running,
                )
                if (message.isNotEmpty()) {
                    Spacer(Modifier.height(10.dp))
                    Text(message, color = if (isError) SolesDanger else SolesAccent, fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
                }
                Spacer(Modifier.height(5.dp))
                Text("Último cursor: ${data.syncSeq} · Dispositivo ${db.deviceId().take(8)}", color = SolesMuted, fontSize = 10.5.sp)
            }
        }
        SolesCard(Modifier.fillMaxWidth()) {
            Column(Modifier.padding(18.dp)) {
                Text("Cambios entrantes", style = MaterialTheme.typography.titleLarge, color = SolesInk)
                Spacer(Modifier.height(4.dp))
                Text(
                    "Tú decides qué se guarda al sincronizar. Si eliges Preguntar, cada cambio espera con Guardar o Descartar. Descartar no se deshace al volver a sincronizar.",
                    color = SolesMuted, fontSize = 12.sp, lineHeight = 18.sp,
                )
                Spacer(Modifier.height(10.dp))
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    ChoicePill("Guardar automático", policy == "auto") {
                        policy = "auto"; incomingMessage = ""; onIncomingPolicyChange("auto")
                    }
                    ChoicePill("Preguntar", policy == "ask") {
                        policy = "ask"; incomingMessage = ""; onIncomingPolicyChange("ask")
                    }
                    ChoicePill("Desactivar", policy == "off") {
                        policy = "off"; incomingMessage = ""; onIncomingPolicyChange("off")
                    }
                }
                Spacer(Modifier.height(10.dp))
                if (policy == "ask") {
                    Text(
                        "Los avisos del sistema solo se muestran si la app no está visible y diste permiso de notificaciones.",
                        color = SolesMuted, fontSize = 11.sp, lineHeight = 16.sp,
                    )
                    Spacer(Modifier.height(6.dp))
                    val notificationsGranted = Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU ||
                        context.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) == PackageManager.PERMISSION_GRANTED
                    if (!notificationsGranted) {
                        SecondaryButton(
                            "Permitir notificaciones",
                            onClick = { notificationPermission.launch(Manifest.permission.POST_NOTIFICATIONS) },
                            modifier = Modifier.fillMaxWidth().testTag("support-notification-permission"),
                        )
                    }
                }
                if (pendingIncoming.isNotEmpty()) {
                    Spacer(Modifier.height(12.dp))
                    Text(
                        "${pendingIncoming.size} cambio(s) esperando tu decisión",
                        color = SolesInk, fontSize = 12.sp, fontWeight = FontWeight.SemiBold,
                    )
                    pendingIncoming.forEach { change ->
                        Spacer(Modifier.height(8.dp))
                        Text(change.label, color = SolesMuted, fontSize = 12.sp)
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            SecondaryButton(
                                "Guardar",
                                onClick = {
                                    runCatching { db.acceptIncomingChange(change.seq) }.fold(
                                        onSuccess = {
                                            incomingMessage = "Cambio guardado."
                                            onIncomingChanged()
                                        },
                                        onFailure = { error ->
                                            incomingMessage = "No se pudo guardar: ${error.message ?: "error"}"
                                        },
                                    )
                                },
                                modifier = Modifier.weight(1f),
                            )
                            SecondaryButton(
                                "Descartar",
                                onClick = {
                                    runCatching { db.discardIncomingChange(change.seq) }.fold(
                                        onSuccess = {
                                            incomingMessage = "Cambio descartado; no volverá en la próxima sincronización."
                                            onIncomingChanged()
                                        },
                                        onFailure = { error ->
                                            incomingMessage = "No se pudo descartar: ${error.message ?: "error"}"
                                        },
                                    )
                                },
                                modifier = Modifier.weight(1f),
                            )
                        }
                    }
                } else if (policy == "ask") {
                    Spacer(Modifier.height(8.dp))
                    Text(
                        "No hay cambios pendientes. Cuando el hub envíe algo, aparecerá aquí para que elijas Guardar o Descartar.",
                        color = SolesMuted, fontSize = 11.sp, lineHeight = 16.sp,
                    )
                }
                if (incomingMessage.isNotEmpty()) {
                    Spacer(Modifier.height(8.dp))
                    Text(incomingMessage, color = SolesAccent, fontSize = 11.5.sp, fontWeight = FontWeight.SemiBold)
                }
            }
        }
        SolesCard(Modifier.fillMaxWidth()) {
            Column(Modifier.padding(18.dp)) {
                Text("Apoyar SOLES", style = MaterialTheme.typography.titleLarge, color = SolesInk)
                Spacer(Modifier.height(4.dp))
                Text("Es gratis y sin anuncios. Si te sirve, puedes apoyar el proyecto con Ko-fi o un QR. ¡Gracias!", color = SolesMuted, fontSize = 12.sp, lineHeight = 18.sp)
                Spacer(Modifier.height(12.dp))
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Image(
                        painterResource(R.drawable.apoyo_qr),
                        contentDescription = "Código QR de apoyo",
                        modifier = Modifier.size(132.dp).clip(RoundedCornerShape(10.dp)).background(Color.White),
                    )
                    Spacer(Modifier.width(14.dp))
                    Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                        SecondaryButton(
                            "Abrir QR en Yape",
                            onClick = { openSupportQrInYape(context) },
                            modifier = Modifier.fillMaxWidth().testTag("open-support-qr"),
                        )
                        SecondaryButton(
                            "Descargar QR",
                            onClick = {
                                val legacyPermission = Build.VERSION.SDK_INT < Build.VERSION_CODES.Q &&
                                    context.checkSelfPermission(Manifest.permission.WRITE_EXTERNAL_STORAGE) != PackageManager.PERMISSION_GRANTED
                                if (legacyPermission) {
                                    qrPermission.launch(Manifest.permission.WRITE_EXTERNAL_STORAGE)
                                } else {
                                    supportMessage = if (downloadSupportQr(context)) {
                                        "QR guardado en Pictures/SOLES."
                                    } else {
                                        "No se pudo guardar el QR."
                                    }
                                }
                            },
                            modifier = Modifier.fillMaxWidth().testTag("download-support-qr"),
                        )
                        Text(
                            "Ko-fi · eddydktslorp",
                            color = SolesAccent,
                            fontSize = 12.sp,
                            fontWeight = FontWeight.SemiBold,
                            modifier = Modifier.clickable { uriHandler.openUri(SOLES_SUPPORT_URL) }.padding(vertical = 4.dp),
                        )
                    }
                }
                if (supportMessage.isNotEmpty()) {
                    Spacer(Modifier.height(8.dp))
                    Text(supportMessage, color = SolesAccent, fontSize = 11.5.sp, fontWeight = FontWeight.SemiBold)
                }
            }
        }
        SecondaryButton(
            if (checkingUpdate) "Buscando actualizaciones…" else "Buscar actualizaciones",
            onClick = {
                if (!checkingUpdate) {
                    checkingUpdate = true
                    updateMessage = "Consultando GitHub…"
                    updateAvailable = null
                    updateScope.launch {
                        val result = runCatching {
                            withContext(Dispatchers.IO) {
                                SolesUpdateManager(context).checkForUpdates(BuildConfig.VERSION_NAME)
                            }
                        }
                        checkingUpdate = false
                        result.onSuccess { update ->
                            if (update == null) {
                                updateMessage = "Tienes la última versión (${BuildConfig.VERSION_NAME})."
                            } else {
                                updateAvailable = update
                                updateMessage = "Nueva versión ${update.version} disponible."
                            }
                        }.onFailure {
                            updateMessage = "No se pudo consultar GitHub. Revisa tu conexión e inténtalo otra vez."
                        }
                    }
                }
            },
            modifier = Modifier.fillMaxWidth(),
        )
        updateAvailable?.let { update ->
            PrimaryButton(
                "Descargar SOLES ${update.version}",
                onClick = { SolesUpdateManager(context).openDownload(update) },
                modifier = Modifier.fillMaxWidth(),
            )
        }
        if (updateMessage.isNotEmpty()) {
            Text(
                updateMessage,
                color = if (updateMessage.startsWith("No se pudo")) SolesDanger else SolesMuted,
                fontSize = 11.sp,
                textAlign = TextAlign.Center,
                modifier = Modifier.fillMaxWidth(),
            )
        }
        Text(
            "SOLES ${BuildConfig.VERSION_NAME} · gratis para siempre · PolyForm Noncommercial 1.0.0\nSincronización local con HTTP + token. No expongas el hub a Internet.",
            color = SolesMuted, fontSize = 10.5.sp, lineHeight = 16.sp, textAlign = TextAlign.Center,
            modifier = Modifier.fillMaxWidth().padding(horizontal = 8.dp),
        )
        Text(
            SOLES_AUTHOR_CREDIT,
            color = SolesMuted, fontSize = 11.sp, textAlign = TextAlign.Center,
            modifier = Modifier.fillMaxWidth(),
        )
    }
}

@Composable
private fun DialogShell(onDismiss: () -> Unit, content: @Composable () -> Unit) {
    Dialog(onDismissRequest = onDismiss, properties = DialogProperties(usePlatformDefaultWidth = false)) {
        Box(Modifier.fillMaxSize().background(SolesBg).systemBarsPadding().imePadding(), contentAlignment = Alignment.TopCenter) {
            content()
        }
    }
}

@Composable
private fun DialogHeader(title: String, subtitle: String, onDismiss: () -> Unit) {
    Row(verticalAlignment = Alignment.CenterVertically) {
        Column(Modifier.weight(1f)) {
            Text(title, style = MaterialTheme.typography.headlineMedium)
            Text(subtitle, color = SolesMuted, fontSize = 12.sp)
        }
        IconButton(onClick = onDismiss) { Icon(Icons.Rounded.Close, contentDescription = "Cerrar") }
    }
}

@Composable
private fun TransactionDialog(
    data: SolesData,
    onDismiss: () -> Unit,
    onSave: (TxKind, Long, String, String?, String?, String, String) -> String?,
    onCreateCategory: (String, String) -> Result<Category>,
) {
    var kind by remember { mutableStateOf(TxKind.Expense) }
    var amount by remember { mutableStateOf("") }
    var accountId by remember { mutableStateOf(data.accounts.firstOrNull()?.account?.id.orEmpty()) }
    var currency by remember { mutableStateOf(data.accounts.firstOrNull()?.account?.currency.orEmpty()) }
    var toAccountId by remember { mutableStateOf(data.accounts.firstOrNull { it.account.id != accountId && it.account.currency == currency }?.account?.id.orEmpty()) }
    var categoryId by remember { mutableStateOf(data.categories.firstOrNull { it.kind == "expense" }?.id.orEmpty()) }
    var showNewCategory by remember { mutableStateOf(false) }
    var newCategoryName by remember { mutableStateOf("") }
    var note by remember { mutableStateOf("") }
    var date by remember { mutableStateOf(todayIso()) }
    var error by remember { mutableStateOf<String?>(null) }
    fun chooseKind(next: TxKind) {
        kind = next
        error = null
        showNewCategory = false
        newCategoryName = ""
        if (next != TxKind.Transfer) {
            categoryId = data.categories.firstOrNull { it.kind == next.wire }?.id.orEmpty()
        }
    }
    fun chooseCurrency(next: String) {
        currency = next
        error = null
        val first = data.accounts.firstOrNull { it.account.currency == next }
        accountId = first?.account?.id.orEmpty()
        toAccountId = data.accounts.firstOrNull { it.account.currency == next && it.account.id != accountId }?.account?.id.orEmpty()
    }
    DialogShell(onDismiss) {
        Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(horizontal = 20.dp, vertical = 12.dp)) {
            DialogHeader("Nuevo movimiento", "Se guarda primero en tu equipo. Sin conexión, también.", onDismiss)
            Spacer(Modifier.height(12.dp))
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                ChoicePill("Gasto", kind == TxKind.Expense) { chooseKind(TxKind.Expense) }
                ChoicePill("Ingreso", kind == TxKind.Income) { chooseKind(TxKind.Income) }
                ChoicePill("Transferencia", kind == TxKind.Transfer) { chooseKind(TxKind.Transfer) }
            }
            Spacer(Modifier.height(14.dp))
            Text("Importe", style = MaterialTheme.typography.labelLarge, color = SolesMuted)
            Spacer(Modifier.height(5.dp))
            Surface(Modifier.fillMaxWidth(), color = SolesSurface, shape = RoundedCornerShape(18.dp), border = BorderStroke(1.dp, if (error != null) SolesCoral else SolesBorder)) {
                Row(Modifier.padding(horizontal = 16.dp, vertical = 12.dp), verticalAlignment = Alignment.CenterVertically) {
                    Text(currencySymbol(currency), fontSize = 24.sp, fontWeight = FontWeight.SemiBold, color = SolesMuted)
                    Spacer(Modifier.width(8.dp))
                    BasicTextField(
                        value = amount,
                        onValueChange = { amount = it; error = null },
                        textStyle = MaterialTheme.typography.displayLarge.copy(color = SolesInk),
                        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal),
                        singleLine = true,
                        modifier = Modifier.weight(1f).testTag("tx-amount"),
                        decorationBox = { inner -> if (amount.isEmpty()) Text("0,00", style = MaterialTheme.typography.displayLarge, color = SolesMuted.copy(alpha = 0.5f)) else inner() },
                    )
                }
            }
            Spacer(Modifier.height(14.dp))
            Text("Moneda", style = MaterialTheme.typography.labelLarge, color = SolesMuted)
            Spacer(Modifier.height(6.dp))
            CurrencyPicker(
                selected = currency,
                options = data.accounts.map { it.account.currency }.distinct(),
                allowCustom = false,
                onSelect = { chooseCurrency(it) },
            )
            Spacer(Modifier.height(14.dp))
            Text("Cuenta origen", style = MaterialTheme.typography.labelLarge, color = SolesMuted)
            Spacer(Modifier.height(6.dp))
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                data.accounts.filter { it.account.currency == currency }.forEach { item ->
                    ChoicePill("${item.account.name} · ${item.account.currency}", accountId == item.account.id) {
                        accountId = item.account.id
                        if (kind == TxKind.Transfer && toAccountId == accountId) {
                            toAccountId = data.accounts.firstOrNull { it.account.currency == currency && it.account.id != accountId }?.account?.id.orEmpty()
                        }
                        error = null
                    }
                }
            }
            if (kind == TxKind.Transfer) {
                Spacer(Modifier.height(13.dp))
                Text("Cuenta destino (misma moneda)", style = MaterialTheme.typography.labelLarge, color = SolesMuted)
                Spacer(Modifier.height(6.dp))
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    data.accounts.filter { it.account.currency == currency && it.account.id != accountId }.forEach { item ->
                        ChoicePill("${item.account.name} · ${item.account.currency}", toAccountId == item.account.id) { toAccountId = item.account.id; error = null }
                    }
                }
            } else {
                Spacer(Modifier.height(13.dp))
                Text("Categoría", style = MaterialTheme.typography.labelLarge, color = SolesMuted)
                Spacer(Modifier.height(6.dp))
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    data.categories.filter { it.kind == kind.wire }.forEach { category ->
                        ChoicePill(category.name, categoryId == category.id) { categoryId = category.id; showNewCategory = false; error = null }
                    }
                    ChoicePill("＋ Otra categoría", showNewCategory) { showNewCategory = !showNewCategory; error = null }
                }
                if (showNewCategory) {
                    Spacer(Modifier.height(8.dp))
                    OutlinedTextField(
                        value = newCategoryName,
                        onValueChange = { newCategoryName = it.take(48); error = null },
                        label = { Text("Nombre de la nueva categoría") },
                        placeholder = { Text("Ej. Mascotas") },
                        singleLine = true,
                        modifier = Modifier.fillMaxWidth().testTag("new-category-name"),
                        shape = RoundedCornerShape(14.dp),
                    )
                    Spacer(Modifier.height(6.dp))
                    PrimaryButton("Crear y usar", onClick = {
                        val clean = newCategoryName.trim()
                        if (clean.isEmpty()) { error = "Escribe un nombre para la nueva categoría."; return@PrimaryButton }
                        onCreateCategory(clean, kind.wire).fold(
                            onSuccess = { created ->
                                categoryId = created.id
                                newCategoryName = ""
                                showNewCategory = false
                                error = null
                            },
                            onFailure = { error = it.message ?: "No se pudo crear la categoría" },
                        )
                    }, modifier = Modifier.fillMaxWidth())
                }
            }
            Spacer(Modifier.height(13.dp))
            OutlinedTextField(value = note, onValueChange = { note = it }, label = { Text("Nota (opcional)") }, placeholder = { Text("Ej. Supermercado") }, singleLine = true, modifier = Modifier.fillMaxWidth(), shape = RoundedCornerShape(14.dp))
            Spacer(Modifier.height(8.dp))
            OutlinedTextField(value = date, onValueChange = { date = it; error = null }, label = { Text("Fecha (AAAA-MM-DD)") }, singleLine = true, modifier = Modifier.fillMaxWidth(), shape = RoundedCornerShape(14.dp))
            error?.let { Text(it, color = SolesCoral, fontSize = 12.sp, fontWeight = FontWeight.SemiBold, modifier = Modifier.padding(top = 8.dp)) }
            Spacer(Modifier.height(16.dp))
            PrimaryButton("Guardar movimiento", onClick = {
                val minor = parseAmountToMinor(amount)
                if (minor == null) { error = "Escribe un importe mayor que cero, con hasta dos decimales."; return@PrimaryButton }
                if (!Regex("^[A-Z]{3}$").matches(currency) || accountId.isBlank()) { error = "Elige una cuenta de la moneda del movimiento."; return@PrimaryButton }
                if (kind == TxKind.Transfer && toAccountId.isBlank()) { error = "Elige una cuenta destino en la misma moneda."; return@PrimaryButton }
                if (kind != TxKind.Transfer && categoryId.isBlank()) { error = "Elige una categoría o crea una nueva."; return@PrimaryButton }
                val result = onSave(kind, minor, accountId, if (kind == TxKind.Transfer) toAccountId.takeIf { it.isNotBlank() } else null, if (kind == TxKind.Transfer) null else categoryId, note, date)
                if (result == null) onDismiss() else error = result
            }, modifier = Modifier.fillMaxWidth())
            Spacer(Modifier.height(20.dp))
        }
    }
}

@Composable
private fun AccountDialog(onDismiss: () -> Unit, onSave: (String, String, String, Long) -> String?) {
    var name by remember { mutableStateOf("") }
    var kind by remember { mutableStateOf("cash") }
    var currency by remember { mutableStateOf("PEN") }
    var opening by remember { mutableStateOf("") }
    var error by remember { mutableStateOf<String?>(null) }
    DialogShell(onDismiss) {
        Column(Modifier.fillMaxWidth().verticalScroll(rememberScrollState()).padding(horizontal = 20.dp, vertical = 14.dp)) {
            DialogHeader("Nueva cuenta", "Una cuenta es una bolsa de dinero: efectivo, banco, tarjeta o ahorros.", onDismiss)
            Spacer(Modifier.height(12.dp))
            OutlinedTextField(value = name, onValueChange = { name = it; error = null }, label = { Text("Nombre") }, placeholder = { Text("Ej. Cuenta principal") }, singleLine = true, modifier = Modifier.fillMaxWidth(), shape = RoundedCornerShape(14.dp))
            Spacer(Modifier.height(12.dp))
            Text("Tipo", style = MaterialTheme.typography.labelLarge, color = SolesMuted)
            Spacer(Modifier.height(6.dp))
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                listOf("cash" to "Efectivo", "bank" to "Banco", "card" to "Tarjeta", "savings" to "Ahorros").forEach { (key, label) -> ChoicePill(label, kind == key) { kind = key } }
            }
            Spacer(Modifier.height(12.dp))
            Text("Moneda", style = MaterialTheme.typography.labelLarge, color = SolesMuted)
            Spacer(Modifier.height(6.dp))
            CurrencyPicker(selected = currency, options = COMMON_CURRENCIES, allowCustom = true) { currency = it; error = null }
            Spacer(Modifier.height(12.dp))
            OutlinedTextField(value = opening, onValueChange = { opening = it; error = null }, label = { Text("Saldo inicial (opcional)") }, placeholder = { Text("0,00") }, singleLine = true, keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal), modifier = Modifier.fillMaxWidth(), shape = RoundedCornerShape(14.dp))
            error?.let { Text(it, color = SolesCoral, fontSize = 12.sp, fontWeight = FontWeight.SemiBold, modifier = Modifier.padding(top = 8.dp)) }
            Spacer(Modifier.height(16.dp))
            PrimaryButton("Crear cuenta", onClick = {
                val minor = if (opening.isBlank()) 0L else parseAmountToMinor(opening)
                if (minor == null) { error = "Escribe un saldo inicial válido, por ejemplo 250.00."; return@PrimaryButton }
                if (!Regex("^[A-Z]{3}$").matches(currency)) { error = "Elige una moneda o escribe su código ISO de 3 letras."; return@PrimaryButton }
                val result = onSave(name, kind, currency, minor)
                if (result == null) onDismiss() else error = result
            }, modifier = Modifier.fillMaxWidth())
            Spacer(Modifier.height(20.dp))
        }
    }
}

@Composable
private fun AccountDeleteDialog(
    account: AccountBalance,
    transactionCount: Int,
    onDismiss: () -> Unit,
    onConfirm: () -> String?,
) {
    var error by remember { mutableStateOf<String?>(null) }
    DialogShell(onDismiss) {
        Column(Modifier.fillMaxWidth().verticalScroll(rememberScrollState()).padding(horizontal = 20.dp, vertical = 14.dp)) {
            DialogHeader("Eliminar cuenta", "Esta acción no se puede deshacer.", onDismiss)
            Spacer(Modifier.height(14.dp))
            SolesCard(Modifier.fillMaxWidth()) {
                Row(Modifier.fillMaxWidth().padding(16.dp), verticalAlignment = Alignment.CenterVertically) {
                    Box(Modifier.size(42.dp).clip(CircleShape).background(SolesSurface2), contentAlignment = Alignment.Center) {
                        Text(account.account.name.take(1).uppercase(Locale("es", "PE")), color = SolesAccent, fontFamily = SolesDisplay, fontWeight = FontWeight.SemiBold, fontSize = 16.sp)
                    }
                    Spacer(Modifier.width(12.dp))
                    Column(Modifier.weight(1f)) {
                        Text(account.account.name, fontWeight = FontWeight.Bold, fontSize = 15.sp, color = SolesInk)
                        Text(kindLabel(account.account.kind), color = SolesMuted, fontSize = 11.5.sp)
                    }
                    Text(
                        formatMinor(account.balanceMinor, account.account.currency),
                        fontFamily = SolesDisplay, fontWeight = FontWeight.SemiBold, fontSize = 15.sp,
                        color = if (account.balanceMinor < 0) SolesDanger else SolesInk,
                    )
                }
            }
            Spacer(Modifier.height(14.dp))
            Text(
                when (transactionCount) {
                    0 -> "Esta cuenta no tiene movimientos asociados."
                    1 -> "Se eliminará también 1 movimiento de esta cuenta."
                    else -> "Se eliminarán también $transactionCount movimientos de esta cuenta."
                },
                color = SolesInk, fontSize = 14.sp, fontWeight = FontWeight.SemiBold,
            )
            Spacer(Modifier.height(6.dp))
            Text(
                "Desaparecerá de este dispositivo y de los dispositivos sincronizados con el hub. Los presupuestos se conservan.",
                color = SolesMuted, fontSize = 13.sp, lineHeight = 19.sp,
            )
            error?.let { Text(it, color = SolesDanger, fontSize = 12.sp, fontWeight = FontWeight.SemiBold, modifier = Modifier.padding(top = 10.dp)) }
            Spacer(Modifier.height(18.dp))
            Button(
                onClick = { error = onConfirm() },
                modifier = Modifier.fillMaxWidth().height(52.dp).testTag("confirm-delete-account"),
                shape = RoundedCornerShape(16.dp),
                colors = ButtonDefaults.buttonColors(containerColor = SolesDanger, contentColor = SolesBg),
            ) { Text("Eliminar cuenta", fontFamily = SolesBody, fontWeight = FontWeight.Bold, fontSize = 14.sp) }
            Spacer(Modifier.height(4.dp))
            TextButton(onClick = onDismiss, modifier = Modifier.fillMaxWidth()) {
                Text("Cancelar", color = SolesMuted, fontFamily = SolesBody, fontWeight = FontWeight.SemiBold, fontSize = 13.sp)
            }
            Spacer(Modifier.height(16.dp))
        }
    }
}

@Composable
private fun BudgetDialog(data: SolesData, onDismiss: () -> Unit, onSave: (String, Long, String) -> String?) {
    var categoryId by remember { mutableStateOf(data.categories.firstOrNull { it.kind == "expense" }?.id.orEmpty()) }
    var limit by remember { mutableStateOf("") }
    var currency by remember { mutableStateOf("PEN") }
    var error by remember { mutableStateOf<String?>(null) }
    DialogShell(onDismiss) {
        Column(Modifier.fillMaxWidth().verticalScroll(rememberScrollState()).padding(horizontal = 20.dp, vertical = 14.dp)) {
            DialogHeader("Nuevo presupuesto mensual", "Mes: ${monthLabel(currentMonth())} · puedes cambiarlo cuando quieras.", onDismiss)
            Spacer(Modifier.height(12.dp))
            Text("Categoría de gasto", style = MaterialTheme.typography.labelLarge, color = SolesMuted)
            Spacer(Modifier.height(6.dp))
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                data.categories.filter { it.kind == "expense" }.forEach { category -> ChoicePill(category.name, categoryId == category.id) { categoryId = category.id } }
            }
            Spacer(Modifier.height(12.dp))
            OutlinedTextField(value = limit, onValueChange = { limit = it; error = null }, label = { Text("Límite mensual") }, placeholder = { Text("Ej. 600.00") }, singleLine = true, keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal), modifier = Modifier.fillMaxWidth(), shape = RoundedCornerShape(14.dp))
            Spacer(Modifier.height(12.dp))
            Text("Moneda", style = MaterialTheme.typography.labelLarge, color = SolesMuted)
            Spacer(Modifier.height(6.dp))
            CurrencyPicker(selected = currency, options = COMMON_CURRENCIES, allowCustom = true) { currency = it; error = null }
            error?.let { Text(it, color = SolesCoral, fontSize = 12.sp, fontWeight = FontWeight.SemiBold, modifier = Modifier.padding(top = 8.dp)) }
            Spacer(Modifier.height(16.dp))
            PrimaryButton("Guardar presupuesto", onClick = {
                val minor = parseAmountToMinor(limit)
                if (minor == null) { error = "Escribe un límite mayor que cero, por ejemplo 600.00."; return@PrimaryButton }
                if (!Regex("^[A-Z]{3}$").matches(currency)) { error = "Elige una moneda o escribe su código ISO de 3 letras."; return@PrimaryButton }
                val result = onSave(categoryId, minor, currency)
                if (result == null) onDismiss() else error = result
            }, modifier = Modifier.fillMaxWidth())
            Spacer(Modifier.height(20.dp))
        }
    }
}

private val COMMON_CURRENCIES = listOf("PEN", "USD", "EUR", "COP", "MXN", "BRL", "GBP")

@Composable
private fun CurrencyPicker(
    selected: String,
    options: List<String>,
    allowCustom: Boolean,
    onSelect: (String) -> Unit,
) {
    var customOpen by remember { mutableStateOf(allowCustom && selected.isNotEmpty() && selected !in options) }
    var customCode by remember { mutableStateOf(if (customOpen) selected else "") }
    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        options.distinct().forEach { key ->
            ChoicePill(key, !customOpen && selected == key) {
                customOpen = false
                onSelect(key)
            }
        }
        if (allowCustom) {
            ChoicePill("Otra moneda…", customOpen) {
                customOpen = true
                onSelect(if (customCode.length == 3) customCode else "")
            }
        }
    }
    if (allowCustom && customOpen) {
        Spacer(Modifier.height(8.dp))
        OutlinedTextField(
            value = customCode,
            onValueChange = { raw ->
                val next = raw.uppercase(Locale.ROOT).filter { it in 'A'..'Z' }.take(3)
                customCode = next
                onSelect(if (next.length == 3) next else "")
            },
            label = { Text("Código ISO de 3 letras") },
            placeholder = { Text("Ej. BRL, JPY, CAD") },
            singleLine = true,
            modifier = Modifier.fillMaxWidth(),
            shape = RoundedCornerShape(14.dp),
        )
    }
}

private fun currencySymbol(currency: String): String = when (currency) {
    "PEN" -> "S/ "
    "USD" -> "US$ "
    "EUR" -> "€ "
    else -> "$currency "
}

private fun parseHexColor(hex: String): Color {
    val clean = hex.trim().trimStart('#')
    return if (clean.length == 6) {
        runCatching {
            val r = clean.substring(0, 2).toInt(16)
            val g = clean.substring(2, 4).toInt(16)
            val b = clean.substring(4, 6).toInt(16)
            Color(r, g, b)
        }.getOrDefault(SolesTeal)
    } else SolesTeal
}

/** Escribe el CSV en la carpeta privada y abre el selector para compartirlo. */
private fun shareCsv(context: Context, db: LedgerDatabase): File {
    val dir = File(context.filesDir, "exports").apply { mkdirs() }
    val stamp = LocalDateTime.now().format(DateTimeFormatter.ofPattern("yyyyMMdd-HHmmss"))
    val file = File(dir, "soles-movimientos-$stamp.csv")
    file.writeText(db.exportCsv(), Charsets.UTF_8)
    val uri = FileProvider.getUriForFile(context, "${context.packageName}.files", file)
    val send = Intent(Intent.ACTION_SEND).apply {
        type = "text/csv"
        putExtra(Intent.EXTRA_STREAM, uri)
        putExtra(Intent.EXTRA_SUBJECT, "Movimientos SOLES")
        addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
    }
    context.startActivity(Intent.createChooser(send, "Compartir CSV de SOLES"))
    return file
}
