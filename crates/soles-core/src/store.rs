use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

use chrono::{DateTime, Datelike, Local, Utc};
use rusqlite::{params, Connection, OptionalExtension, Row, TransactionBehavior};
use serde_json::Value;
use uuid::Uuid;

use crate::error::{Result, SolesError};
use crate::model::*;

const DEFAULT_CATEGORIES: &[(&str, &str, &str, &str)] = &[
    ("cat-exp-food", "Comida", "expense", "#E07A5F"),
    ("cat-exp-transport", "Transporte", "expense", "#3D8FA3"),
    ("cat-exp-home", "Hogar", "expense", "#B7791F"),
    ("cat-exp-fun", "Ocio", "expense", "#8B6FB0"),
    ("cat-exp-health", "Salud", "expense", "#C65D6F"),
    ("cat-exp-education", "Educación", "expense", "#4B8B6F"),
    ("cat-exp-other", "Otros gastos", "expense", "#6B7A8F"),
    ("cat-inc-salary", "Sueldo", "income", "#2F855A"),
    ("cat-inc-other", "Otros ingresos", "income", "#3D8FA3"),
];

pub struct Store {
    conn: Connection,
    device_id: String,
    db_path: Option<PathBuf>,
}

impl Store {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        let conn = Connection::open(&path)?;
        let mut store = Self::from_connection(conn, Some(path))?;
        store.initialize()?;
        Ok(store)
    }

    pub fn in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        let mut store = Self::from_connection(conn, None)?;
        store.initialize()?;
        Ok(store)
    }

    fn from_connection(conn: Connection, db_path: Option<PathBuf>) -> Result<Self> {
        conn.busy_timeout(Duration::from_secs(5))?;
        Ok(Self {
            conn,
            device_id: String::new(),
            db_path,
        })
    }

    pub fn db_path(&self) -> Option<&Path> {
        self.db_path.as_deref()
    }

    pub fn device_id(&self) -> &str {
        &self.device_id
    }

    fn initialize(&mut self) -> Result<()> {
        self.conn.execute_batch(
            r#"
            PRAGMA foreign_keys = ON;
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            PRAGMA temp_store = MEMORY;
            PRAGMA busy_timeout = 5000;

            CREATE TABLE IF NOT EXISTS meta (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS accounts (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                kind TEXT NOT NULL,
                currency TEXT NOT NULL,
                opening_balance_minor INTEGER NOT NULL DEFAULT 0,
                archived INTEGER NOT NULL DEFAULT 0,
                deleted INTEGER NOT NULL DEFAULT 0,
                version INTEGER NOT NULL DEFAULT 1,
                updated_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS categories (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                kind TEXT NOT NULL,
                color TEXT NOT NULL,
                version INTEGER NOT NULL DEFAULT 1,
                updated_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS transactions (
                id TEXT PRIMARY KEY,
                kind TEXT NOT NULL CHECK (kind IN ('expense','income','transfer')),
                amount_minor INTEGER NOT NULL CHECK (amount_minor > 0),
                currency TEXT NOT NULL,
                account_id TEXT NOT NULL REFERENCES accounts(id),
                to_account_id TEXT REFERENCES accounts(id),
                category_id TEXT REFERENCES categories(id),
                note TEXT NOT NULL DEFAULT '',
                occurred_on TEXT NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                version INTEGER NOT NULL DEFAULT 1,
                deleted INTEGER NOT NULL DEFAULT 0
            );
            CREATE INDEX IF NOT EXISTS idx_tx_date ON transactions(occurred_on DESC);
            CREATE INDEX IF NOT EXISTS idx_tx_account ON transactions(account_id);
            CREATE INDEX IF NOT EXISTS idx_tx_to_account ON transactions(to_account_id);
            CREATE INDEX IF NOT EXISTS idx_tx_category ON transactions(category_id);
            CREATE TABLE IF NOT EXISTS budgets (
                id TEXT PRIMARY KEY,
                month TEXT NOT NULL,
                category_id TEXT NOT NULL REFERENCES categories(id),
                limit_minor INTEGER NOT NULL CHECK (limit_minor > 0),
                currency TEXT NOT NULL,
                version INTEGER NOT NULL DEFAULT 1,
                updated_at TEXT NOT NULL,
                UNIQUE(month, category_id, currency)
            );
            CREATE TABLE IF NOT EXISTS outbox (
                seq INTEGER PRIMARY KEY AUTOINCREMENT,
                op_id TEXT NOT NULL UNIQUE,
                device_id TEXT NOT NULL,
                entity TEXT NOT NULL,
                entity_id TEXT NOT NULL,
                base_version INTEGER NOT NULL,
                new_version INTEGER NOT NULL,
                payload TEXT NOT NULL,
                created_at TEXT NOT NULL,
                synced INTEGER NOT NULL DEFAULT 0
            );
            CREATE INDEX IF NOT EXISTS idx_outbox_synced ON outbox(synced, seq);
            CREATE INDEX IF NOT EXISTS idx_outbox_entity ON outbox(entity, entity_id, seq);
            CREATE TABLE IF NOT EXISTS sync_receipts (
                op_id TEXT PRIMARY KEY,
                resolved_version INTEGER NOT NULL
            );
            "#,
        )?;

        // Las bases de la primera alpha no tenían lápidas de cuenta. La
        // migración se hace aquí, con ALTER TABLE, para no perder sus datos.
        let account_columns: Vec<String> = {
            let mut stmt = self.conn.prepare("PRAGMA table_info(accounts)")?;
            let rows = stmt.query_map([], |row| row.get::<_, String>(1))?;
            rows.collect::<rusqlite::Result<Vec<_>>>()?
        };
        if !account_columns.iter().any(|column| column == "deleted") {
            self.conn
                .execute("ALTER TABLE accounts ADD COLUMN deleted INTEGER NOT NULL DEFAULT 0", [])?;
        }

        let now = now_iso();
        for (id, name, kind, color) in DEFAULT_CATEGORIES {
            self.conn.execute(
                "INSERT OR IGNORE INTO categories (id, name, kind, color, version, updated_at)
                 VALUES (?1, ?2, ?3, ?4, 1, ?5)",
                params![id, name, kind, color, now],
            )?;
        }
        self.conn.execute(
            "INSERT INTO meta (key, value) VALUES ('schema_version', ?1)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![crate::SCHEMA_VERSION.to_string()],
        )?;
        let existing: Option<String> = self
            .conn
            .query_row("SELECT value FROM meta WHERE key = 'device_id'", [], |row| row.get(0))
            .optional()?;
        self.device_id = existing.unwrap_or_else(|| Uuid::new_v4().to_string());
        self.conn.execute(
            "INSERT OR IGNORE INTO meta (key, value) VALUES ('device_id', ?1)",
            params![self.device_id],
        )?;
        self.conn.execute(
            "INSERT OR IGNORE INTO meta (key, value) VALUES ('last_sync_seq', '0')",
            [],
        )?;
        Ok(())
    }

    fn meta_i64(&self, key: &str) -> Result<i64> {
        let value: String = self
            .conn
            .query_row("SELECT value FROM meta WHERE key = ?1", params![key], |row| row.get(0))
            .optional()?
            .unwrap_or_else(|| "0".to_string());
        Ok(value.parse::<i64>().unwrap_or(0))
    }

    fn set_meta(&mut self, key: &str, value: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO meta (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    pub fn last_sync_seq(&self) -> Result<i64> {
        self.meta_i64("last_sync_seq")
    }

    pub fn set_last_sync_seq(&mut self, seq: i64) -> Result<()> {
        self.set_meta("last_sync_seq", &seq.to_string())
    }

    fn log_operation(
        tx: &rusqlite::Transaction<'_>,
        device_id: &str,
        entity: &str,
        entity_id: &str,
        base_version: i64,
        new_version: i64,
        payload: &Value,
        created_at: &str,
        synced: bool,
    ) -> Result<String> {
        let op_id = Uuid::new_v4().to_string();
        Self::log_operation_id(
            tx,
            &op_id,
            device_id,
            entity,
            entity_id,
            base_version,
            new_version,
            payload,
            created_at,
            synced,
        )?;
        Ok(op_id)
    }

    #[allow(clippy::too_many_arguments)]
    fn log_operation_id(
        tx: &rusqlite::Transaction<'_>,
        op_id: &str,
        device_id: &str,
        entity: &str,
        entity_id: &str,
        base_version: i64,
        new_version: i64,
        payload: &Value,
        created_at: &str,
        synced: bool,
    ) -> Result<()> {
        tx.execute(
            "INSERT INTO outbox
             (op_id, device_id, entity, entity_id, base_version, new_version, payload, created_at, synced)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                op_id,
                device_id,
                entity,
                entity_id,
                base_version,
                new_version,
                serde_json::to_string(payload)?,
                created_at,
                if synced { 1 } else { 0 }
            ],
        )?;
        Ok(())
    }

    pub fn list_categories(&self) -> Result<Vec<Category>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, kind, color, version, updated_at FROM categories
             ORDER BY CASE kind WHEN 'expense' THEN 0 ELSE 1 END, rowid",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(Category {
                id: row.get(0)?,
                name: row.get(1)?,
                kind: row.get(2)?,
                color: row.get(3)?,
                version: row.get(4)?,
                updated_at: row.get(5)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    /// Crea una categoría propia (o devuelve la existente si el nombre ya está
    /// en uso para ese tipo). El id es determinista para que dos dispositivos
    /// que escriben el mismo nombre converjan sin duplicarlo tras sincronizar.
    pub fn create_category(&mut self, name: &str, kind: &str) -> Result<Category> {
        let name = normalized_category_name(name);
        if name.is_empty() || name.chars().count() > 48 {
            return Err(SolesError::validation(
                "El nombre de la categoría debe tener entre 1 y 48 caracteres",
            ));
        }
        if CategoryKind::parse(kind).is_none() {
            return Err(SolesError::validation("Tipo de categoría no válido"));
        }
        let folded = name.to_lowercase();
        if let Some(existing) = self
            .list_categories()?
            .into_iter()
            .find(|c| c.kind == kind && c.name.to_lowercase() == folded)
        {
            return Ok(existing);
        }
        let id = custom_category_id(kind, &folded);
        let now = now_iso();
        let category = Category {
            id: id.clone(),
            name,
            kind: kind.to_string(),
            color: custom_category_color(kind, &folded).to_string(),
            version: 1,
            updated_at: now.clone(),
        };
        let tx = self.conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let inserted = tx.execute(
            "INSERT OR IGNORE INTO categories (id, name, kind, color, version, updated_at)
             VALUES (?1, ?2, ?3, ?4, 1, ?5)",
            params![category.id, category.name, category.kind, category.color, now],
        )?;
        if inserted > 0 {
            let payload = serde_json::to_value(&category)?;
            Self::log_operation(
                &tx, &self.device_id, "category", &category.id, 0, 1, &payload, &now, false,
            )?;
        }
        tx.commit()?;
        if inserted > 0 {
            Ok(category)
        } else {
            self.get_category(&id)
        }
    }

    pub fn accounts_with_balances(&self) -> Result<Vec<AccountBalance>> {
        let mut stmt = self.conn.prepare(
            r#"
            SELECT a.id, a.name, a.kind, a.currency, a.opening_balance_minor, a.archived,
                   a.deleted,
                   a.version, a.updated_at,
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
            LEFT JOIN transactions t
              ON (t.account_id = a.id OR t.to_account_id = a.id) AND t.deleted = 0
            WHERE a.archived = 0 AND a.deleted = 0
            GROUP BY a.id
            ORDER BY a.rowid
            "#,
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(AccountBalance {
                account: Account {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    kind: row.get(2)?,
                    currency: row.get(3)?,
                    opening_balance_minor: row.get(4)?,
                    archived: row.get::<_, i64>(5)? != 0,
                    deleted: row.get::<_, i64>(6)? != 0,
                    version: row.get(7)?,
                    updated_at: row.get(8)?,
                },
                balance_minor: row.get(9)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn net_worth_by_currency(&self) -> Result<Vec<CurrencyTotal>> {
        let mut totals: BTreeMap<String, i64> = BTreeMap::new();
        for item in self.accounts_with_balances()? {
            *totals.entry(item.account.currency).or_insert(0) += item.balance_minor;
        }
        Ok(totals
            .into_iter()
            .map(|(currency, balance_minor)| CurrencyTotal {
                currency,
                balance_minor,
            })
            .collect())
    }

    pub fn cashflow_for_month(&self, month: &str) -> Result<Vec<CashflowTotal>> {
        if !valid_month(month) {
            return Err(SolesError::validation("El mes debe tener formato YYYY-MM"));
        }
        let mut stmt = self.conn.prepare(
            "SELECT t.currency,
                    COALESCE(SUM(CASE WHEN t.kind = 'income' THEN t.amount_minor ELSE 0 END), 0),
                    COALESCE(SUM(CASE WHEN t.kind = 'expense' THEN t.amount_minor ELSE 0 END), 0)
             FROM transactions t
             JOIN accounts a ON a.id = t.account_id AND a.deleted = 0
             WHERE t.deleted = 0 AND t.kind IN ('expense','income') AND substr(t.occurred_on, 1, 7) = ?1
             GROUP BY t.currency ORDER BY t.currency",
        )?;
        let rows = stmt.query_map(params![month], |row| {
            Ok(CashflowTotal {
                currency: row.get(0)?,
                income_minor: row.get(1)?,
                expense_minor: row.get(2)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    fn transaction_view_query(limit_clause: &str) -> String {
        format!(
            "SELECT t.id, t.kind, t.amount_minor, t.currency, t.account_id, t.to_account_id,
                    t.category_id, t.note, t.occurred_on, t.created_at, t.updated_at, t.version, t.deleted,
                    a.name AS account_name, ta.name AS to_account_name,
                    c.name AS category_name, c.color AS category_color
             FROM transactions t
             JOIN accounts a ON a.id = t.account_id
             LEFT JOIN accounts ta ON ta.id = t.to_account_id
             LEFT JOIN categories c ON c.id = t.category_id
             WHERE t.deleted = 0 AND a.deleted = 0
               AND (t.to_account_id IS NULL OR ta.deleted = 0)
             ORDER BY t.occurred_on DESC, t.created_at DESC {limit_clause}"
        )
    }

    fn map_transaction_view(row: &Row<'_>) -> rusqlite::Result<TransactionView> {
        Ok(TransactionView {
            transaction: Transaction {
                id: row.get(0)?,
                kind: row.get(1)?,
                amount_minor: row.get(2)?,
                currency: row.get(3)?,
                account_id: row.get(4)?,
                to_account_id: row.get(5)?,
                category_id: row.get(6)?,
                note: row.get(7)?,
                occurred_on: row.get(8)?,
                created_at: row.get(9)?,
                updated_at: row.get(10)?,
                version: row.get(11)?,
                deleted: row.get::<_, i64>(12)? != 0,
            },
            account_name: row.get(13)?,
            to_account_name: row.get(14)?,
            category_name: row.get(15)?,
            category_color: row.get(16)?,
        })
    }

    pub fn list_transactions(&self, limit: usize) -> Result<Vec<TransactionView>> {
        let sql = Self::transaction_view_query("LIMIT ?1");
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(params![limit as i64], Self::map_transaction_view)?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    fn list_all_transaction_views(&self) -> Result<Vec<TransactionView>> {
        let sql = Self::transaction_view_query("");
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map([], Self::map_transaction_view)?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn list_budgets(&self, month: Option<&str>) -> Result<Vec<BudgetProgress>> {
        let mut stmt = self.conn.prepare(
            r#"
            SELECT b.id, b.month, b.category_id, c.name, c.color, b.limit_minor,
                   COALESCE((
                     SELECT SUM(t.amount_minor) FROM transactions t
                     WHERE t.deleted = 0 AND t.kind = 'expense'
                       AND t.category_id = b.category_id
                       AND substr(t.occurred_on, 1, 7) = b.month
                       AND t.currency = b.currency
                       AND EXISTS (SELECT 1 FROM accounts a
                                   WHERE a.id = t.account_id AND a.deleted = 0)
                   ), 0) AS spent_minor,
                   b.currency, b.version
            FROM budgets b JOIN categories c ON c.id = b.category_id
            WHERE (?1 IS NULL OR b.month = ?1)
            ORDER BY b.month DESC, c.name
            "#,
        )?;
        let rows = stmt.query_map(params![month], |row| {
            Ok(BudgetProgress {
                id: row.get(0)?,
                month: row.get(1)?,
                category_id: row.get(2)?,
                category_name: row.get(3)?,
                category_color: row.get(4)?,
                limit_minor: row.get(5)?,
                spent_minor: row.get(6)?,
                currency: row.get(7)?,
                version: row.get(8)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    fn validate_currency(currency: &str) -> Result<()> {
        if currency.len() == 3
            && currency.bytes().all(|b| b.is_ascii_uppercase())
        {
            Ok(())
        } else {
            Err(SolesError::validation(
                "La moneda debe ser un código ISO de tres letras, por ejemplo PEN o USD",
            ))
        }
    }

    pub fn create_account(
        &mut self,
        name: &str,
        kind: &str,
        currency: &str,
        opening_balance_minor: i64,
    ) -> Result<Account> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 80 {
            return Err(SolesError::validation("El nombre de la cuenta debe tener entre 1 y 80 caracteres"));
        }
        if AccountKind::parse(kind).is_none() {
            return Err(SolesError::validation("Tipo de cuenta no válido"));
        }
        let currency = currency.trim().to_uppercase();
        Self::validate_currency(&currency)?;
        let now = now_iso();
        let account = Account {
            id: Uuid::new_v4().to_string(),
            name: name.to_string(),
            kind: kind.to_string(),
            currency,
            opening_balance_minor,
            archived: false,
            deleted: false,
            version: 1,
            updated_at: now.clone(),
        };
        let payload = serde_json::to_value(&account)?;
        let tx = self.conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "INSERT INTO accounts
             (id, name, kind, currency, opening_balance_minor, archived, deleted, version, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, 0, 0, ?6, ?7)",
            params![
                account.id,
                account.name,
                account.kind,
                account.currency,
                account.opening_balance_minor,
                account.version,
                account.updated_at
            ],
        )?;
        Self::log_operation(
            &tx, &self.device_id, "account", &account.id, 0, 1, &payload, &now, false,
        )?;
        tx.commit()?;
        Ok(account)
    }

    fn get_account(&self, id: &str) -> Result<Account> {
        self.conn
            .query_row(
                "SELECT id, name, kind, currency, opening_balance_minor, archived, deleted, version, updated_at
                 FROM accounts WHERE id = ?1",
                params![id],
                |row| {
                    Ok(Account {
                        id: row.get(0)?,
                        name: row.get(1)?,
                        kind: row.get(2)?,
                        currency: row.get(3)?,
                        opening_balance_minor: row.get(4)?,
                        archived: row.get::<_, i64>(5)? != 0,
                        deleted: row.get::<_, i64>(6)? != 0,
                        version: row.get(7)?,
                        updated_at: row.get(8)?,
                    })
                },
            )
            .optional()?
            .ok_or_else(|| SolesError::NotFound("Cuenta no encontrada".into()))
    }

    fn get_category(&self, id: &str) -> Result<Category> {
        self.conn
            .query_row(
                "SELECT id, name, kind, color, version, updated_at FROM categories WHERE id = ?1",
                params![id],
                |row| {
                    Ok(Category {
                        id: row.get(0)?,
                        name: row.get(1)?,
                        kind: row.get(2)?,
                        color: row.get(3)?,
                        version: row.get(4)?,
                        updated_at: row.get(5)?,
                    })
                },
            )
            .optional()?
            .ok_or_else(|| SolesError::NotFound("Categoría no encontrada".into()))
    }

    fn get_transaction(&self, id: &str) -> Result<Transaction> {
        self.conn
            .query_row(
                "SELECT id, kind, amount_minor, currency, account_id, to_account_id, category_id,
                        note, occurred_on, created_at, updated_at, version, deleted
                 FROM transactions WHERE id = ?1",
                params![id],
                |row| {
                    Ok(Transaction {
                        id: row.get(0)?,
                        kind: row.get(1)?,
                        amount_minor: row.get(2)?,
                        currency: row.get(3)?,
                        account_id: row.get(4)?,
                        to_account_id: row.get(5)?,
                        category_id: row.get(6)?,
                        note: row.get(7)?,
                        occurred_on: row.get(8)?,
                        created_at: row.get(9)?,
                        updated_at: row.get(10)?,
                        version: row.get(11)?,
                        deleted: row.get::<_, i64>(12)? != 0,
                    })
                },
            )
            .optional()?
            .ok_or_else(|| SolesError::NotFound("Movimiento no encontrado".into()))
    }

    pub fn add_transaction(&mut self, input: NewTransaction) -> Result<Transaction> {
        if input.amount_minor <= 0 {
            return Err(SolesError::validation("El importe debe ser mayor que cero"));
        }
        if !valid_date(&input.occurred_on) {
            return Err(SolesError::validation("La fecha debe tener formato YYYY-MM-DD"));
        }
        let note = input.note.trim();
        if note.chars().count() > 500 {
            return Err(SolesError::validation("La nota no puede superar 500 caracteres"));
        }
        let account = self.get_account(&input.account_id)?;
        if account.deleted {
            return Err(SolesError::validation("La cuenta fue eliminada"));
        }
        if account.archived {
            return Err(SolesError::validation("La cuenta está archivada"));
        }
        let kind = input.kind.as_str();
        let to_account_id = match input.kind {
            TxKind::Transfer => {
                let target = input
                    .to_account_id
                    .as_deref()
                    .filter(|id| !id.is_empty())
                    .ok_or_else(|| SolesError::validation("Elige la cuenta de destino"))?;
                if target == account.id {
                    return Err(SolesError::validation("La cuenta de destino debe ser distinta"));
                }
                let target_account = self.get_account(target)?;
                if target_account.deleted {
                    return Err(SolesError::validation("La cuenta de destino fue eliminada"));
                }
                if target_account.archived {
                    return Err(SolesError::validation("La cuenta de destino está archivada"));
                }
                if target_account.currency != account.currency {
                    return Err(SolesError::validation(
                        "Por ahora las transferencias deben ser entre cuentas de la misma moneda",
                    ));
                }
                Some(target.to_string())
            }
            TxKind::Expense | TxKind::Income => {
                let category_id = input
                    .category_id
                    .as_deref()
                    .filter(|id| !id.is_empty())
                    .ok_or_else(|| SolesError::validation("Elige una categoría"))?;
                let category = self.get_category(category_id)?;
                if category.kind != kind {
                    return Err(SolesError::validation(
                        "La categoría no corresponde al tipo de movimiento",
                    ));
                }
                None
            }
        };
        let category_id = if input.kind == TxKind::Transfer {
            None
        } else {
            input.category_id.clone()
        };
        let now = now_iso();
        let tx_item = Transaction {
            id: Uuid::new_v4().to_string(),
            kind: kind.to_string(),
            amount_minor: input.amount_minor,
            currency: account.currency,
            account_id: account.id,
            to_account_id,
            category_id,
            note: note.to_string(),
            occurred_on: input.occurred_on,
            created_at: now.clone(),
            updated_at: now.clone(),
            version: 1,
            deleted: false,
        };
        let payload = serde_json::to_value(&tx_item)?;
        let tx = self.conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "INSERT INTO transactions
             (id, kind, amount_minor, currency, account_id, to_account_id, category_id, note,
              occurred_on, created_at, updated_at, version, deleted)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, 1, 0)",
            params![
                tx_item.id,
                tx_item.kind,
                tx_item.amount_minor,
                tx_item.currency,
                tx_item.account_id,
                tx_item.to_account_id,
                tx_item.category_id,
                tx_item.note,
                tx_item.occurred_on,
                tx_item.created_at,
                tx_item.updated_at
            ],
        )?;
        Self::log_operation(
            &tx, &self.device_id, "transaction", &tx_item.id, 0, 1, &payload, &now, false,
        )?;
        tx.commit()?;
        Ok(tx_item)
    }

    pub fn delete_transaction(&mut self, id: &str) -> Result<()> {
        let mut item = self.get_transaction(id)?;
        if item.deleted {
            return Ok(());
        }
        let old_version = item.version;
        item.deleted = true;
        item.version = old_version + 1;
        item.updated_at = now_iso();
        let payload = serde_json::to_value(&item)?;
        let tx = self.conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "UPDATE transactions SET deleted = 1, version = ?1, updated_at = ?2 WHERE id = ?3",
            params![item.version, item.updated_at, item.id],
        )?;
        Self::log_operation(
            &tx,
            &self.device_id,
            "transaction",
            &item.id,
            old_version,
            item.version,
            &payload,
            &item.updated_at,
            false,
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Borra una cuenta lógicamente y marca también sus movimientos. Las
    /// lápidas son operaciones normales: así el borrado se sincroniza y una
    /// cuenta vieja no puede resucitar por llegar tarde otro dispositivo.
    /// Devuelve cuántos movimientos se retiraron con ella.
    pub fn delete_account(&mut self, id: &str) -> Result<usize> {
        let mut account = self.get_account(id)?;
        if account.deleted {
            return Ok(0);
        }
        let now = now_iso();
        let tx = self.conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let moved = Self::tombstone_transactions_for_account(
            &tx, &account.id, &self.device_id, &now, false,
        )?;
        let old_version = account.version;
        account.deleted = true;
        account.version = old_version + 1;
        account.updated_at = now.clone();
        let payload = serde_json::to_value(&account)?;
        Self::upsert_payload(&tx, "account", &payload)?;
        Self::log_operation(
            &tx,
            &self.device_id,
            "account",
            &account.id,
            old_version,
            account.version,
            &payload,
            &now,
            false,
        )?;
        tx.commit()?;
        Ok(moved)
    }

    /// Movimientos activos que se retirarían al borrar esta cuenta.
    pub fn count_account_transactions(&self, account_id: &str) -> Result<usize> {
        let count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM transactions
             WHERE deleted = 0 AND (account_id = ?1 OR to_account_id = ?1)",
            params![account_id],
            |row| row.get(0),
        )?;
        Ok(count as usize)
    }

    fn tombstone_transactions_for_account(
        tx: &rusqlite::Transaction<'_>,
        account_id: &str,
        device_id: &str,
        now: &str,
        synced: bool,
    ) -> Result<usize> {
        let ids: Vec<String> = {
            let mut stmt = tx.prepare(
                "SELECT id FROM transactions
                 WHERE deleted = 0 AND (account_id = ?1 OR to_account_id = ?1)
                 ORDER BY created_at",
            )?;
            let rows = stmt.query_map(params![account_id], |row| row.get(0))?;
            rows.collect::<rusqlite::Result<Vec<String>>>()?
        };
        let mut moved = 0;
        for id in ids {
            let mut item = tx.query_row(
                "SELECT id, kind, amount_minor, currency, account_id, to_account_id, category_id,
                        note, occurred_on, created_at, updated_at, version, deleted
                 FROM transactions WHERE id = ?1",
                params![id],
                |row| {
                    Ok(Transaction {
                        id: row.get(0)?,
                        kind: row.get(1)?,
                        amount_minor: row.get(2)?,
                        currency: row.get(3)?,
                        account_id: row.get(4)?,
                        to_account_id: row.get(5)?,
                        category_id: row.get(6)?,
                        note: row.get(7)?,
                        occurred_on: row.get(8)?,
                        created_at: row.get(9)?,
                        updated_at: row.get(10)?,
                        version: row.get(11)?,
                        deleted: row.get::<_, i64>(12)? != 0,
                    })
                },
            )?;
            let old_version = item.version;
            item.deleted = true;
            item.version = old_version + 1;
            item.updated_at = now.to_string();
            let payload = serde_json::to_value(&item)?;
            Self::upsert_payload(tx, "transaction", &payload)?;
            Self::log_operation(
                tx,
                device_id,
                "transaction",
                &item.id,
                old_version,
                item.version,
                &payload,
                now,
                synced,
            )?;
            moved += 1;
        }
        Ok(moved)
    }

    pub fn set_budget(
        &mut self,
        month: &str,
        category_id: &str,
        limit_minor: i64,
        currency: &str,
    ) -> Result<Budget> {
        if !valid_month(month) {
            return Err(SolesError::validation("El mes debe tener formato YYYY-MM"));
        }
        if limit_minor <= 0 {
            return Err(SolesError::validation("El límite debe ser mayor que cero"));
        }
        let currency = currency.trim().to_uppercase();
        Self::validate_currency(&currency)?;
        let category = self.get_category(category_id)?;
        if category.kind != "expense" {
            return Err(SolesError::validation("El presupuesto debe usar una categoría de gasto"));
        }
        let now = now_iso();
        let existing: Option<(String, i64)> = self
            .conn
            .query_row(
                "SELECT id, version FROM budgets WHERE month = ?1 AND category_id = ?2 AND currency = ?3",
                params![month, category_id, currency],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        let budget = if let Some((id, version)) = existing {
            Budget {
                id,
                month: month.to_string(),
                category_id: category_id.to_string(),
                limit_minor,
                currency,
                version: version + 1,
                updated_at: now,
            }
        } else {
            Budget {
                // La identidad de un presupuesto es su mes, categoría y moneda.
                // Un id determinista evita que dos dispositivos creen el mismo
                // presupuesto con ids distintos al sincronizar por primera vez.
                id: format!("budget:{month}:{category_id}:{currency}"),
                month: month.to_string(),
                category_id: category_id.to_string(),
                limit_minor,
                currency,
                version: 1,
                updated_at: now,
            }
        };
        let payload = serde_json::to_value(&budget)?;
        let tx = self.conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        if budget.version == 1 {
            tx.execute(
                "INSERT INTO budgets (id, month, category_id, limit_minor, currency, version, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, 1, ?6)",
                params![
                    budget.id,
                    budget.month,
                    budget.category_id,
                    budget.limit_minor,
                    budget.currency,
                    budget.updated_at
                ],
            )?;
            Self::log_operation(
                &tx,
                &self.device_id,
                "budget",
                &budget.id,
                0,
                1,
                &payload,
                &budget.updated_at,
                false,
            )?;
        } else {
            tx.execute(
                "UPDATE budgets SET limit_minor = ?1, version = ?2, updated_at = ?3 WHERE id = ?4",
                params![budget.limit_minor, budget.version, budget.updated_at, budget.id],
            )?;
            Self::log_operation(
                &tx,
                &self.device_id,
                "budget",
                &budget.id,
                budget.version - 1,
                budget.version,
                &payload,
                &budget.updated_at,
                false,
            )?;
        }
        tx.commit()?;
        Ok(budget)
    }

    /// Datos de ejemplo para desarrollo y pruebas. No se llama automáticamente
    /// desde el núcleo; cada interfaz decide cuándo ofrecerlo.
    pub fn seed_demo(&mut self) -> Result<bool> {
        let existing: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM accounts WHERE deleted = 0", [], |row| row.get(0))?;
        if existing > 0 {
            return Ok(false);
        }
        let today = Local::now().date_naive();
        let day = |d: u32| -> String {
            let clamped = d.min(today.day()).max(1);
            format!("{:04}-{:02}-{:02}", today.year(), today.month(), clamped)
        };
        let cash = self.create_account("Efectivo", "cash", "PEN", 25000)?;
        let main = self.create_account("Cuenta principal", "bank", "PEN", 185000)?;
        let savings = self.create_account("Ahorros", "savings", "USD", 80000)?;
        let _ = savings;

        self.add_transaction(NewTransaction {
            kind: TxKind::Income,
            amount_minor: 285000,
            account_id: main.id.clone(),
            to_account_id: None,
            category_id: Some("cat-inc-salary".into()),
            note: "Sueldo del mes".into(),
            occurred_on: day(1),
        })?;
        self.add_transaction(NewTransaction {
            kind: TxKind::Expense,
            amount_minor: 95000,
            account_id: main.id.clone(),
            to_account_id: None,
            category_id: Some("cat-exp-home".into()),
            note: "Alquiler".into(),
            occurred_on: day(2),
        })?;
        self.add_transaction(NewTransaction {
            kind: TxKind::Expense,
            amount_minor: 18450,
            account_id: main.id.clone(),
            to_account_id: None,
            category_id: Some("cat-exp-food".into()),
            note: "Supermercado".into(),
            occurred_on: day(3),
        })?;
        self.add_transaction(NewTransaction {
            kind: TxKind::Expense,
            amount_minor: 4800,
            account_id: cash.id.clone(),
            to_account_id: None,
            category_id: Some("cat-exp-transport".into()),
            note: "Metro y bus".into(),
            occurred_on: day(4),
        })?;
        self.add_transaction(NewTransaction {
            kind: TxKind::Expense,
            amount_minor: 3200,
            account_id: cash.id.clone(),
            to_account_id: None,
            category_id: Some("cat-exp-fun".into()),
            note: "Café y cine".into(),
            occurred_on: day(5),
        })?;
        self.add_transaction(NewTransaction {
            kind: TxKind::Transfer,
            amount_minor: 20000,
            account_id: main.id.clone(),
            to_account_id: Some(cash.id.clone()),
            category_id: None,
            note: "Retiro para la semana".into(),
            occurred_on: day(5),
        })?;
        self.add_transaction(NewTransaction {
            kind: TxKind::Income,
            amount_minor: 12000,
            account_id: cash.id.clone(),
            to_account_id: None,
            category_id: Some("cat-inc-other".into()),
            note: "Venta de usados".into(),
            occurred_on: day(6),
        })?;
        self.add_transaction(NewTransaction {
            kind: TxKind::Expense,
            amount_minor: 1250,
            account_id: cash.id,
            to_account_id: None,
            category_id: Some("cat-exp-food".into()),
            note: "Menú del día".into(),
            occurred_on: day(7),
        })?;
        let month = current_month();
        self.set_budget(&month, "cat-exp-food", 60000, "PEN")?;
        self.set_budget(&month, "cat-exp-transport", 18000, "PEN")?;
        self.set_budget(&month, "cat-exp-fun", 20000, "PEN")?;
        Ok(true)
    }

    fn minor_as_decimal(minor: i64) -> String {
        let sign = if minor < 0 { "-" } else { "" };
        let abs = minor.unsigned_abs();
        format!("{}{}.{:02}", sign, abs / 100, abs % 100)
    }

    pub fn export_csv_string(&self) -> Result<String> {
        let mut writer = csv::WriterBuilder::new().from_writer(vec![]);
        writer.write_record([
            "id", "fecha", "tipo", "importe", "moneda", "cuenta", "cuenta_destino",
            "categoria", "nota", "version",
        ])?;
        for view in self.list_all_transaction_views()? {
            let t = view.transaction;
            writer.write_record([
                t.id,
                t.occurred_on,
                t.kind,
                Self::minor_as_decimal(t.amount_minor),
                t.currency,
                view.account_name,
                view.to_account_name.unwrap_or_default(),
                view.category_name.unwrap_or_default(),
                t.note,
                t.version.to_string(),
            ])?;
        }
        writer.flush()?;
        let bytes = writer.into_inner().map_err(|e| SolesError::Io(std::io::Error::other(e.to_string())))?;
        Ok(String::from_utf8(bytes).map_err(|e| SolesError::Io(std::io::Error::other(e.to_string())))?)
    }

    pub fn write_csv(&self, path: impl AsRef<Path>) -> Result<()> {
        std::fs::write(path, self.export_csv_string()?)?;
        Ok(())
    }

    pub fn snapshot(&self) -> Result<Snapshot> {
        let accounts = self
            .conn
            .prepare("SELECT id, name, kind, currency, opening_balance_minor, archived, deleted, version, updated_at FROM accounts ORDER BY rowid")?
            .query_map([], |row| {
                Ok(Account {
                    id: row.get(0)?, name: row.get(1)?, kind: row.get(2)?, currency: row.get(3)?,
                    opening_balance_minor: row.get(4)?, archived: row.get::<_, i64>(5)? != 0,
                    deleted: row.get::<_, i64>(6)? != 0,
                    version: row.get(7)?, updated_at: row.get(8)?,
                })
            })?.collect::<rusqlite::Result<Vec<_>>>()?;
        let categories = self.list_categories()?;
        let transactions = self
            .conn
            .prepare("SELECT id, kind, amount_minor, currency, account_id, to_account_id, category_id, note, occurred_on, created_at, updated_at, version, deleted FROM transactions ORDER BY occurred_on DESC, created_at DESC")?
            .query_map([], |row| {
                Ok(Transaction {
                    id: row.get(0)?, kind: row.get(1)?, amount_minor: row.get(2)?, currency: row.get(3)?,
                    account_id: row.get(4)?, to_account_id: row.get(5)?, category_id: row.get(6)?,
                    note: row.get(7)?, occurred_on: row.get(8)?, created_at: row.get(9)?, updated_at: row.get(10)?,
                    version: row.get(11)?, deleted: row.get::<_, i64>(12)? != 0,
                })
            })?.collect::<rusqlite::Result<Vec<_>>>()?;
        let budgets = self
            .conn
            .prepare("SELECT id, month, category_id, limit_minor, currency, version, updated_at FROM budgets ORDER BY month DESC")?
            .query_map([], |row| {
                Ok(Budget {
                    id: row.get(0)?, month: row.get(1)?, category_id: row.get(2)?, limit_minor: row.get(3)?,
                    currency: row.get(4)?, version: row.get(5)?, updated_at: row.get(6)?,
                })
            })?.collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(Snapshot {
            schema_version: crate::SCHEMA_VERSION,
            exported_at: now_iso(),
            device_id: self.device_id.clone(),
            accounts,
            categories,
            transactions,
            budgets,
            last_sync_seq: self.last_sync_seq()?,
        })
    }

    pub fn write_backup_json(&self, path: impl AsRef<Path>) -> Result<()> {
        std::fs::write(path, serde_json::to_string_pretty(&self.snapshot()?)?)?;
        Ok(())
    }

    /// Reemplaza los datos locales con un respaldo JSON después de validarlo.
    /// Conserva la identidad de este dispositivo y reinicia el cursor de
    /// sincronización; no toca la configuración del hub.
    pub fn import_backup_json(&mut self, json: &str) -> Result<usize> {
        let backup: Snapshot = serde_json::from_str(json)?;
        if backup.schema_version < 1 || backup.schema_version > crate::SCHEMA_VERSION {
            return Err(SolesError::validation(format!(
                "El respaldo usa el esquema {} y esta versión de SOLES admite hasta el {}",
                backup.schema_version,
                crate::SCHEMA_VERSION
            )));
        }

        let mut account_ids = HashSet::new();
        for account in &backup.accounts {
            if !account_ids.insert(account.id.as_str()) {
                return Err(SolesError::validation("El respaldo tiene cuentas repetidas"));
            }
            Self::validate_account_payload(account)?;
        }
        let mut category_ids = HashSet::new();
        for category in &backup.categories {
            if !category_ids.insert(category.id.as_str()) {
                return Err(SolesError::validation("El respaldo tiene categorías repetidas"));
            }
            Self::validate_category_payload(category)?;
        }
        let mut transaction_ids = HashSet::new();
        for transaction in &backup.transactions {
            if !transaction_ids.insert(transaction.id.as_str()) {
                return Err(SolesError::validation("El respaldo tiene movimientos repetidos"));
            }
            Self::validate_transaction_payload(transaction)?;
            Self::validate_currency(&transaction.currency)?;
            if !account_ids.contains(transaction.account_id.as_str()) {
                return Err(SolesError::validation("Un movimiento referencia una cuenta que no está en el respaldo"));
            }
            if let Some(to_account) = transaction.to_account_id.as_deref() {
                if !account_ids.contains(to_account) {
                    return Err(SolesError::validation("Una transferencia referencia una cuenta que no está en el respaldo"));
                }
            }
            if let Some(category) = transaction.category_id.as_deref() {
                if !category_ids.contains(category) {
                    return Err(SolesError::validation("Un movimiento referencia una categoría que no está en el respaldo"));
                }
            }
        }
        let mut budget_ids = HashSet::new();
        for budget in &backup.budgets {
            if !budget_ids.insert(budget.id.as_str()) {
                return Err(SolesError::validation("El respaldo tiene presupuestos repetidos"));
            }
            Self::validate_budget_payload(budget)?;
            if !category_ids.contains(budget.category_id.as_str()) {
                return Err(SolesError::validation("Un presupuesto referencia una categoría que no está en el respaldo"));
            }
        }

        let tx = self.conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute("DELETE FROM budgets", [])?;
        tx.execute("DELETE FROM transactions", [])?;
        tx.execute("DELETE FROM accounts", [])?;
        tx.execute("DELETE FROM categories", [])?;
        tx.execute("DELETE FROM outbox", [])?;
        tx.execute("DELETE FROM sync_receipts", [])?;
        tx.execute(
            "INSERT INTO meta (key, value) VALUES ('last_sync_seq', '0')
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            [],
        )?;
        tx.execute("DELETE FROM meta WHERE key = 'changes_etag'", [])?;
        for category in &backup.categories {
            tx.execute(
                "INSERT INTO categories (id, name, kind, color, version, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![category.id, category.name, category.kind, category.color,
                    category.version, category.updated_at],
            )?;
        }
        for account in &backup.accounts {
            tx.execute(
                "INSERT INTO accounts (id, name, kind, currency, opening_balance_minor,
                    archived, deleted, version, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![account.id, account.name, account.kind, account.currency,
                    account.opening_balance_minor, account.archived as i64,
                    account.deleted as i64, account.version, account.updated_at],
            )?;
        }
        for transaction in &backup.transactions {
            tx.execute(
                "INSERT INTO transactions (id, kind, amount_minor, currency, account_id,
                    to_account_id, category_id, note, occurred_on, created_at,
                    updated_at, version, deleted)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
                params![transaction.id, transaction.kind, transaction.amount_minor,
                    transaction.currency, transaction.account_id, transaction.to_account_id,
                    transaction.category_id, transaction.note, transaction.occurred_on,
                    transaction.created_at, transaction.updated_at, transaction.version,
                    transaction.deleted as i64],
            )?;
        }
        for budget in &backup.budgets {
            tx.execute(
                "INSERT INTO budgets (id, month, category_id, limit_minor, currency,
                    version, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![budget.id, budget.month, budget.category_id, budget.limit_minor,
                    budget.currency, budget.version, budget.updated_at],
            )?;
        }
        tx.commit()?;
        Ok(backup.transactions.len())
    }

    pub fn pending_ops(&self) -> Result<Vec<SyncOp>> {
        let mut stmt = self.conn.prepare(
            "SELECT op_id, entity, entity_id, base_version, new_version, payload, created_at
             FROM outbox WHERE synced = 0 ORDER BY seq ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            let payload: String = row.get(5)?;
            Ok((
                row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, String>(2)?,
                row.get::<_, i64>(3)?, row.get::<_, i64>(4)?, payload, row.get::<_, String>(6)?,
            ))
        })?;
        let mut result = Vec::new();
        for item in rows {
            let (op_id, entity, entity_id, base_version, new_version, payload, created_at) = item?;
            result.push(SyncOp {
                op_id, entity, entity_id, base_version, new_version,
                payload: serde_json::from_str(&payload)?, created_at,
            });
        }
        Ok(result)
    }

    pub fn mark_ops_synced(&mut self, op_ids: &[String]) -> Result<()> {
        let tx = self.conn.transaction()?;
        for op_id in op_ids {
            tx.execute("UPDATE outbox SET synced = 1 WHERE op_id = ?1", params![op_id])?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn pull_changes(&self, since: i64, limit: usize) -> Result<Vec<SyncChange>> {
        let mut stmt = self.conn.prepare(
            "SELECT seq, op_id, entity, entity_id, base_version, new_version, payload, created_at
             FROM outbox WHERE seq > ?1 ORDER BY seq ASC LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![since, limit as i64], |row| {
            let payload: String = row.get(6)?;
            Ok((
                row.get::<_, i64>(0)?, row.get::<_, String>(1)?, row.get::<_, String>(2)?,
                row.get::<_, String>(3)?, row.get::<_, i64>(4)?, row.get::<_, i64>(5)?, payload, row.get::<_, String>(7)?,
            ))
        })?;
        let mut result = Vec::new();
        for item in rows {
            let (seq, op_id, entity, entity_id, base_version, new_version, payload, created_at) = item?;
            result.push(SyncChange {
                seq, op_id, entity, entity_id, base_version, new_version,
                payload: serde_json::from_str(&payload)?, created_at,
            });
        }
        Ok(result)
    }

    fn current_payload(&self, entity: &str, id: &str) -> Result<Option<(i64, Value)>> {
        match entity {
            "account" => {
                let value = self.get_account(id);
                match value {
                    Ok(a) => Ok(Some((a.version, serde_json::to_value(a)?))),
                    Err(SolesError::NotFound(_)) => Ok(None),
                    Err(e) => Err(e),
                }
            }
            "transaction" => {
                let value = self.get_transaction(id);
                match value {
                    Ok(t) => Ok(Some((t.version, serde_json::to_value(t)?))),
                    Err(SolesError::NotFound(_)) => Ok(None),
                    Err(e) => Err(e),
                }
            }
            "budget" => {
                let row: Option<(i64, String)> = self.conn.query_row(
                    "SELECT version, json_object('id', id, 'month', month, 'category_id', category_id,
                     'limit_minor', limit_minor, 'currency', currency, 'version', version, 'updated_at', updated_at)
                     FROM budgets WHERE id = ?1",
                    params![id], |row| Ok((row.get(0)?, row.get(1)?)),
                ).optional()?;
                Ok(row.map(|(v, p)| (v, serde_json::from_str(&p).unwrap_or(Value::Null))))
            }
            "category" => match self.get_category(id) {
                Ok(category) => Ok(Some((category.version, serde_json::to_value(category)?))),
                Err(SolesError::NotFound(_)) => Ok(None),
                Err(error) => Err(error),
            },
            other => Err(SolesError::validation(format!("Entidad no sincronizable: {other}"))),
        }
    }

    fn upsert_payload(conn: &Connection, entity: &str, payload: &Value) -> Result<()> {
        // Se llama dentro de una transacción ya abierta por quien invoca.
        match entity {
            "account" => {
                let a: Account = serde_json::from_value(payload.clone())?;
                Self::validate_account_payload(&a)?;
                conn.execute(
                    "INSERT INTO accounts (id, name, kind, currency, opening_balance_minor, archived, deleted, version, updated_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
                     ON CONFLICT(id) DO UPDATE SET name=excluded.name, kind=excluded.kind, currency=excluded.currency,
                       opening_balance_minor=excluded.opening_balance_minor, archived=excluded.archived, deleted=excluded.deleted,
                       version=excluded.version, updated_at=excluded.updated_at",
                    params![a.id, a.name, a.kind, a.currency, a.opening_balance_minor,
                        if a.archived {1} else {0}, if a.deleted {1} else {0}, a.version, a.updated_at],
                )?;
            }
            "transaction" => {
                let t: Transaction = serde_json::from_value(payload.clone())?;
                Self::validate_transaction_payload(&t)?;
                conn.execute(
                    "INSERT INTO transactions (id, kind, amount_minor, currency, account_id, to_account_id, category_id,
                       note, occurred_on, created_at, updated_at, version, deleted)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)
                     ON CONFLICT(id) DO UPDATE SET kind=excluded.kind, amount_minor=excluded.amount_minor,
                       currency=excluded.currency, account_id=excluded.account_id, to_account_id=excluded.to_account_id,
                       category_id=excluded.category_id, note=excluded.note, occurred_on=excluded.occurred_on,
                       created_at=excluded.created_at, updated_at=excluded.updated_at, version=excluded.version,
                       deleted=excluded.deleted",
                    params![t.id, t.kind, t.amount_minor, t.currency, t.account_id, t.to_account_id, t.category_id,
                        t.note, t.occurred_on, t.created_at, t.updated_at, t.version, if t.deleted {1} else {0}],
                )?;
            }
            "budget" => {
                let b: Budget = serde_json::from_value(payload.clone())?;
                Self::validate_budget_payload(&b)?;
                conn.execute(
                    "INSERT INTO budgets (id, month, category_id, limit_minor, currency, version, updated_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                     ON CONFLICT(id) DO UPDATE SET month=excluded.month, category_id=excluded.category_id,
                       limit_minor=excluded.limit_minor, currency=excluded.currency, version=excluded.version, updated_at=excluded.updated_at",
                    params![b.id, b.month, b.category_id, b.limit_minor, b.currency, b.version, b.updated_at],
                )?;
            }
            "category" => {
                let c: Category = serde_json::from_value(payload.clone())?;
                Self::validate_category_payload(&c)?;
                conn.execute(
                    "INSERT INTO categories (id, name, kind, color, version, updated_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                     ON CONFLICT(id) DO UPDATE SET name=excluded.name, kind=excluded.kind,
                       color=excluded.color, version=excluded.version, updated_at=excluded.updated_at",
                    params![c.id, c.name, c.kind, c.color, c.version, c.updated_at],
                )?;
            }
            other => return Err(SolesError::validation(format!("Entidad no sincronizable: {other}"))),
        }
        Ok(())
    }

    fn validate_account_payload(a: &Account) -> Result<()> {
        if a.id.is_empty() || a.name.trim().is_empty() || a.version < 1 || AccountKind::parse(&a.kind).is_none() {
            return Err(SolesError::validation("Payload de cuenta inválido"));
        }
        Self::validate_currency(&a.currency)
    }

    fn validate_transaction_payload(t: &Transaction) -> Result<()> {
        if t.id.is_empty() || t.amount_minor <= 0 || t.version < 1 || TxKind::parse(&t.kind).is_none() || !valid_date(&t.occurred_on) {
            return Err(SolesError::validation("Payload de movimiento inválido"));
        }
        if t.kind == "transfer" && (t.to_account_id.is_none() || t.to_account_id == Some(t.account_id.clone())) {
            return Err(SolesError::validation("Transferencia inválida"));
        }
        Ok(())
    }

    fn validate_budget_payload(b: &Budget) -> Result<()> {
        if b.id.is_empty() || b.limit_minor <= 0 || b.version < 1 || !valid_month(&b.month) {
            return Err(SolesError::validation("Payload de presupuesto inválido"));
        }
        Self::validate_currency(&b.currency)
    }

    fn validate_category_payload(category: &Category) -> Result<()> {
        let name = category.name.trim();
        if category.id.is_empty()
            || name.is_empty()
            || name.chars().count() > 48
            || category.version < 1
            || CategoryKind::parse(&category.kind).is_none()
        {
            return Err(SolesError::validation("Payload de categoría inválido"));
        }
        Ok(())
    }

    fn lww_incoming_wins(
        &self,
        entity: &str,
        entity_id: &str,
        current: &Value,
        incoming: &Value,
        incoming_op_id: &str,
    ) -> Result<bool> {
        let current_updated = current.get("updated_at").and_then(Value::as_str).unwrap_or("");
        let incoming_updated = incoming.get("updated_at").and_then(Value::as_str).unwrap_or("");
        let current_time = DateTime::parse_from_rfc3339(current_updated).ok().map(|value| value.with_timezone(&Utc));
        let incoming_time = DateTime::parse_from_rfc3339(incoming_updated).ok().map(|value| value.with_timezone(&Utc));
        if let (Some(current_time), Some(incoming_time)) = (current_time, incoming_time) {
            if current_time != incoming_time {
                return Ok(incoming_time > current_time);
            }
        } else if current_updated != incoming_updated {
            // Una fecha no RFC 3339 no debe tumbar el hub; el desempate sigue
            // siendo determinista y queda documentado como lexicográfico.
            return Ok(incoming_updated > current_updated);
        }
        let previous_op: Option<String> = self
            .conn
            .query_row(
                "SELECT op_id FROM outbox WHERE entity = ?1 AND entity_id = ?2 ORDER BY seq DESC LIMIT 1",
                params![entity, entity_id],
                |row| row.get(0),
            )
            .optional()?;
        Ok(incoming_op_id > previous_op.as_deref().unwrap_or(""))
    }

    /// Aplica operaciones que llegan de un cliente al hub con resolución LWW.
    ///
    /// Si la versión base encaja, la operación se aplica directamente. Ante una
    /// edición concurrente gana el `updated_at` más reciente; si empatan, gana
    /// el `op_id` lexicográficamente mayor. El hub publica la versión canónica
    /// (siempre mayor que la actual y que la entrante) como un cambio nuevo y
    /// confirma la operación original para que el cliente deje de reintentarla.
    pub fn apply_ops_as_hub(
        &mut self,
        device_id: &str,
        ops: &[SyncOp],
    ) -> Result<(Vec<String>, Vec<SyncConflict>)> {
        let mut applied = Vec::new();
        let conflicts = Vec::new();
        for op in ops {
            let payload = op.payload.clone();
            let already: Option<i64> = self.conn
                .query_row("SELECT seq FROM outbox WHERE op_id = ?1", params![op.op_id], |row| row.get(0))
                .optional()?;
            if already.is_some() {
                applied.push(op.op_id.clone());
                continue;
            }
            let receipt: Option<i64> = self.conn
                .query_row(
                    "SELECT 1 FROM sync_receipts WHERE op_id = ?1",
                    params![op.op_id],
                    |row| row.get(0),
                )
                .optional()?;
            if receipt.is_some() {
                applied.push(op.op_id.clone());
                continue;
            }
            if payload.get("id").and_then(Value::as_str) != Some(op.entity_id.as_str()) {
                return Err(SolesError::validation(
                    "El id del payload no coincide con entity_id",
                ));
            }
            if let Some(actual_version) = payload.get("version").and_then(Value::as_i64) {
                if actual_version != op.new_version {
                    return Err(SolesError::validation(
                        "La versión del payload no coincide con new_version",
                    ));
                }
            }
            let current = self.current_payload(&op.entity, &op.entity_id)?;
            let current_version = current.as_ref().map(|(v, _)| *v).unwrap_or(0);
            let expected_next = current_version + 1;
            let in_sequence = op.base_version == current_version && op.new_version == expected_next;
            if !in_sequence {
                // Dos dispositivos pueden crear por separado el mismo
                // presupuesto (mismo id determinista, misma versión 1 y mismo
                // contenido). Eso es una creación idéntica, no un conflicto.
                if let Some((version, payload_actual)) = &current {
                    let mismo_presupuesto = matches!(op.entity.as_str(), "budget" | "category")
                        && *version == op.new_version
                        && same_payload_ignoring_timestamp(payload_actual, &payload);
                    // Dos borrados del mismo registro pueden cruzarse: el hub
                    // pudo crear ya la lápida en cascada y el cliente todavía
                    // no sabía que el suyo era el mismo cambio. Si ambos son
                    // lápidas de la misma versión y contenido, convergen.
                    let misma_lapida = *version == op.new_version
                        && payload.get("deleted").and_then(Value::as_bool).unwrap_or(false)
                        && payload_actual.get("deleted").and_then(Value::as_bool).unwrap_or(false)
                        && same_payload_ignoring_timestamp(payload_actual, &payload);
                    if mismo_presupuesto || misma_lapida {
                        applied.push(op.op_id.clone());
                        continue;
                    }
                }
            }

            let incoming_wins = if in_sequence {
                true
            } else {
                match &current {
                    None => true,
                    Some((_, current_payload)) => self.lww_incoming_wins(
                        &op.entity,
                        &op.entity_id,
                        current_payload,
                        &payload,
                        &op.op_id,
                    )?,
                }
            };
            let canonical_version = if in_sequence {
                op.new_version
            } else {
                current_version.max(op.new_version) + 1
            };
            let mut resulting_payload = if incoming_wins {
                payload.clone()
            } else {
                current
                    .as_ref()
                    .map(|(_, current_payload)| current_payload.clone())
                    .ok_or_else(|| {
                        SolesError::validation("No hay estado canónico para resolver el conflicto")
                    })?
            };
            if !in_sequence {
                resulting_payload["version"] = Value::from(canonical_version);
            }

            // En una operación en secuencia se conserva su op_id. Una fusión
            // LWW se registra como un cambio nuevo del hub: el cliente original
            // ya conoce su propio op_id y debe recibir el estado canónico.
            let logged_op_id = if in_sequence {
                op.op_id.clone()
            } else {
                Uuid::new_v4().to_string()
            };
            let logged_device = if in_sequence { device_id } else { "hub-lww" };
            let logged_at = if in_sequence { op.created_at.clone() } else { now_iso() };
            let logged_base = if in_sequence { op.base_version } else { current_version };
            let tx = self.conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            Self::upsert_payload(&tx, &op.entity, &resulting_payload)?;
            Self::log_operation_id(
                &tx,
                &logged_op_id,
                logged_device,
                &op.entity,
                &op.entity_id,
                logged_base,
                canonical_version,
                &resulting_payload,
                &logged_at,
                true,
            )?;
            if op.entity == "account"
                && resulting_payload.get("deleted").and_then(Value::as_bool).unwrap_or(false)
            {
                Self::tombstone_transactions_for_account(
                    &tx, &op.entity_id, logged_device, &logged_at, true,
                )?;
            }
            if !in_sequence {
                tx.execute(
                    "INSERT INTO sync_receipts (op_id, resolved_version) VALUES (?1, ?2)",
                    params![op.op_id, canonical_version],
                )?;
            }
            tx.commit()?;
            applied.push(op.op_id.clone());
        }
        Ok((applied, conflicts))
    }

    /// Aplica cambios traídos de un hub al libro local (mismo algoritmo que Android).
    pub fn apply_remote_changes(&mut self, changes: &[SyncChange]) -> Result<usize> {
        let mut applied = 0;
        for change in changes {
            let exists: Option<i64> = self.conn
                .query_row("SELECT seq FROM outbox WHERE op_id = ?1", params![change.op_id], |row| row.get(0))
                .optional()?;
            if exists.is_some() {
                continue;
            }
            let current_version: i64 = match change.entity.as_str() {
                "account" => self.conn.query_row("SELECT version FROM accounts WHERE id = ?1", params![change.entity_id], |r| r.get(0)).optional()?,
                "transaction" => self.conn.query_row("SELECT version FROM transactions WHERE id = ?1", params![change.entity_id], |r| r.get(0)).optional()?,
                "budget" => self.conn.query_row("SELECT version FROM budgets WHERE id = ?1", params![change.entity_id], |r| r.get(0)).optional()?,
                "category" => self.conn.query_row("SELECT version FROM categories WHERE id = ?1", params![change.entity_id], |r| r.get(0)).optional()?,
                other => return Err(SolesError::validation(format!("Entidad no sincronizable: {other}"))),
            }.unwrap_or(0);
            if change.new_version > current_version {
                let tx = self.conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
                Self::upsert_payload(&tx, &change.entity, &change.payload)?;
                Self::log_operation_id(
                    &tx,
                    &change.op_id,
                    &self.device_id,
                    &change.entity,
                    &change.entity_id,
                    change.base_version,
                    change.new_version,
                    &change.payload,
                    &change.created_at,
                    true,
                )?;
                if change.entity == "account"
                    && change.payload.get("deleted").and_then(Value::as_bool).unwrap_or(false)
                {
                    Self::tombstone_transactions_for_account(
                        &tx, &change.entity_id, &self.device_id, &change.created_at, true,
                    )?;
                }
                applied += 1;
                tx.commit()?;
            }
        }
        Ok(applied)
    }

    /// Operación de sincronización que expone el hub.
    pub fn hub_sync(&mut self, request: &SyncRequest) -> Result<SyncResponse> {
        let (applied, conflicts) = self.apply_ops_as_hub(&request.device_id, &request.ops)?;
        let limit = 200usize;
        let mut changes = self.pull_changes(request.since, limit + 1)?;
        let has_more = changes.len() > limit;
        if has_more {
            changes.truncate(limit);
        }
        let cursor = changes
            .last()
            .map(|c| c.seq)
            .unwrap_or(request.since)
            .max(request.since);
        Ok(SyncResponse {
            cursor,
            applied,
            conflicts,
            changes,
            has_more,
        })
    }
}

fn same_payload_ignoring_timestamp(a: &Value, b: &Value) -> bool {
    let mut a = a.clone();
    let mut b = b.clone();
    if let Some(obj) = a.as_object_mut() {
        obj.remove("updated_at");
    }
    if let Some(obj) = b.as_object_mut() {
        obj.remove("updated_at");
    }
    a == b
}

/// Paleta para categorías creadas por la persona usuaria. La misma lista y
/// orden viven en `LedgerDatabase.kt` para que el color coincida al sincronizar.
const CUSTOM_CATEGORY_COLORS: [&str; 6] = [
    "#FF7E8C", "#9B8CFF", "#FFD166", "#5FD6A5", "#FF9F6E", "#7CC8FF",
];

fn normalized_category_name(name: &str) -> String {
    name.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    for byte in bytes {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

fn category_hash(kind: &str, folded_name: &str) -> u64 {
    let mut key = String::with_capacity(kind.len() + folded_name.len() + 1);
    key.push_str(kind);
    key.push('\0');
    key.push_str(folded_name);
    fnv1a_64(key.as_bytes())
}

fn custom_category_id(kind: &str, folded_name: &str) -> String {
    let prefix = if kind == "expense" { "exp" } else { "inc" };
    format!("cat-custom-{prefix}-{:016x}", category_hash(kind, folded_name))
}

fn custom_category_color(kind: &str, folded_name: &str) -> &'static str {
    let index = (category_hash(kind, folded_name) % CUSTOM_CATEGORY_COLORS.len() as u64) as usize;
    CUSTOM_CATEGORY_COLORS[index]
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn add_cash(store: &mut Store, opening: i64) -> Account {
        store.create_account("Bolsa", "cash", "PEN", opening).unwrap()
    }

    #[test]
    fn ledger_is_explainable_and_transfer_is_not_income() {
        let mut store = Store::in_memory().unwrap();
        let cash = add_cash(&mut store, 10000);
        let bank = store.create_account("Banco", "bank", "PEN", 50000).unwrap();
        store.add_transaction(NewTransaction {
            kind: TxKind::Income, amount_minor: 20000, account_id: bank.id.clone(),
            to_account_id: None, category_id: Some("cat-inc-salary".into()),
            note: "Pago".into(), occurred_on: today_iso(),
        }).unwrap();
        store.add_transaction(NewTransaction {
            kind: TxKind::Expense, amount_minor: 1500, account_id: cash.id.clone(),
            to_account_id: None, category_id: Some("cat-exp-food".into()),
            note: "Café".into(), occurred_on: today_iso(),
        }).unwrap();
        store.add_transaction(NewTransaction {
            kind: TxKind::Transfer, amount_minor: 5000, account_id: bank.id.clone(),
            to_account_id: Some(cash.id.clone()), category_id: None,
            note: "Retiro".into(), occurred_on: today_iso(),
        }).unwrap();
        let balances = store.accounts_with_balances().unwrap();
        assert_eq!(balances.iter().find(|b| b.account.id == cash.id).unwrap().balance_minor, 13500);
        assert_eq!(balances.iter().find(|b| b.account.id == bank.id).unwrap().balance_minor, 65000);
        let cashflow = store.cashflow_for_month(&current_month()).unwrap();
        // La transferencia no suma ingreso ni gasto. El total es 850.00.
        assert_eq!(cashflow.len(), 1);
        assert_eq!(cashflow[0].income_minor, 20000);
        assert_eq!(cashflow[0].expense_minor, 1500);
    }

    #[test]
    fn validates_amount_and_transfer_rules() {
        let mut store = Store::in_memory().unwrap();
        let a = add_cash(&mut store, 1000);
        let usd = store.create_account("Dólares", "bank", "USD", 5000).unwrap();
        assert!(store.add_transaction(NewTransaction {
            kind: TxKind::Expense, amount_minor: 0, account_id: a.id.clone(), to_account_id: None,
            category_id: Some("cat-exp-food".into()), note: String::new(), occurred_on: today_iso(),
        }).is_err());
        assert!(store.add_transaction(NewTransaction {
            kind: TxKind::Transfer, amount_minor: 100, account_id: a.id.clone(), to_account_id: Some(a.id.clone()),
            category_id: None, note: String::new(), occurred_on: today_iso(),
        }).is_err());
        assert!(store.add_transaction(NewTransaction {
            kind: TxKind::Transfer, amount_minor: 100, account_id: a.id.clone(), to_account_id: Some(usd.id.clone()),
            category_id: None, note: String::new(), occurred_on: today_iso(),
        }).is_err());
    }

    #[test]
    fn budgets_only_count_matching_month_and_currency() {
        let mut store = Store::in_memory().unwrap();
        let pen = add_cash(&mut store, 0);
        let usd = store.create_account("USD", "bank", "USD", 0).unwrap();
        let month = current_month();
        store.set_budget(&month, "cat-exp-food", 10000, "PEN").unwrap();
        store.add_transaction(NewTransaction {
            kind: TxKind::Expense, amount_minor: 2500, account_id: pen.id.clone(), to_account_id: None,
            category_id: Some("cat-exp-food".into()), note: "Comida".into(), occurred_on: format!("{month}-01"),
        }).unwrap();
        store.add_transaction(NewTransaction {
            kind: TxKind::Expense, amount_minor: 5000, account_id: usd.id.clone(), to_account_id: None,
            category_id: Some("cat-exp-food".into()), note: "USD".into(), occurred_on: format!("{month}-01"),
        }).unwrap();
        let budgets = store.list_budgets(Some(&month)).unwrap();
        assert_eq!(budgets[0].spent_minor, 2500);
        assert_eq!(budgets[0].limit_minor, 10000);
    }

    #[test]
    fn identical_budgets_from_two_demo_devices_converge_without_conflict() {
        let mut hub = Store::in_memory().unwrap();
        let mut phone = Store::in_memory().unwrap();
        hub.seed_demo().unwrap();
        phone.seed_demo().unwrap();
        let ops = phone.pending_ops().unwrap();
        let (applied, conflicts) = hub.apply_ops_as_hub("phone", &ops).unwrap();
        assert_eq!(conflicts.len(), 0);
        assert_eq!(applied.len(), ops.len());
        assert_eq!(hub.list_budgets(None).unwrap().len(), 3);
        // Los presupuestos recién creados usan una identidad estable por mes,
        // categoría y moneda, distinta de un UUID aleatorio.
        assert!(hub.list_budgets(None).unwrap().iter().all(|b| b.id.starts_with("budget:")));
    }

    #[test]
    fn demo_csv_and_snapshot_are_complete() {
        let mut store = Store::in_memory().unwrap();
        assert!(store.seed_demo().unwrap());
        assert!(!store.seed_demo().unwrap());
        let csv = store.export_csv_string().unwrap();
        assert!(csv.contains("Supermercado"));
        let mut reader = csv::Reader::from_reader(csv.as_bytes());
        assert_eq!(reader.records().count(), 8);
        let snapshot = store.snapshot().unwrap();
        assert_eq!(snapshot.accounts.len(), 3);
        assert_eq!(snapshot.transactions.len(), 8);
        assert_eq!(snapshot.budgets.len(), 3);
    }

    #[test]
    fn hub_apply_is_idempotent_and_last_write_wins() {
        let mut hub = Store::in_memory().unwrap();
        let mut phone = Store::in_memory().unwrap();
        let acct = add_cash(&mut phone, 1000);
        let ops = phone.pending_ops().unwrap();
        let (applied, conflicts) = hub.apply_ops_as_hub("phone", &ops).unwrap();
        assert_eq!(applied.len(), 1);
        assert!(conflicts.is_empty());
        let (applied2, conflicts2) = hub.apply_ops_as_hub("phone", &ops).unwrap();
        assert_eq!(applied2.len(), 1);
        assert!(conflicts2.is_empty());

        // El teléfono edita el nombre y el hub queda en versión 2.
        let updated_payload = json!({
            "id": acct.id, "name": "Bolsa actualizada", "kind": "cash", "currency": "PEN",
            "opening_balance_minor": 1000, "archived": false, "version": 2,
            "updated_at": "2026-01-01T00:00:00Z"
        });
        let valid_update = SyncOp {
            op_id: Uuid::new_v4().to_string(), entity: "account".into(), entity_id: acct.id.clone(),
            base_version: 1, new_version: 2, payload: updated_payload, created_at: "2026-01-01T00:00:00Z".into(),
        };
        let (applied3, conflicts3) = hub.apply_ops_as_hub("phone", &[valid_update]).unwrap();
        assert_eq!(applied3.len(), 1);
        assert!(conflicts3.is_empty());
        // Simula una edición concurrente en tableta con la misma base_version,
        // pero con un updated_at más reciente: LWW debe escogerla.
        let payload = json!({
            "id": acct.id, "name": "Bolsa de tableta", "kind": "cash", "currency": "PEN",
            "opening_balance_minor": 1000, "archived": false, "version": 2,
            "updated_at": "2026-01-02T00:00:00Z"
        });
        let conflicting = SyncOp {
            op_id: Uuid::new_v4().to_string(), entity: "account".into(), entity_id: acct.id.clone(),
            base_version: 1, new_version: 2, payload, created_at: now_iso(),
        };
        let (applied_conflict, conflicts_conflict) = hub.apply_ops_as_hub("tablet", &[conflicting]).unwrap();
        assert_eq!(applied_conflict.len(), 1);
        assert!(conflicts_conflict.is_empty());
        let canonical = hub.accounts_with_balances().unwrap();
        assert_eq!(canonical[0].account.name, "Bolsa de tableta");
        assert_eq!(canonical[0].account.version, 3);
        let outbox_count = hub.conn.query_row("SELECT COUNT(*) FROM outbox", [], |row| row.get::<_, i64>(0)).unwrap();
        let changes = hub.hub_sync(&SyncRequest {
            device_id: "phone".into(), since: 2, ops: vec![],
        }).unwrap().changes;
        assert!(changes.iter().any(|change| change.entity == "account"
            && change.new_version == 3
            && change.payload["name"] == "Bolsa de tableta"));

        // Un cambio más antiguo que el canónico no pisa el valor vigente, pero
        // también se confirma para que el cliente no lo reintente sin fin.
        let older_payload = json!({
            "id": acct.id, "name": "Bolsa antigua", "kind": "cash", "currency": "PEN",
            "opening_balance_minor": 1000, "archived": false, "version": 2,
            "updated_at": "2025-12-31T00:00:00Z"
        });
        let older = SyncOp {
            op_id: Uuid::new_v4().to_string(), entity: "account".into(), entity_id: acct.id.clone(),
            base_version: 1, new_version: 2, payload: older_payload, created_at: now_iso(),
        };
        let older_id = older.op_id.clone();
        let (applied_older, conflicts_older) = hub.apply_ops_as_hub("tablet", &[older]).unwrap();
        assert_eq!(applied_older.len(), 1);
        assert!(conflicts_older.is_empty());
        let (retried_older, _) = hub.apply_ops_as_hub("tablet", &[SyncOp {
            op_id: older_id, entity: "account".into(), entity_id: acct.id.clone(),
            base_version: 1, new_version: 2,
            payload: json!({
                "id": acct.id, "name": "Bolsa antigua", "kind": "cash", "currency": "PEN",
                "opening_balance_minor": 1000, "archived": false, "version": 2,
                "updated_at": "2025-12-31T00:00:00Z"
            }),
            created_at: now_iso(),
        }]).unwrap();
        assert_eq!(retried_older.len(), 1);
        let canonical = hub.accounts_with_balances().unwrap();
        assert_eq!(canonical[0].account.name, "Bolsa de tableta");
        // El cambio perdedor también genera una versión canónica nueva para
        // confirmar al cliente que su operación quedó resuelta por LWW.
        assert_eq!(canonical[0].account.version, 4);
        let outbox_after = hub.conn.query_row("SELECT COUNT(*) FROM outbox", [], |row| row.get::<_, i64>(0)).unwrap();
        assert_eq!(outbox_after, outbox_count + 1);
    }

    #[test]
    fn hub_lww_ties_are_broken_by_op_id() {
        let mut hub = Store::in_memory().unwrap();
        let mut phone = Store::in_memory().unwrap();
        let acct = add_cash(&mut phone, 1000);
        hub.apply_ops_as_hub("phone", &phone.pending_ops().unwrap()).unwrap();
        let payload = |name: &str| json!({
            "id": acct.id, "name": name, "kind": "cash", "currency": "PEN",
            "opening_balance_minor": 1000, "archived": false, "version": 2,
            "updated_at": "2026-03-01T00:00:00Z"
        });
        let lower = SyncOp {
            op_id: "00000000-0000-0000-0000-000000000001".into(), entity: "account".into(),
            entity_id: acct.id.clone(), base_version: 1, new_version: 2,
            payload: payload("Cambio menor"), created_at: "2026-03-01T00:00:00Z".into(),
        };
        hub.apply_ops_as_hub("tablet", &[lower]).unwrap();
        let higher = SyncOp {
            op_id: "ffffffff-ffff-ffff-ffff-ffffffffffff".into(), entity: "account".into(),
            entity_id: acct.id.clone(), base_version: 1, new_version: 2,
            payload: payload("Cambio mayor"), created_at: "2026-03-01T00:00:00Z".into(),
        };
        let (applied, conflicts) = hub.apply_ops_as_hub("phone", &[higher]).unwrap();
        assert_eq!(applied.len(), 1);
        assert!(conflicts.is_empty());
        let canonical = hub.accounts_with_balances().unwrap();
        assert_eq!(canonical[0].account.name, "Cambio mayor");
        assert_eq!(canonical[0].account.version, 3);
    }

    #[test]
    fn hub_sync_returns_changes_after_cursor() {
        let mut hub = Store::in_memory().unwrap();
        let mut phone = Store::in_memory().unwrap();
        add_cash(&mut phone, 500);
        let req = SyncRequest { device_id: phone.device_id().into(), since: 0, ops: phone.pending_ops().unwrap() };
        let response = hub.hub_sync(&req).unwrap();
        assert_eq!(response.changes.len(), 1);
        assert_eq!(response.cursor, 1);
        let empty = hub.hub_sync(&SyncRequest { device_id: "other".into(), since: response.cursor, ops: vec![] }).unwrap();
        assert!(empty.changes.is_empty());
        assert_eq!(empty.cursor, 1);
    }

    #[test]
    fn deleting_account_cascades_and_logs_tombstones() {
        let mut store = Store::in_memory().unwrap();
        let cash = add_cash(&mut store, 1000);
        let bank = store.create_account("Banco", "bank", "PEN", 5000).unwrap();
        store.add_transaction(NewTransaction {
            kind: TxKind::Expense, amount_minor: 1000, account_id: bank.id.clone(),
            to_account_id: None, category_id: Some("cat-exp-food".into()),
            note: "Café".into(), occurred_on: today_iso(),
        }).unwrap();
        store.add_transaction(NewTransaction {
            kind: TxKind::Transfer, amount_minor: 2000, account_id: bank.id.clone(),
            to_account_id: Some(cash.id.clone()), category_id: None,
            note: "Ahorro".into(), occurred_on: today_iso(),
        }).unwrap();
        assert_eq!(store.count_account_transactions(&bank.id).unwrap(), 2);
        let moved = store.delete_account(&bank.id).unwrap();
        assert_eq!(moved, 2);
        let active = store.accounts_with_balances().unwrap();
        assert_eq!(active.len(), 1);
        assert_eq!(active[0].account.id, cash.id);
        // La transferencia pertenecía a la cuenta borrada, así que también se
        // retiró: el efectivo conserva solo su saldo inicial.
        assert_eq!(active[0].balance_minor, 1000);
        assert!(store.list_transactions(100).unwrap().is_empty());
        assert_eq!(store.net_worth_by_currency().unwrap()[0].balance_minor, 1000);
        let tombstones = store.pending_ops().unwrap()
            .into_iter()
            .filter(|op| op.payload.get("deleted") == Some(&json!(true)))
            .collect::<Vec<_>>();
        assert_eq!(tombstones.len(), 3);
        assert!(tombstones.iter().any(|op| op.entity == "account" && op.entity_id == bank.id));
        // Repetir el borrado no duplica operaciones ni vuelve a tocar la cuenta.
        let pending_before = store.pending_ops().unwrap().len();
        assert_eq!(store.delete_account(&bank.id).unwrap(), 0);
        assert_eq!(store.pending_ops().unwrap().len(), pending_before);
        // Una cuenta eliminada tampoco admite movimientos nuevos.
        assert!(store.add_transaction(NewTransaction {
            kind: TxKind::Expense, amount_minor: 100, account_id: bank.id.clone(),
            to_account_id: None, category_id: Some("cat-exp-food".into()),
            note: String::new(), occurred_on: today_iso(),
        }).is_err());
    }

    #[test]
    fn hub_account_deletion_cascades_and_converges_on_other_device() {
        let mut hub = Store::in_memory().unwrap();
        let mut phone = Store::in_memory().unwrap();
        let mut tablet = Store::in_memory().unwrap();
        phone.seed_demo().unwrap();
        let first = hub.apply_ops_as_hub("phone", &phone.pending_ops().unwrap()).unwrap();
        assert!(first.1.is_empty());
        let initial = hub.hub_sync(&SyncRequest {
            device_id: "tablet".into(), since: 0, ops: vec![],
        }).unwrap();
        tablet.apply_remote_changes(&initial.changes).unwrap();
        let cursor = initial.cursor;

        let cash = phone.accounts_with_balances().unwrap()
            .into_iter().find(|item| item.account.name == "Efectivo").unwrap().account;
        let moved = phone.delete_account(&cash.id).unwrap();
        assert!(moved > 0);
        let pending = phone.pending_ops().unwrap();
        // Un cliente viejo podría mandar solo la lápida de la cuenta, sin los
        // movimientos. El hub debe retirar aquí los que todavía tenga activos.
        let only_account_tombstone = pending.iter()
            .filter(|op| op.entity == "account" && op.payload.get("deleted") == Some(&json!(true)))
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(only_account_tombstone.len(), 1);
        let result = hub.apply_ops_as_hub("phone", &only_account_tombstone).unwrap();
        assert!(result.1.is_empty());
        assert_eq!(hub.accounts_with_balances().unwrap().len(), 2);
        assert!(hub.list_transactions(100).unwrap().iter().all(|view| {
            view.transaction.account_id != cash.id
                && view.transaction.to_account_id.as_deref() != Some(cash.id.as_str())
        }));
        let delta = hub.hub_sync(&SyncRequest {
            device_id: "tablet".into(), since: cursor, ops: vec![],
        }).unwrap();
        assert!(!delta.changes.is_empty());
        tablet.apply_remote_changes(&delta.changes).unwrap();
        // Al llegar después las lápidas originales del teléfono, la versión y
        // el contenido ya coinciden: son el mismo borrado, no un conflicto.
        let rest = hub.apply_ops_as_hub("phone", &pending).unwrap();
        assert!(rest.1.is_empty(), "los borrados en cascada no deben chocar: {:?}", rest.1);
        assert!(rest.0.len() >= moved as usize + 1);

        for store in [&hub, &tablet] {
            let active = store.accounts_with_balances().unwrap();
            assert!(active.iter().all(|item| item.account.id != cash.id));
            assert_eq!(active.len(), 2);
            for view in store.list_transactions(100).unwrap() {
                assert_ne!(view.transaction.account_id, cash.id);
                assert_ne!(view.transaction.to_account_id.as_deref(), Some(cash.id.as_str()));
            }
            assert!(store.list_budgets(None).unwrap().iter().all(|budget| {
                // Los presupuestos pueden seguir existiendo, pero su gasto ya
                // no cuenta movimientos de una cuenta eliminada.
                budget.spent_minor <= budget.limit_minor
            }));
        }
        // La lápida de cuenta sobrevive a una segunda aplicación del lote.
        let retry = hub.apply_ops_as_hub("phone", &phone.pending_ops().unwrap()).unwrap();
        assert!(retry.1.is_empty());
    }

    #[test]
    fn custom_categories_are_stable_and_sync_to_other_devices() {
        let mut phone = Store::in_memory().unwrap();
        let mut tablet = Store::in_memory().unwrap();
        let mut hub = Store::in_memory().unwrap();

        let category = phone.create_category("  Mascotas   favoritas ", "expense").unwrap();
        assert_eq!("Mascotas favoritas", category.name);
        assert!(category.id.starts_with("cat-custom-exp-"));
        assert_eq!(category.color, phone.get_category(&category.id).unwrap().color);
        // Repetir el nombre (aunque cambien mayúsculas o espacios) no duplica
        // la categoría ni genera otra operación de sincronización.
        let repeated = phone.create_category("MASCOTAS favoritas", "expense").unwrap();
        assert_eq!(category.id, repeated.id);
        assert_eq!(1, phone.pending_ops().unwrap().len());

        let cash = add_cash(&mut phone, 5000);
        phone.add_transaction(NewTransaction {
            kind: TxKind::Expense, amount_minor: 1200, account_id: cash.id,
            to_account_id: None, category_id: Some(category.id.clone()),
            note: "Arena".into(), occurred_on: today_iso(),
        }).unwrap();
        let (applied, conflicts) = hub.apply_ops_as_hub("phone", &phone.pending_ops().unwrap()).unwrap();
        assert_eq!(3, applied.len());
        assert!(conflicts.is_empty());

        let changes = hub.pull_changes(0, 100).unwrap();
        assert_eq!(3, tablet.apply_remote_changes(&changes).unwrap());
        assert!(tablet.list_categories().unwrap().iter().any(|c| c.id == category.id && c.name == "Mascotas favoritas"));
        let on_tablet = tablet.list_transactions(10).unwrap();
        let arena = on_tablet.iter().find(|view| view.transaction.note == "Arena").unwrap();
        assert_eq!("Mascotas favoritas", arena.category_name.as_deref().unwrap());
        // La categoría que ya llegó del hub se reutiliza localmente.
        let existing = tablet.create_category("mascotas favoritas", "expense").unwrap();
        assert_eq!(category.id, existing.id);
        assert!(tablet.pending_ops().unwrap().is_empty());

        // Otro dispositivo que nunca vio la categoría crea una idéntica: el hub
        // la reconoce como la misma creación y no reporta un conflicto falso.
        let mut other = Store::in_memory().unwrap();
        let other_category = other.create_category("Mascotas favoritas", "expense").unwrap();
        assert_eq!(category.id, other_category.id);
        let (applied, conflicts) = hub.apply_ops_as_hub("other", &other.pending_ops().unwrap()).unwrap();
        assert_eq!(1, applied.len());
        assert!(conflicts.is_empty());
        let copies = hub.list_categories().unwrap().into_iter().filter(|c| c.name == "Mascotas favoritas").count();
        assert_eq!(1, copies);
    }

    #[test]
    fn backup_import_replaces_data_atomically_and_keeps_local_identity() {
        let mut source = Store::in_memory().unwrap();
        assert!(source.seed_demo().unwrap());
        let backup = serde_json::to_string(&source.snapshot().unwrap()).unwrap();
        let original = source.snapshot().unwrap();

        let mut target = Store::in_memory().unwrap();
        target.create_account("Cuenta que se reemplazará", "cash", "PEN", 0).unwrap();
        let local_device = target.device_id().to_string();
        assert_eq!(original.transactions.len(), target.import_backup_json(&backup).unwrap());
        let restored = target.snapshot().unwrap();
        assert_eq!(local_device, target.device_id());
        assert_eq!(original.accounts, restored.accounts);
        assert_eq!(original.categories, restored.categories);
        assert_eq!(original.transactions, restored.transactions);
        assert_eq!(original.budgets, restored.budgets);
        assert_eq!(0, restored.last_sync_seq);
        assert!(target.pending_ops().unwrap().is_empty());

        // Un respaldo inválido no debe borrar ni dejar a medias los datos actuales.
        let mut invalid: Value = serde_json::from_str(&backup).unwrap();
        invalid["transactions"][0]["account_id"] = Value::String("cuenta-inexistente".into());
        assert!(target.import_backup_json(&invalid.to_string()).is_err());
        assert_eq!(restored.transactions, target.snapshot().unwrap().transactions);
        assert_eq!(restored.accounts, target.snapshot().unwrap().accounts);
    }

    #[test]
    fn migration_from_v1_adds_account_tombstone_column_and_keeps_account() {
        let path = std::env::temp_dir().join(format!("soles-v1-migration-{}.sqlite", Uuid::new_v4()));
        {
            let legacy = rusqlite::Connection::open(&path).unwrap();
            legacy.execute_batch(
                r#"
                CREATE TABLE meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
                INSERT INTO meta (key,value) VALUES ('schema_version','1');
                CREATE TABLE accounts (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL,
                    kind TEXT NOT NULL,
                    currency TEXT NOT NULL,
                    opening_balance_minor INTEGER NOT NULL DEFAULT 0,
                    archived INTEGER NOT NULL DEFAULT 0,
                    version INTEGER NOT NULL DEFAULT 1,
                    updated_at TEXT NOT NULL
                );
                INSERT INTO accounts
                    (id,name,kind,currency,opening_balance_minor,archived,version,updated_at)
                VALUES
                    ('old-account','Cuenta anterior','cash','PEN',12500,0,1,'2026-12-29T00:00:00Z');
                "#,
            ).unwrap();
        }

        let store = Store::open(&path).unwrap();
        let accounts = store.accounts_with_balances().unwrap();
        assert_eq!(1, accounts.len());
        assert_eq!("Cuenta anterior", accounts[0].account.name);
        assert_eq!(12500, accounts[0].balance_minor);
        assert!(!accounts[0].account.deleted);
        let schema: String = store.conn
            .query_row("SELECT value FROM meta WHERE key='schema_version'", [], |row| row.get(0))
            .unwrap();
        assert_eq!(crate::SCHEMA_VERSION.to_string(), schema);
        drop(store);

        for suffix in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{}", path.display(), suffix));
        }
    }
}
