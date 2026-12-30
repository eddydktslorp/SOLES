use chrono::{Local, NaiveDate, SecondsFormat};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AccountKind {
    Cash,
    Bank,
    Card,
    Savings,
}

impl AccountKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Cash => "cash",
            Self::Bank => "bank",
            Self::Card => "card",
            Self::Savings => "savings",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "cash" => Some(Self::Cash),
            "bank" => Some(Self::Bank),
            "card" => Some(Self::Card),
            "savings" => Some(Self::Savings),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CategoryKind {
    Expense,
    Income,
}

impl CategoryKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Expense => "expense",
            Self::Income => "income",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "expense" => Some(Self::Expense),
            "income" => Some(Self::Income),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TxKind {
    Expense,
    Income,
    Transfer,
}

impl TxKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Expense => "expense",
            Self::Income => "income",
            Self::Transfer => "transfer",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "expense" => Some(Self::Expense),
            "income" => Some(Self::Income),
            "transfer" => Some(Self::Transfer),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Account {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub currency: String,
    pub opening_balance_minor: i64,
    pub archived: bool,
    /// Las cuentas nunca se borran de golpe: se guarda una lápida versionada
    /// para que el borrado también viaje a los demás dispositivos.
    #[serde(default)]
    pub deleted: bool,
    pub version: i64,
    pub updated_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub color: String,
    pub version: i64,
    pub updated_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Transaction {
    pub id: String,
    pub kind: String,
    pub amount_minor: i64,
    pub currency: String,
    pub account_id: String,
    pub to_account_id: Option<String>,
    pub category_id: Option<String>,
    pub note: String,
    pub occurred_on: String,
    pub created_at: String,
    pub updated_at: String,
    pub version: i64,
    pub deleted: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Budget {
    pub id: String,
    pub month: String,
    pub category_id: String,
    pub limit_minor: i64,
    pub currency: String,
    pub version: i64,
    pub updated_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SyncOp {
    pub op_id: String,
    pub entity: String,
    pub entity_id: String,
    pub base_version: i64,
    pub new_version: i64,
    pub payload: serde_json::Value,
    pub created_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SyncChange {
    pub seq: i64,
    pub op_id: String,
    pub entity: String,
    pub entity_id: String,
    pub base_version: i64,
    pub new_version: i64,
    pub payload: serde_json::Value,
    pub created_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SyncRequest {
    pub device_id: String,
    #[serde(default)]
    pub since: i64,
    #[serde(default)]
    pub ops: Vec<SyncOp>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SyncConflict {
    pub op_id: String,
    pub entity: String,
    pub entity_id: String,
    pub server_version: i64,
    pub server_payload: Option<serde_json::Value>,
    pub reason: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SyncResponse {
    pub cursor: i64,
    pub applied: Vec<String>,
    pub conflicts: Vec<SyncConflict>,
    pub changes: Vec<SyncChange>,
    pub has_more: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AccountBalance {
    #[serde(flatten)]
    pub account: Account,
    pub balance_minor: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TransactionView {
    #[serde(flatten)]
    pub transaction: Transaction,
    pub account_name: String,
    pub to_account_name: Option<String>,
    pub category_name: Option<String>,
    pub category_color: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CashflowTotal {
    pub currency: String,
    pub income_minor: i64,
    pub expense_minor: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CurrencyTotal {
    pub currency: String,
    pub balance_minor: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BudgetProgress {
    pub id: String,
    pub month: String,
    pub category_id: String,
    pub category_name: String,
    pub category_color: String,
    pub limit_minor: i64,
    pub spent_minor: i64,
    pub currency: String,
    pub version: i64,
}

#[derive(Clone, Debug)]
pub struct NewTransaction {
    pub kind: TxKind,
    pub amount_minor: i64,
    pub account_id: String,
    pub to_account_id: Option<String>,
    pub category_id: Option<String>,
    pub note: String,
    pub occurred_on: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Snapshot {
    pub schema_version: i64,
    pub exported_at: String,
    pub device_id: String,
    pub accounts: Vec<Account>,
    pub categories: Vec<Category>,
    pub transactions: Vec<Transaction>,
    pub budgets: Vec<Budget>,
    pub last_sync_seq: i64,
}

pub fn now_iso() -> String {
    Local::now().to_rfc3339_opts(SecondsFormat::Millis, true)
}

pub fn today_iso() -> String {
    Local::now().date_naive().format("%Y-%m-%d").to_string()
}

pub fn current_month() -> String {
    Local::now().format("%Y-%m").to_string()
}

pub fn valid_date(value: &str) -> bool {
    NaiveDate::parse_from_str(value, "%Y-%m-%d").is_ok()
}

pub fn valid_month(value: &str) -> bool {
    value.len() == 7
        && value.as_bytes().get(4) == Some(&b'-')
        && NaiveDate::parse_from_str(&format!("{value}-01"), "%Y-%m-%d").is_ok()
}

/// Formatea unidades menores sin usar coma flotante.
pub fn format_minor(amount_minor: i64, currency: &str) -> String {
    let negative = amount_minor < 0;
    let abs = amount_minor.unsigned_abs();
    let whole = abs / 100;
    let cents = abs % 100;
    let mut whole_text = whole.to_string();
    let mut grouped = String::new();
    while whole_text.len() > 3 {
        let split = whole_text.len() - 3;
        grouped = format!(".{}", &whole_text[split..]) + &grouped;
        whole_text.truncate(split);
    }
    let number = format!("{}{},{:02}", whole_text, grouped, cents);
    let symbol = match currency {
        "PEN" => "S/ ",
        "USD" => "US$ ",
        "EUR" => "€ ",
        _ => "",
    };
    format!("{}{}{} {}", if negative { "-" } else { "" }, symbol, number, if symbol.is_empty() { currency } else { "" })
        .trim_end()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn money_format_is_locale_independent() {
        assert_eq!(format_minor(123456, "PEN"), "S/ 1.234,56");
        assert_eq!(format_minor(-50, "USD"), "-US$ 0,50");
        assert_eq!(format_minor(100, "EUR"), "€ 1,00");
    }

    #[test]
    fn month_and_date_validation() {
        assert!(valid_month("2026-12"));
        assert!(!valid_month("2026-13"));
        assert!(valid_date("2026-02-28"));
        assert!(!valid_date("2026-02-30"));
    }
}
