#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use chrono::Local;
use eframe::egui::{
    self, vec2, Align, Align2, Button, Color32, ComboBox, CornerRadius, FontData, FontDefinitions,
    FontFamily, FontId, Frame, Image, Layout, Margin, ProgressBar, RichText, ScrollArea, Sense,
    Stroke, TextEdit, Ui,
};
use eframe::{App, NativeOptions};
use soles_core::{
    current_month, format_minor, AccountBalance, BudgetProgress, CashflowTotal, Category,
    CurrencyTotal, NewTransaction, Store, TransactionView, TxKind, APP_VERSION,
};
use soles_hub::{random_token, HubHandle, DEFAULT_PORT};

mod self_update;
mod settings_links;

// Tema oscuro: tinta azul, superficies profundas, lima eléctrica y lavanda.
const BG: Color32 = Color32::from_rgb(11, 16, 32);
const SIDEBAR: Color32 = Color32::from_rgb(9, 13, 26);
const SURFACE: Color32 = Color32::from_rgb(20, 28, 46);
const SURFACE2: Color32 = Color32::from_rgb(28, 39, 61);
const SURFACE3: Color32 = Color32::from_rgb(39, 52, 79);
const INK: Color32 = Color32::from_rgb(245, 243, 236);
const MUTED: Color32 = Color32::from_rgb(154, 167, 191);
const ACCENT: Color32 = Color32::from_rgb(199, 243, 107);
const ACCENT_INK: Color32 = Color32::from_rgb(20, 33, 10);
const VIOLET: Color32 = Color32::from_rgb(155, 140, 255);
const DANGER: Color32 = Color32::from_rgb(255, 126, 140);
const WARN: Color32 = Color32::from_rgb(245, 190, 112);
const BORDER: Color32 = Color32::from_rgb(42, 54, 82);
const HERO: Color32 = Color32::from_rgb(21, 38, 53);
const HERO_BORDER: Color32 = Color32::from_rgb(39, 66, 82);
const COMMON_CURRENCIES: [&str; 7] = ["PEN", "USD", "EUR", "COP", "MXN", "BRL", "GBP"];

fn display(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("Display".into()))
}

fn display_medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("DisplaySemi".into()))
}

fn body(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("Body".into()))
}

fn body_semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("BodySemi".into()))
}

fn body_bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("BodyBold".into()))
}

fn card_frame() -> Frame {
    Frame::new()
        .fill(SURFACE)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(18)
        .inner_margin(Margin::same(20))
}

fn hero_frame() -> Frame {
    Frame::new()
        .fill(HERO)
        .stroke(Stroke::new(1.0, HERO_BORDER))
        .corner_radius(22)
        .inner_margin(Margin::symmetric(24, 22))
}

fn divider(ui: &mut Ui) {
    ui.add_space(9.0);
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, 1.0), Sense::hover());
    ui.painter().line_segment(
        [rect.left_center(), rect.right_center()],
        Stroke::new(1.0, BORDER),
    );
    ui.add_space(9.0);
}

fn load_png_texture(ctx: &egui::Context, name: &str, bytes: &[u8]) -> egui::TextureHandle {
    let image = image::load_from_memory(bytes).expect("PNG embebido válido").to_rgba8();
    let color_image = egui::ColorImage::from_rgba_unmultiplied(
        [image.width() as usize, image.height() as usize],
        image.as_raw(),
    );
    ctx.load_texture(name, color_image, egui::TextureOptions::LINEAR)
}

fn setup_theme(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let families: [(&str, &[u8]); 5] = [
        ("Display", include_bytes!("../assets/fonts/Sora-Bold.ttf")),
        ("DisplaySemi", include_bytes!("../assets/fonts/Sora-Semibold.ttf")),
        ("Body", include_bytes!("../assets/fonts/Manrope-Medium.ttf")),
        ("BodySemi", include_bytes!("../assets/fonts/Manrope-Semibold.ttf")),
        ("BodyBold", include_bytes!("../assets/fonts/Manrope-Bold.ttf")),
    ];
    for (name, bytes) in families {
        fonts.font_data.insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
        fonts
            .families
            .entry(FontFamily::Name(name.into()))
            .or_default()
            .insert(0, name.to_owned());
    }
    fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "Body".into());
    fonts.families.entry(FontFamily::Monospace).or_default().insert(0, "Body".into());
    ctx.set_fonts(fonts);
    ctx.set_theme(egui::ThemePreference::Dark);
    ctx.all_styles_mut(|style| {
        style.text_styles.insert(egui::TextStyle::Heading, display(25.0));
        style.text_styles.insert(egui::TextStyle::Body, body(14.5));
        style.text_styles.insert(egui::TextStyle::Button, body_bold(14.0));
        style.text_styles.insert(egui::TextStyle::Small, body(11.5));
        style.text_styles.insert(egui::TextStyle::Monospace, body(12.5));
        style.spacing.item_spacing = vec2(10.0, 9.0);
        style.spacing.button_padding = vec2(16.0, 10.0);
        style.visuals.panel_fill = BG;
        style.visuals.window_fill = SURFACE;
        style.visuals.extreme_bg_color = SURFACE2;
        style.visuals.faint_bg_color = SURFACE2;
        style.visuals.override_text_color = None;
        style.visuals.selection.bg_fill = ACCENT;
        style.visuals.selection.stroke = Stroke::new(1.0, ACCENT_INK);
        style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
        style.visuals.widgets.noninteractive.fg_stroke.color = INK;
        style.visuals.widgets.inactive.bg_fill = SURFACE2;
        style.visuals.widgets.inactive.weak_bg_fill = SURFACE2;
        style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
        style.visuals.widgets.inactive.fg_stroke.color = INK;
        style.visuals.widgets.hovered.bg_fill = SURFACE3;
        style.visuals.widgets.hovered.weak_bg_fill = SURFACE3;
        style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, MUTED);
        style.visuals.widgets.hovered.fg_stroke.color = INK;
        style.visuals.widgets.active.bg_fill = ACCENT;
        style.visuals.widgets.active.weak_bg_fill = ACCENT;
        style.visuals.widgets.active.bg_stroke = Stroke::new(1.0, ACCENT);
        style.visuals.widgets.active.fg_stroke.color = ACCENT_INK;
        style.visuals.widgets.inactive.corner_radius = CornerRadius::same(10);
        style.visuals.widgets.hovered.corner_radius = CornerRadius::same(10);
        style.visuals.widgets.active.corner_radius = CornerRadius::same(10);
        style.visuals.window_stroke = Stroke::new(1.0, BORDER);
        style.visuals.window_corner_radius = CornerRadius::same(18);
        style.visuals.window_shadow = egui::epaint::Shadow {
            offset: [0, 12],
            blur: 30,
            spread: 0,
            color: Color32::from_black_alpha(130),
        };
        style.visuals.popup_shadow = style.visuals.window_shadow;
        style.visuals.menu_corner_radius = CornerRadius::same(12);
    });
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Inicio,
    Movimientos,
    Plan,
    Ajustes,
}

struct TxForm {
    kind: TxKind,
    amount: String,
    currency: String,
    account_id: String,
    to_account_id: String,
    category_id: String,
    creating_category: bool,
    new_category: String,
    note: String,
    date: String,
    error: Option<String>,
}

struct AccountForm {
    name: String,
    kind: String,
    currency: String,
    custom_currency: bool,
    opening: String,
    error: Option<String>,
}

struct BudgetForm {
    category_id: String,
    limit: String,
    currency: String,
    custom_currency: bool,
    error: Option<String>,
}

struct HubUi {
    host: String,
    port: String,
    token: String,
    handle: Option<HubHandle>,
    message: String,
    is_error: bool,
}

struct SolesApp {
    store: Store,
    db_path: PathBuf,
    screen: Screen,
    accounts: Vec<AccountBalance>,
    transactions: Vec<TransactionView>,
    categories: Vec<Category>,
    budgets: Vec<BudgetProgress>,
    cashflow: Vec<CashflowTotal>,
    net_worth: Vec<CurrencyTotal>,
    month: String,
    filter: String,
    show_tx_form: bool,
    tx_form: TxForm,
    show_account_form: bool,
    account_form: AccountForm,
    account_to_delete: Option<String>,
    update_available: Option<self_update::UpdateInfo>,
    show_budget_form: bool,
    budget_form: BudgetForm,
    hub: HubUi,
    toast: Option<(String, bool)>,
    last_hub_refresh: Instant,
    storage_warning: Option<String>,
    inti_hero: egui::TextureHandle,
    wordmark: egui::TextureHandle,
    apoyo_qr: egui::TextureHandle,
    autostart_enabled: bool,
    start_minimized: bool,
    show_restore_backup: bool,
    restore_backup_path: String,
    restore_backup_error: Option<String>,
}

fn data_dir_candidates() -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(custom) = std::env::var("SOLES_DATA_DIR") {
        candidates.push(PathBuf::from(custom));
    }
    if let Ok(profile) = std::env::var("USERPROFILE") {
        candidates.push(PathBuf::from(profile).join("Documents").join("SOLES").join("datos"));
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        candidates.push(PathBuf::from(local).join("SOLES"));
    }
    if let Ok(appdata) = std::env::var("APPDATA") {
        candidates.push(PathBuf::from(appdata).join("SOLES"));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            candidates.push(parent.join("soles-data"));
        }
    }
    candidates.push(std::env::temp_dir().join("SOLES"));
    candidates
}

/// SOLES intenta varias carpetas escribibles antes de rendirse. Un permiso
/// denegado en %APPDATA% no debe convertir la sesión en memoria volátil.
fn open_store() -> (Store, PathBuf, Option<String>) {
    let mut errors = Vec::new();
    for dir in data_dir_candidates() {
        if let Err(error) = std::fs::create_dir_all(&dir) {
            errors.push(format!("{}: {error}", dir.display()));
            continue;
        }
        let path = dir.join("soles.sqlite");
        match Store::open(&path) {
            Ok(store) => {
                let warning = if errors.is_empty() {
                    None
                } else {
                    Some(format!("Se guardará en {} porque la carpeta preferida no se pudo usar.", dir.display()))
                };
                return (store, path, warning);
            }
            Err(error) => errors.push(format!("{}: {error}", path.display())),
        }
    }
    (
        Store::in_memory().expect("SQLite en memoria"),
        PathBuf::from("memoria"),
        Some("No hay carpeta de datos escribible: estás en modo temporal. Exporta tus datos antes de cerrar.".into()),
    )
}

fn parse_amount(raw: &str) -> Result<i64, String> {
    let cleaned = raw.trim().replace(' ', "");
    if cleaned.is_empty() {
        return Err("Escribe un importe".into());
    }
    if cleaned.starts_with('-') {
        return Err("El importe debe ser mayor que cero".into());
    }
    let normalized = if cleaned.contains(',') && cleaned.contains('.') {
        cleaned.replace('.', "").replace(',', ".")
    } else {
        cleaned.replace(',', ".")
    };
    let mut parts = normalized.split('.');
    let whole = parts.next().unwrap_or("");
    let frac = parts.next().unwrap_or("");
    if parts.next().is_some() || whole.is_empty() || !whole.chars().all(|c| c.is_ascii_digit()) || !frac.chars().all(|c| c.is_ascii_digit()) {
        return Err("Importe no válido. Usa por ejemplo 18.50".into());
    }
    if frac.len() > 2 {
        return Err("Usa como máximo dos decimales".into());
    }
    let whole_value: i64 = whole.parse().map_err(|_| "El importe es demasiado grande".to_string())?;
    let cents = format!("{:0<2}", frac).parse::<i64>().map_err(|_| "Importe no válido".to_string())?;
    let total = whole_value.checked_mul(100).and_then(|v| v.checked_add(cents)).ok_or("El importe es demasiado grande")?;
    if total <= 0 {
        return Err("El importe debe ser mayor que cero".into());
    }
    Ok(total)
}

fn kind_label(kind: &str) -> &'static str {
    match kind {
        "cash" => "Efectivo",
        "bank" => "Cuenta bancaria",
        "card" => "Tarjeta",
        "savings" => "Ahorros",
        _ => "Cuenta",
    }
}

fn month_label(value: &str) -> String {
    let months = ["enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre"];
    let mut parts = value.split('-');
    let year = parts.next().and_then(|s| s.parse::<i32>().ok());
    let month = parts.next().and_then(|s| s.parse::<usize>().ok());
    match (month, year) {
        (Some(m), Some(y)) if (1..=12).contains(&m) => format!("{} {}", months[m - 1], y),
        _ => value.to_string(),
    }
}

fn short_date(value: &str) -> String {
    let months = ["ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic"];
    let parts: Vec<&str> = value.split('-').collect();
    match (parts.get(1).and_then(|v| v.parse::<usize>().ok()), parts.get(2)) {
        (Some(m), Some(d)) if (1..=12).contains(&m) => format!("{d} {}", months[m - 1]),
        _ => value.to_string(),
    }
}

fn primary_button(ui: &mut Ui, label: &str) -> egui::Response {
    ui.add(
        Button::new(RichText::new(label).font(body_bold(14.0)).color(ACCENT_INK))
            .fill(ACCENT)
            .stroke(Stroke::NONE)
            .corner_radius(14)
            .min_size(vec2(0.0, 42.0)),
    )
}

fn secondary_button(ui: &mut Ui, label: &str) -> egui::Response {
    ui.add(
        Button::new(RichText::new(label).font(body_semibold(14.0)).color(INK))
            .fill(SURFACE2)
            .stroke(Stroke::new(1.0, BORDER))
            .corner_radius(14)
            .min_size(vec2(0.0, 42.0)),
    )
}

fn text_button(ui: &mut Ui, label: &str) -> egui::Response {
    ui.add(
        Button::new(RichText::new(label).font(body_bold(13.0)).color(ACCENT))
            .frame(false),
    )
}

impl SolesApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        setup_theme(&cc.egui_ctx);
        let (mut store, db_path, storage_warning) = open_store();
        let inti_hero = load_png_texture(&cc.egui_ctx, "soles-inti-hero", include_bytes!("../assets/inti_hero.png"));
        let wordmark = load_png_texture(&cc.egui_ctx, "soles-lockup", include_bytes!("../assets/soles_lockup.png"));
        let apoyo_qr = load_png_texture(&cc.egui_ctx, "soles-apoyo-qr", include_bytes!("../assets/apoyo_qr.png"));
        if std::env::var_os("SOLES_DEMO").is_some() {
            let _ = store.seed_demo();
        }
        let screen = match std::env::var("SOLES_START_SCREEN").unwrap_or_default().as_str() {
            "movimientos" => Screen::Movimientos,
            "plan" => Screen::Plan,
            "ajustes" => Screen::Ajustes,
            _ => Screen::Inicio,
        };
        let categories = store.list_categories().unwrap_or_default();
        let first = store.accounts_with_balances().ok().and_then(|v| v.into_iter().next());
        let first_account = first.as_ref().map(|a| a.account.id.clone()).unwrap_or_default();
        let first_currency = first.as_ref().map(|a| a.account.currency.clone()).unwrap_or_else(|| "PEN".into());
        let first_expense = categories.iter().find(|c| c.kind == "expense").map(|c| c.id.clone()).unwrap_or_default();
        let mut app = Self {
            store, db_path, screen,
            accounts: vec![], transactions: vec![], categories, budgets: vec![], cashflow: vec![], net_worth: vec![],
            month: current_month(), filter: String::new(),
            show_tx_form: false,
            tx_form: TxForm {
                kind: TxKind::Expense, amount: String::new(), currency: first_currency,
                account_id: first_account, to_account_id: String::new(), category_id: first_expense,
                creating_category: false, new_category: String::new(), note: String::new(),
                date: Local::now().date_naive().format("%Y-%m-%d").to_string(), error: None,
            },
            show_account_form: false,
            account_form: AccountForm { name: String::new(), kind: "cash".into(), currency: "PEN".into(), custom_currency: false, opening: String::new(), error: None },
            account_to_delete: None,
            update_available: None,
            show_budget_form: false,
            budget_form: BudgetForm { category_id: "cat-exp-food".into(), limit: String::new(), currency: "PEN".into(), custom_currency: false, error: None },
            hub: HubUi { host: "0.0.0.0".into(), port: DEFAULT_PORT.to_string(), token: random_token(), handle: None, message: String::new(), is_error: false },
            toast: None,
            last_hub_refresh: Instant::now(),
            storage_warning,
            inti_hero,
            wordmark,
            apoyo_qr,
            autostart_enabled: settings_links::autostart_enabled(),
            start_minimized: std::env::args().any(|arg| arg == "--start-minimized"),
            show_restore_backup: false,
            restore_backup_path: String::new(),
            restore_backup_error: None,
        };
        app.refresh();
        app
    }

    fn refresh(&mut self) {
        let month = self.month.clone();
        let accounts = self.store.accounts_with_balances();
        let transactions = self.store.list_transactions(300);
        let categories = self.store.list_categories();
        let budgets = self.store.list_budgets(Some(&month));
        let cashflow = self.store.cashflow_for_month(&month);
        let net_worth = self.store.net_worth_by_currency();
        match (accounts, transactions, categories, budgets, cashflow, net_worth) {
            (Ok(a), Ok(t), Ok(c), Ok(b), Ok(cf), Ok(n)) => {
                self.accounts = a; self.transactions = t; self.categories = c; self.budgets = b; self.cashflow = cf; self.net_worth = n;
            }
            _ => self.toast = Some(("No se pudieron leer los datos locales".into(), true)),
        }
    }

    fn notify(&mut self, text: impl Into<String>, error: bool) {
        self.toast = Some((text.into(), error));
    }

    fn open_tx_form(&mut self) {
        if self.accounts.is_empty() {
            self.show_account_form = true;
            self.notify("Crea primero una cuenta", false);
            return;
        }
        self.tx_form.amount.clear(); self.tx_form.note.clear(); self.tx_form.error = None;
        self.tx_form.creating_category = false; self.tx_form.new_category.clear();
        self.tx_form.kind = TxKind::Expense;
        self.tx_form.date = Local::now().date_naive().format("%Y-%m-%d").to_string();
        if !self.accounts.iter().any(|a| a.account.id == self.tx_form.account_id) {
            self.tx_form.account_id = self.accounts[0].account.id.clone();
        }
        if !self.categories.iter().any(|c| c.id == self.tx_form.category_id && c.kind == "expense") {
            self.tx_form.category_id = self.categories.iter().find(|c| c.kind == "expense").map(|c| c.id.clone()).unwrap_or_default();
        }
        if let Some(account) = self.accounts.iter().find(|a| a.account.id == self.tx_form.account_id) {
            self.tx_form.currency = account.account.currency.clone();
        }
        self.show_tx_form = true;
    }

    fn choose_tx_currency(&mut self, code: &str) {
        self.tx_form.currency = code.to_string();
        let keep_origin = self.accounts.iter()
            .any(|a| a.account.id == self.tx_form.account_id && a.account.currency == code);
        if !keep_origin {
            self.tx_form.account_id = self.accounts.iter()
                .find(|a| a.account.currency == code)
                .map(|a| a.account.id.clone())
                .unwrap_or_default();
        }
        if self.tx_form.kind == TxKind::Transfer {
            let valid_to = self.accounts.iter()
                .any(|a| a.account.id == self.tx_form.to_account_id
                    && a.account.currency == code
                    && a.account.id != self.tx_form.account_id);
            if !valid_to {
                self.tx_form.to_account_id = self.accounts.iter()
                    .find(|a| a.account.currency == code && a.account.id != self.tx_form.account_id)
                    .map(|a| a.account.id.clone())
                    .unwrap_or_default();
            }
        }
        self.tx_form.error = None;
    }

    fn submit_tx(&mut self) {
        let form = &mut self.tx_form;
        let amount = match parse_amount(&form.amount) { Ok(v) => v, Err(e) => { form.error = Some(e); return; } };
        form.currency = form.currency.trim().to_ascii_uppercase();
        if form.currency.len() != 3 || !form.currency.bytes().all(|b| b.is_ascii_alphabetic()) {
            form.error = Some("Elige una moneda o escribe su código ISO de 3 letras".into());
            return;
        }
        if !self.accounts.iter().any(|a| a.account.id == form.account_id && a.account.currency == form.currency) {
            form.error = Some("Elige una cuenta de la moneda del movimiento".into());
            return;
        }
        if form.kind == TxKind::Transfer && !self.accounts.iter().any(|a| {
            a.account.id == form.to_account_id && a.account.currency == form.currency && a.account.id != form.account_id
        }) {
            form.error = Some("Elige una cuenta destino en la misma moneda".into());
            return;
        }
        if form.kind != TxKind::Transfer
            && !self.categories.iter().any(|c| c.id == form.category_id && c.kind == form.kind.as_str())
        {
            form.error = Some("Elige una categoría o crea una nueva".into());
            return;
        }
        let (category, to_account) = match form.kind {
            TxKind::Transfer => (None, if form.to_account_id.is_empty() { None } else { Some(form.to_account_id.clone()) }),
            _ => (Some(form.category_id.clone()), None),
        };
        let input = NewTransaction {
            kind: form.kind.clone(), amount_minor: amount, account_id: form.account_id.clone(),
            to_account_id: to_account, category_id: category, note: form.note.trim().to_string(), occurred_on: form.date.clone(),
        };
        match self.store.add_transaction(input) {
            Ok(_) => {
                self.show_tx_form = false;
                self.refresh();
                let _ = self.store.set_last_sync_seq(self.store.last_sync_seq().unwrap_or(0));
                self.notify("Movimiento guardado en tu dispositivo", false);
            }
            Err(error) => self.tx_form.error = Some(error.to_string()),
        }
    }

    fn submit_account(&mut self) {
        let form = &mut self.account_form;
        let name = form.name.trim().to_string();
        if name.is_empty() { form.error = Some("Ponle un nombre a la cuenta".into()); return; }
        let opening = if form.opening.trim().is_empty() { 0 } else {
            match parse_amount(&form.opening) { Ok(v) => v, Err(e) => { form.error = Some(e); return; } }
        };
        let currency = form.currency.trim().to_ascii_uppercase();
        if currency.len() != 3 || !currency.bytes().all(|b| b.is_ascii_alphabetic()) {
            form.error = Some("Escribe un código de moneda ISO de 3 letras (por ejemplo BRL)".into());
            return;
        }
        match self.store.create_account(&name, &form.kind, &currency, opening) {
            Ok(account) => {
                self.show_account_form = false;
                self.account_form.name.clear(); self.account_form.opening.clear(); self.account_form.error = None;
                self.account_form.currency = "PEN".into(); self.account_form.custom_currency = false;
                if self.tx_form.account_id.is_empty() { self.tx_form.account_id = account.id; }
                self.refresh();
                self.notify("Cuenta creada. Todo listo para registrar.", false);
            }
            Err(error) => self.account_form.error = Some(error.to_string()),
        }
    }

    fn submit_budget(&mut self) {
        let form = &mut self.budget_form;
        let limit = match parse_amount(&form.limit) { Ok(v) => v, Err(e) => { form.error = Some(e); return; } };
        let month = self.month.clone();
        let currency = form.currency.trim().to_ascii_uppercase();
        if currency.len() != 3 || !currency.bytes().all(|b| b.is_ascii_alphabetic()) {
            form.error = Some("Escribe un código de moneda ISO de 3 letras (por ejemplo BRL)".into());
            return;
        }
        match self.store.set_budget(&month, &form.category_id, limit, &currency) {
            Ok(_) => {
                self.show_budget_form = false;
                self.budget_form.limit.clear(); self.budget_form.error = None;
                self.budget_form.currency = "PEN".into(); self.budget_form.custom_currency = false;
                self.refresh();
                self.notify("Presupuesto mensual guardado", false);
            }
            Err(error) => self.budget_form.error = Some(error.to_string()),
        }
    }

    fn export_csv(&mut self) {
        let dir = self.db_path.parent().unwrap_or(&self.db_path).join("exportaciones");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join(format!("soles-movimientos-{}.csv", Local::now().format("%Y%m%d-%H%M%S")));
        match self.store.write_csv(&path) {
            Ok(()) => self.notify(format!("CSV exportado: {}", path.display()), false),
            Err(error) => self.notify(format!("No se pudo exportar: {error}"), true),
        }
    }

    fn export_json(&mut self) {
        let dir = self.db_path.parent().unwrap_or(&self.db_path).join("exportaciones");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join(format!("soles-respaldo-{}.json", Local::now().format("%Y%m%d-%H%M%S")));
        match self.store.write_backup_json(&path) {
            Ok(()) => self.notify(format!("Respaldo JSON exportado: {}", path.display()), false),
            Err(error) => self.notify(format!("No se pudo exportar: {error}"), true),
        }
    }

    fn restore_backup(&mut self) {
        let path = PathBuf::from(self.restore_backup_path.trim());
        let json = match std::fs::read_to_string(&path) {
            Ok(json) => json,
            Err(error) => {
                self.restore_backup_error = Some(format!("No se pudo leer el archivo: {error}"));
                return;
            }
        };
        let dir = self.db_path.parent().unwrap_or(&self.db_path).join("exportaciones");
        let _ = std::fs::create_dir_all(&dir);
        let safety = dir.join(format!(
            "soles-antes-de-restaurar-{}.json",
            Local::now().format("%Y%m%d-%H%M%S")
        ));
        if let Err(error) = self.store.write_backup_json(&safety) {
            self.restore_backup_error = Some(format!("No se pudo crear la copia de seguridad previa: {error}"));
            return;
        }
        match self.store.import_backup_json(&json) {
            Ok(transactions) => {
                self.show_restore_backup = false;
                self.restore_backup_path.clear();
                self.restore_backup_error = None;
                self.month = current_month();
                self.filter.clear();
                self.refresh();
                self.notify(
                    format!("Respaldo restaurado · {transactions} movimientos. La copia previa quedó en {}", safety.display()),
                    false,
                );
            }
            Err(error) => self.restore_backup_error = Some(format!("El respaldo no es válido: {error}")),
        }
    }

    fn toggle_hub(&mut self) {
        if let Some(handle) = self.hub.handle.take() {
            handle.stop();
            self.hub.message = "Hub detenido. Puedes seguir usando SOLES sin conexión.".into();
            self.hub.is_error = false;
            return;
        }
        let port: u16 = match self.hub.port.trim().parse() {
            Ok(port) if port > 0 => port,
            _ => { self.hub.message = "El puerto debe ser un número entre 1 y 65535".into(); self.hub.is_error = true; return; }
        };
        match soles_hub::spawn(&self.db_path, &self.hub.host, port, &self.hub.token) {
            Ok(handle) => {
                self.hub.message = format!("Activo en http://{} · token: {}", handle.addr, handle.token);
                self.hub.is_error = false;
                self.hub.handle = Some(handle);
                self.notify("Hub local encendido. Ya puedes sincronizar Android.", false);
            }
            Err(error) => { self.hub.message = format!("No se pudo iniciar: {error}"); self.hub.is_error = true; }
        }
    }

    fn draw_sidebar(&mut self, ui: &mut Ui) {
        let lockup = self.wordmark.clone();
        let inti = self.inti_hero.clone();
        ui.add_space(6.0);
        ui.vertical_centered(|ui| {
            ui.add(Image::new(&lockup).fit_to_exact_size(vec2(210.0, 86.0)));
        });
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            ui.add_space(2.0);
            Frame::new()
                .fill(SURFACE)
                .stroke(Stroke::new(1.0, BORDER))
                .corner_radius(50)
                .inner_margin(Margin::symmetric(11, 6))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new("100% GRATIS · SIN ANUNCIOS")
                            .font(body_semibold(9.5))
                            .color(ACCENT),
                    );
                });
        });
        ui.add_space(24.0);
        let items = [
            (Screen::Inicio, "Resumen"),
            (Screen::Movimientos, "Movimientos"),
            (Screen::Plan, "Plan mensual"),
            (Screen::Ajustes, "Ajustes y hub"),
        ];
        for (screen, label) in items {
            let selected = self.screen == screen;
            let fill = if selected { ACCENT } else { Color32::TRANSPARENT };
            let text_color = if selected { ACCENT_INK } else { MUTED };
            let font = if selected { body_bold(15.0) } else { body_semibold(15.0) };
            let response = Frame::new()
                .fill(fill)
                .corner_radius(14)
                .inner_margin(Margin::symmetric(16, 11))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(label).font(font).color(text_color));
                })
                .response
                .interact(Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            if response.clicked() {
                self.screen = screen;
                self.refresh();
            }
            ui.add_space(4.0);
        }
        let remaining = ui.available_height();
        if remaining > 250.0 {
            let sun_size = 108.0_f32.min((remaining - 92.0).max(70.0));
            ui.add_space((remaining - sun_size - 88.0).max(0.0));
            ui.vertical_centered(|ui| {
                ui.add(Image::new(&inti).fit_to_exact_size(vec2(sun_size, sun_size)));
            });
        } else {
            ui.add_space(8.0);
        }
        ui.vertical_centered(|ui| {
            ui.label(RichText::new("Local. Privado. Tuyo.").font(body_semibold(11.5)).color(INK));
            ui.label(RichText::new(format!("v{APP_VERSION} · estable")).font(body(10.5)).color(MUTED));
        });
    }

    fn page_header(
        &mut self,
        ui: &mut Ui,
        title: &str,
        subtitle: &str,
        action: Option<&str>,
    ) -> Option<egui::Response> {
        let mut action_response = None;
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new(title).font(display(32.0)).color(INK));
                ui.label(RichText::new(subtitle).font(body(13.5)).color(MUTED));
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if let Some(label) = action {
                    action_response = Some(primary_button(ui, label));
                }
            });
        });
        ui.add_space(18.0);
        action_response
    }

    fn draw_home(&mut self, ui: &mut Ui) {
        let inti = self.inti_hero.clone();
        let month = month_label(&self.month);
        let action = self.page_header(
            ui,
            "Tu dinero, claro.",
            &format!("Resumen de {month} · funciona sin conexión"),
            if self.accounts.is_empty() { None } else { Some("＋ Nuevo movimiento") },
        );
        if let Some(response) = action {
            if response.clicked() {
                self.open_tx_form();
            }
        }

        if self.accounts.is_empty() {
            let mut add_account = false;
            let mut load_demo = false;
            hero_frame().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.set_max_width(560.0);
                        ui.label(RichText::new("EMPIEZA AQUÍ").font(body_semibold(11.0)).color(ACCENT));
                        ui.add_space(4.0);
                        ui.label(RichText::new("Empieza con una cuenta").font(display(34.0)).color(INK));
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new("Todo queda en tu equipo. Sin registro, sin anuncios y sin funciones bloqueadas. Crea una cuenta o carga los datos de ejemplo para recorrer la app.")
                                .font(body(14.0))
                                .color(MUTED),
                        );
                        ui.add_space(18.0);
                        ui.horizontal(|ui| {
                            if primary_button(ui, "＋ Crear cuenta").clicked() {
                                add_account = true;
                            }
                            if secondary_button(ui, "Cargar datos de ejemplo").clicked() {
                                load_demo = true;
                            }
                        });
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add(Image::new(&inti).fit_to_exact_size(vec2(190.0, 190.0)));
                    });
                });
            });
            if add_account {
                self.show_account_form = true;
            }
            if load_demo {
                self.load_demo();
            }
            return;
        }

        hero_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_max_width(720.0);
                    ui.label(RichText::new("SALDO TOTAL").font(body_semibold(11.0)).color(ACCENT));
                    ui.add_space(4.0);
                    if self.net_worth.is_empty() {
                        ui.label(RichText::new("S/ 0,00").font(display(39.0)).color(INK));
                    } else {
                        ui.horizontal_wrapped(|ui| {
                            for total in &self.net_worth {
                                ui.label(
                                    RichText::new(format_minor(total.balance_minor, &total.currency))
                                        .font(display(39.0))
                                        .color(INK),
                                );
                                ui.add_space(18.0);
                            }
                        });
                    }
                    ui.label(RichText::new("Cada moneda va por su lado. Nada de conversiones a escondidas.").font(body(12.5)).color(MUTED));
                    ui.add_space(16.0);
                    if self.cashflow.is_empty() {
                        ui.label(RichText::new("Aún no hay movimientos este mes. Registra el primero y empieza a ver tu panorama.").font(body(12.5)).color(MUTED));
                    } else {
                        for flow in &self.cashflow {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(format!("Ingresos · {}", flow.currency)).font(body(11.5)).color(MUTED));
                                ui.label(RichText::new(format_minor(flow.income_minor, &flow.currency)).font(display_medium(18.0)).color(ACCENT));
                                ui.add_space(18.0);
                                ui.label(RichText::new(format!("Gastos · {}", flow.currency)).font(body(11.5)).color(MUTED));
                                ui.label(RichText::new(format_minor(flow.expense_minor, &flow.currency)).font(display_medium(18.0)).color(INK));
                            });
                            let total = flow.income_minor + flow.expense_minor;
                            if total > 0 {
                                let ratio = (flow.income_minor as f32 / total as f32).clamp(0.0, 1.0);
                                let (rect, _) = ui.allocate_exact_size(vec2(420.0, 5.0), Sense::hover());
                                ui.painter().rect_filled(rect, CornerRadius::same(3), SURFACE3);
                                if ratio > 0.0 {
                                    let fill_rect = egui::Rect::from_min_size(
                                        rect.min,
                                        vec2((rect.width() * ratio).max(2.0), rect.height()),
                                    );
                                    ui.painter().rect_filled(fill_rect, CornerRadius::same(3), ACCENT);
                                }
                            }
                        }
                    }
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add(Image::new(&inti).fit_to_exact_size(vec2(164.0, 164.0)));
                });
            });
        });
        ui.add_space(26.0);

        let mut add_account = false;
        ui.horizontal(|ui| {
            ui.label(RichText::new("Tus cuentas").font(display(22.0)).color(INK));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if text_button(ui, "＋ Nueva cuenta").clicked() {
                    add_account = true;
                }
            });
        });
        ui.add_space(4.0);
        let mut delete_request: Option<String> = None;
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            let count = self.accounts.len();
            for (index, item) in self.accounts.iter().enumerate() {
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(vec2(36.0, 36.0), Sense::hover());
                    ui.painter().circle_filled(rect.center(), 18.0, SURFACE3);
                    ui.painter().text(
                        rect.center(),
                        Align2::CENTER_CENTER,
                        &item.account.name.chars().next().unwrap_or('S').to_string(),
                        body_bold(15.0),
                        ACCENT,
                    );
                    ui.vertical(|ui| {
                        ui.label(RichText::new(&item.account.name).font(body_bold(14.5)).color(INK));
                        ui.label(RichText::new(kind_label(&item.account.kind)).font(body(11.5)).color(MUTED));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format_minor(item.balance_minor, &item.account.currency))
                                .font(display_medium(18.0))
                                .color(if item.balance_minor < 0 { DANGER } else { INK }),
                        );
                        if ui.add(
                            Button::new(RichText::new("Eliminar").font(body_semibold(11.5)).color(MUTED))
                                .frame(false),
                        ).on_hover_text("Eliminar esta cuenta y sus movimientos").clicked() {
                            delete_request = Some(item.account.id.clone());
                        }
                    });
                });
                if index + 1 < count {
                    divider(ui);
                }
            }
        });
        if add_account {
            self.show_account_form = true;
        }
        if delete_request.is_some() {
            self.account_to_delete = delete_request;
        }
        ui.add_space(26.0);

        let mut see_all = false;
        ui.horizontal(|ui| {
            ui.label(RichText::new("Últimos movimientos").font(display(22.0)).color(INK));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if text_button(ui, "Ver todos").clicked() {
                    see_all = true;
                }
            });
        });
        ui.add_space(4.0);
        let recent: Vec<TransactionView> = self.transactions.iter().take(5).cloned().collect();
        if recent.is_empty() {
            card_frame().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("Todavía no hay movimientos").font(display_medium(19.0)).color(INK));
                ui.label(RichText::new("Registra el primero y empieza a ver tu panorama.").font(body(12.5)).color(MUTED));
            });
        } else {
            card_frame().show(ui, |ui| {
                ui.set_width(ui.available_width());
                let count = recent.len();
                for (index, view) in recent.iter().enumerate() {
                    self.draw_tx_row(ui, view, false);
                    if index + 1 < count {
                        divider(ui);
                    }
                }
            });
        }
        if see_all {
            self.screen = Screen::Movimientos;
            self.refresh();
        }
    }

    fn draw_tx_row(&self, ui: &mut Ui, view: &TransactionView, show_actions: bool) -> bool {
        let t = &view.transaction;
        let color = parse_hex(view.category_color.as_deref().unwrap_or("#9B8CFF"));
        let _ = color;
        let title = if t.note.trim().is_empty() {
            view.category_name
                .clone()
                .unwrap_or_else(|| if t.kind == "transfer" { "Transferencia".into() } else { "Movimiento".into() })
        } else {
            t.note.clone()
        };
        let subtitle = if t.kind == "transfer" {
            format!(
                "{} · {} → {}",
                short_date(&t.occurred_on),
                view.account_name,
                view.to_account_name.clone().unwrap_or_default()
            )
        } else {
            format!(
                "{} · {} · {}",
                short_date(&t.occurred_on),
                view.category_name.clone().unwrap_or_default(),
                view.account_name
            )
        };
        let (symbol, symbol_color) = match t.kind.as_str() {
            "income" => ("+", ACCENT),
            "expense" => ("−", MUTED),
            _ => ("↔", VIOLET),
        };
        let (amount, amount_color) = match t.kind.as_str() {
            "income" => (format!("+{}", format_minor(t.amount_minor, &t.currency)), ACCENT),
            "expense" => (format!("−{}", format_minor(t.amount_minor, &t.currency)), INK),
            _ => (format_minor(t.amount_minor, &t.currency), MUTED),
        };
        let mut deleted = false;
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
            ui.painter().circle_filled(rect.center(), 17.0, SURFACE3);
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, symbol, body_bold(18.0), symbol_color);
            ui.vertical(|ui| {
                ui.label(RichText::new(title).font(body_semibold(14.5)).color(INK));
                ui.label(RichText::new(subtitle).font(body(11.5)).color(MUTED));
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if show_actions {
                    let delete = ui.add(
                        Button::new(RichText::new("Eliminar").font(body_semibold(11.5)).color(DANGER))
                            .frame(false),
                    );
                    if delete.clicked() {
                        deleted = true;
                    }
                }
                ui.label(RichText::new(amount).font(display_medium(16.5)).color(amount_color));
            });
        });
        deleted
    }

    fn draw_movements(&mut self, ui: &mut Ui) {
        let action = self.page_header(
            ui,
            "Movimientos",
            "Todo lo que entra, sale o cambia de cuenta.",
            Some("＋ Nuevo movimiento"),
        );
        if let Some(response) = action {
            if response.clicked() {
                self.open_tx_form();
            }
        }
        if self.accounts.is_empty() {
            card_frame().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("Primero crea una cuenta").font(display_medium(20.0)).color(INK));
                ui.label(RichText::new("En Resumen puedes crear tu primera cuenta o cargar los datos de ejemplo.").font(body(12.5)).color(MUTED));
            });
            return;
        }

        Frame::new()
            .fill(SURFACE)
            .stroke(Stroke::new(1.0, BORDER))
            .corner_radius(14)
            .inner_margin(Margin::symmetric(14, 9))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Buscar").font(body_semibold(12.5)).color(MUTED));
                    ui.add(
                        TextEdit::singleline(&mut self.filter)
                            .hint_text("Nota, categoría o cuenta")
                            .frame(Frame::NONE)
                            .desired_width((ui.available_width() - 90.0).max(180.0)),
                    );
                    if !self.filter.is_empty() && text_button(ui, "Limpiar").clicked() {
                        self.filter.clear();
                    }
                });
            });
        ui.add_space(6.0);

        let needle = self.filter.trim().to_lowercase();
        let views: Vec<TransactionView> = self
            .transactions
            .iter()
            .filter(|view| {
                if needle.is_empty() {
                    return true;
                }
                let haystack = format!(
                    "{} {} {} {}",
                    view.transaction.note,
                    view.category_name.clone().unwrap_or_default(),
                    view.account_name,
                    view.transaction.occurred_on
                )
                .to_lowercase();
                haystack.contains(&needle)
            })
            .take(200)
            .cloned()
            .collect();
        ui.label(
            RichText::new(format!(
                "{} {}",
                views.len(),
                if views.len() == 1 { "movimiento" } else { "movimientos" }
            ))
            .font(body(12.0))
            .color(MUTED),
        );
        ui.add_space(3.0);
        if views.is_empty() {
            card_frame().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("Sin resultados").font(display_medium(20.0)).color(INK));
                ui.label(RichText::new("Prueba con otra nota, categoría o cuenta.").font(body(12.5)).color(MUTED));
            });
            return;
        }

        let mut to_delete: Option<String> = None;
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            let count = views.len();
            for (index, view) in views.iter().enumerate() {
                if self.draw_tx_row(ui, view, true) {
                    to_delete = Some(view.transaction.id.clone());
                }
                if index + 1 < count {
                    divider(ui);
                }
            }
        });
        if let Some(id) = to_delete {
            match self.store.delete_transaction(&id) {
                Ok(()) => {
                    self.refresh();
                    self.notify("Movimiento eliminado (queda en el historial de cambios)", false);
                }
                Err(error) => self.notify(format!("No se pudo eliminar: {error}"), true),
            }
        }
    }

    fn draw_plan(&mut self, ui: &mut Ui) {
        let month = month_label(&self.month);
        let action = self.page_header(
            ui,
            "Plan mensual",
            &format!("Presupuestos de {month}"),
            Some("＋ Crear presupuesto"),
        );
        if let Some(response) = action {
            if response.clicked() && self.categories.iter().any(|c| c.id == self.budget_form.category_id) {
                self.show_budget_form = true;
            }
        }
        if self.budgets.is_empty() {
            card_frame().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("Todavía no tienes presupuestos").font(display_medium(22.0)).color(INK));
                ui.add_space(3.0);
                ui.label(RichText::new("Ponle un límite a una categoría y verás cuánto te queda este mes. Puedes cambiarlo cuando quieras.").font(body(12.5)).color(MUTED));
            });
            return;
        }
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            let count = self.budgets.len();
            for (index, budget) in self.budgets.iter().enumerate() {
                let ratio = if budget.limit_minor > 0 {
                    budget.spent_minor as f32 / budget.limit_minor as f32
                } else {
                    0.0
                };
                let tone = if ratio >= 0.9 {
                    DANGER
                } else if ratio >= 0.75 {
                    VIOLET
                } else {
                    ACCENT
                };
                let remaining = budget.limit_minor - budget.spent_minor;
                ui.horizontal(|ui| {
                    let (dot, _) = ui.allocate_exact_size(vec2(9.0, 9.0), Sense::hover());
                    ui.painter().circle_filled(dot.center(), 4.5, parse_hex(&budget.category_color));
                    ui.label(RichText::new(&budget.category_name).font(display_medium(19.0)).color(INK));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("{:.0}%", ratio * 100.0))
                                .font(display_medium(14.0))
                                .color(tone),
                        );
                    });
                });
                ui.add_space(4.0);
                ui.add(
                    ProgressBar::new(ratio.clamp(0.0, 1.0))
                        .desired_width(ui.available_width())
                        .desired_height(8.0)
                        .fill(tone),
                );
                ui.add_space(3.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "{} de {}",
                            format_minor(budget.spent_minor, &budget.currency),
                            format_minor(budget.limit_minor, &budget.currency)
                        ))
                        .font(body(12.0))
                        .color(MUTED),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if remaining >= 0 {
                            ui.label(
                                RichText::new(format!("Quedan {}", format_minor(remaining, &budget.currency)))
                                    .font(body_semibold(12.5))
                                    .color(INK),
                            );
                        } else {
                            ui.label(
                                RichText::new(format!("Excedido por {}", format_minor(-remaining, &budget.currency)))
                                    .font(body_semibold(12.5))
                                    .color(DANGER),
                            );
                        }
                    });
                });
                if index + 1 < count {
                    divider(ui);
                }
            }
        });
    }

    fn draw_settings(&mut self, ui: &mut Ui) {
        self.page_header(ui, "Ajustes", "Datos, respaldo y conexión local.", None);
        let mut check_update = false;
        if let Some(warning) = self.storage_warning.clone() {
            Frame::new()
                .fill(Color32::from_rgb(36, 27, 35))
                .stroke(Stroke::new(1.0, DANGER))
                .corner_radius(16)
                .inner_margin(Margin::same(16))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new("Aviso de almacenamiento").font(body_bold(13.0)).color(DANGER));
                    ui.label(RichText::new(warning).font(body(12.5)).color(INK));
                });
            ui.add_space(12.0);
        }

        let mut export_csv = false;
        let mut export_json = false;
        let mut load_demo = false;
        let mut open_restore = false;
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(42.0, 42.0), Sense::hover());
                ui.painter().circle_filled(rect.center(), 21.0, SURFACE2);
                ui.painter().text(rect.center(), Align2::CENTER_CENTER, "↓", body_bold(20.0), ACCENT);
                ui.vertical(|ui| {
                    ui.label(RichText::new("Tus datos, siempre tuyos").font(display_medium(22.0)).color(INK));
                    ui.label(RichText::new("Llévate tus movimientos en CSV o un respaldo JSON completo cuando quieras.").font(body(12.5)).color(MUTED));
                });
            });
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if primary_button(ui, "Exportar CSV").clicked() {
                    export_csv = true;
                }
                if secondary_button(ui, "Exportar respaldo JSON").clicked() {
                    export_json = true;
                }
                if secondary_button(ui, "Restaurar respaldo…").clicked() {
                    open_restore = true;
                }
                if self.accounts.is_empty() && secondary_button(ui, "Cargar datos de ejemplo").clicked() {
                    load_demo = true;
                }
            });
            ui.add_space(8.0);
            ui.label(RichText::new(format!("Carpeta de datos: {}", self.db_path.display())).font(body(10.5)).color(MUTED));
        });
        if export_csv {
            self.export_csv();
        }
        if export_json {
            self.export_json();
        }
        if load_demo {
            self.load_demo();
        }
        if open_restore {
            self.show_restore_backup = true;
            self.restore_backup_path.clear();
            self.restore_backup_error = None;
        }
        ui.add_space(14.0);

        let mut toggle_hub = false;
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Hub local").font(display_medium(22.0)).color(INK));
                        let active = self.hub.handle.is_some();
                        ui.label(
                            RichText::new(if active { "● activo" } else { "● inactivo" })
                                .font(body_semibold(11.0))
                                .color(if active { ACCENT } else { MUTED }),
                        );
                    });
                    ui.label(RichText::new("Sincroniza con tu PC por la red local.").font(body(12.5)).color(MUTED));
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let label = if self.hub.handle.is_some() { "Detener hub" } else { "Iniciar hub" };
                    if primary_button(ui, label).clicked() {
                        toggle_hub = true;
                    }
                });
            });
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new("Interfaz").font(body(11.0)).color(MUTED));
                    ui.add(TextEdit::singleline(&mut self.hub.host).desired_width(130.0));
                });
                ui.vertical(|ui| {
                    ui.label(RichText::new("Puerto").font(body(11.0)).color(MUTED));
                    ui.add(TextEdit::singleline(&mut self.hub.port).desired_width(82.0));
                });
                ui.vertical(|ui| {
                    ui.label(RichText::new("Token").font(body(11.0)).color(MUTED));
                    ui.add(TextEdit::singleline(&mut self.hub.token).desired_width(238.0));
                });
            });
            ui.add_space(2.0);
            ui.label(RichText::new("En Android Emulator usa http://10.0.2.2:8787 y pega el mismo token. En un teléfono físico usa la IP Wi-Fi de este PC.").font(body(11.5)).color(MUTED));
            if !self.hub.message.is_empty() {
                ui.label(RichText::new(&self.hub.message).font(body(12.0)).color(if self.hub.is_error { DANGER } else { ACCENT }));
            }
            ui.label(RichText::new("Seguridad: HTTP + token para tu red local. Aún no hay TLS; no expongas este puerto a Internet.").font(body(11.0)).color(WARN));
        });
        if toggle_hub {
            self.toggle_hub();
        }

        let mut support_error: Option<String> = None;
        ui.add_space(14.0);
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new("Apoyar SOLES").font(display_medium(22.0)).color(INK));
            ui.label(RichText::new("Es gratis y sin anuncios. Si te sirve, puedes apoyar el proyecto con Ko-fi o un QR. ¡Gracias!").font(body(12.5)).color(MUTED));
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.add(Image::new(&self.apoyo_qr).fit_to_exact_size(vec2(116.0, 116.0)));
                ui.add_space(12.0);
                ui.vertical(|ui| {
                    if secondary_button(ui, "Abrir imagen del QR").clicked() {
                        support_error = settings_links::open_support_qr().err();
                    }
                    if secondary_button(ui, "Descargar QR").clicked() {
                        match settings_links::download_support_qr() {
                            Ok(path) => self.notify(format!("QR guardado en {}", path.display()), false),
                            Err(error) => support_error = Some(error),
                        }
                    }
                    ui.add_space(8.0);
                    ui.hyperlink_to(
                        RichText::new("Ko-fi · eddydktslorp").font(body_semibold(13.0)).color(ACCENT),
                        settings_links::SUPPORT_URL,
                    );
                });
            });
        });
        if let Some(error) = support_error {
            self.notify(error, true);
        }
        let mut autostart = self.autostart_enabled;
        if ui.checkbox(&mut autostart, "Iniciar SOLES minimizado al encender Windows").changed() {
            match settings_links::set_autostart(autostart) {
                Ok(()) => {
                    self.autostart_enabled = autostart;
                    self.notify(
                        if autostart { "SOLES se iniciará minimizado al encender Windows" } else { "Inicio automático desactivado" },
                        false,
                    );
                }
                Err(error) => self.notify(error, true),
            }
        }

        ui.add_space(18.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(format!("SOLES v{APP_VERSION}")).font(body_bold(12.0)).color(INK));
            ui.label(RichText::new("· PolyForm Noncommercial 1.0.0 · Sin anuncios. Sin pagos. Sin nube.").font(body(11.5)).color(MUTED));
        });
        ui.label(RichText::new("SQLite local · Rust nativo · Si mañana no hay internet, tus cuentas siguen aquí.").font(body(11.5)).color(MUTED));
        ui.label(RichText::new(settings_links::AUTHOR_CREDIT).font(body_semibold(11.5)).color(INK));
        if secondary_button(ui, "Buscar actualizaciones").clicked() {
            check_update = true;
        }
        if check_update {
            match self_update::check_for_updates(APP_VERSION) {
                Ok(Some(update)) => self.update_available = Some(update),
                Ok(None) => self.notify(format!("Tienes la última versión (v{APP_VERSION})."), false),
                Err(error) => self.notify(error, true),
            }
        }
    }

    fn load_demo(&mut self) {
        match self.store.seed_demo() {
            Ok(true) => { self.refresh(); self.notify("Datos de ejemplo cargados. Son tuyos: edítalos o expórtalos.", false); }
            Ok(false) => self.notify("Ya existen cuentas; no se añadieron datos de ejemplo", false),
            Err(error) => self.notify(format!("No se pudieron cargar los datos: {error}"), true),
        }
    }

    fn show_dialogs(&mut self, ctx: &egui::Context) {
        if let Some(update) = self.update_available.clone() {
            let mut install = false;
            let mut close = false;
            egui::Window::new("Actualización disponible").collapsible(false).resizable(false)
                .min_width(420.0).max_width(420.0).anchor(Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label(RichText::new(format!("SOLES v{} está disponible", update.version)).font(display(24.0)).color(INK));
                    ui.add_space(6.0);
                    ui.label(RichText::new("Se descargará desde los releases oficiales de GitHub y se sustituirá este ejecutable. La aplicación se reiniciará.").font(body(12.5)).color(MUTED));
                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        if secondary_button(ui, "Más tarde").clicked() { close = true; }
                        if primary_button(ui, "Descargar e instalar").clicked() { install = true; }
                    });
                });
            if close { self.update_available = None; }
            if install {
                self.update_available = None;
                if let Err(error) = self_update::install_update(&update) {
                    self.notify(error, true);
                }
            }
        }
        if let Some(account_id) = self.account_to_delete.clone() {
            let target = self.accounts.iter()
                .find(|item| item.account.id == account_id)
                .cloned();
            if let Some(item) = target {
                let moved = self.store.count_account_transactions(&account_id).unwrap_or(0);
                let mut confirm = false;
                let mut close = false;
                egui::Window::new("Eliminar cuenta").collapsible(false).resizable(false)
                    .min_width(420.0).max_width(420.0).anchor(Align2::CENTER_CENTER, [0.0, 0.0])
                    .show(ctx, |ui| {
                        ui.label(RichText::new(&item.account.name).font(display(25.0)).color(INK));
                        ui.label(RichText::new(kind_label(&item.account.kind)).font(body(12.0)).color(MUTED));
                        ui.add_space(12.0);
                        let warning = match moved {
                            0 => "Esta cuenta no tiene movimientos asociados.".to_string(),
                            1 => "Se eliminará también 1 movimiento de esta cuenta.".to_string(),
                            n => format!("Se eliminarán también {n} movimientos de esta cuenta."),
                        };
                        ui.label(RichText::new(warning).font(body_semibold(13.0)).color(INK));
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new("Se quitará de este equipo y, al sincronizar, de los demás. Los presupuestos se conservan. No se puede deshacer.")
                                .font(body(12.0))
                                .color(MUTED),
                        );
                        ui.add_space(14.0);
                        ui.horizontal(|ui| {
                            if ui.add(
                                Button::new(RichText::new("Eliminar cuenta").font(body_bold(13.5)).color(BG))
                                    .fill(DANGER).stroke(Stroke::NONE).corner_radius(12).min_size(vec2(0.0, 40.0)),
                            ).clicked() {
                                confirm = true;
                            }
                            if secondary_button(ui, "Cancelar").clicked() {
                                close = true;
                            }
                        });
                    });
                if confirm {
                    match self.store.delete_account(&account_id) {
                        Ok(removed) => {
                            self.account_to_delete = None;
                            self.refresh();
                            let message = match removed {
                                0 => "Cuenta eliminada".to_string(),
                                1 => "Cuenta eliminada · 1 movimiento".to_string(),
                                n => format!("Cuenta eliminada · {n} movimientos"),
                            };
                            self.notify(message, false);
                        }
                        Err(error) => self.notify(format!("No se pudo eliminar la cuenta: {error}"), true),
                    }
                } else if close {
                    self.account_to_delete = None;
                }
            } else {
                self.account_to_delete = None;
            }
        }
        if self.show_tx_form {
            let mut save = false;
            let mut close = false;
            let mut create_category = false;
            let mut currency_change: Option<String> = None;
            let kind_before = self.tx_form.kind.clone();
            let mut tx_currencies: Vec<String> = self.accounts.iter().map(|a| a.account.currency.clone()).collect();
            tx_currencies.sort(); tx_currencies.dedup();
            egui::Window::new("Nuevo movimiento").collapsible(false).resizable(false).min_width(460.0).max_width(460.0).anchor(Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
                ui.label(RichText::new("Registra en segundos. Se guarda primero en tu equipo.").size(12.0).color(MUTED));
                ui.add_space(5.0);
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.tx_form.kind, TxKind::Expense, "Gasto");
                    ui.selectable_value(&mut self.tx_form.kind, TxKind::Income, "Ingreso");
                    ui.selectable_value(&mut self.tx_form.kind, TxKind::Transfer, "Transferencia");
                });
                if self.tx_form.kind != kind_before {
                    self.tx_form.creating_category = false;
                    self.tx_form.new_category.clear();
                    if self.tx_form.kind != TxKind::Transfer {
                        let wanted = self.tx_form.kind.as_str();
                        if !self.categories.iter().any(|c| c.id == self.tx_form.category_id && c.kind == wanted) {
                            self.tx_form.category_id = self.categories.iter().find(|c| c.kind == wanted).map(|c| c.id.clone()).unwrap_or_default();
                        }
                    }
                    self.tx_form.error = None;
                }
                ui.add_space(5.0);
                ui.label("Importe");
                ui.add(TextEdit::singleline(&mut self.tx_form.amount).hint_text("0.00").font(display(32.0)).desired_width(ui.available_width()));
                ui.label(RichText::new("Moneda").size(11.5).color(MUTED));
                ui.horizontal_wrapped(|ui| {
                    for code in &tx_currencies {
                        if ui.selectable_label(self.tx_form.currency == *code, code).clicked() && self.tx_form.currency != *code {
                            currency_change = Some(code.clone());
                        }
                    }
                    ui.label(RichText::new("Usa una cuenta de esa moneda o crea una nueva.").size(10.5).color(MUTED));
                });
                if let Some(code) = currency_change.take() { self.choose_tx_currency(&code); }
                ui.label(RichText::new("Cuenta origen").size(11.5).color(MUTED));
                let selected_account = self.accounts.iter().find(|a| a.account.id == self.tx_form.account_id).map(|a| format!("{} · {}", a.account.name, a.account.currency)).unwrap_or_else(|| "Elige una cuenta".into());
                ComboBox::from_id_salt("tx-account").selected_text(selected_account).show_ui(ui, |ui| {
                    for a in &self.accounts { if a.account.currency == self.tx_form.currency { ui.selectable_value(&mut self.tx_form.account_id, a.account.id.clone(), format!("{} · {}", a.account.name, a.account.currency)); } }
                });
                if self.tx_form.kind == TxKind::Transfer {
                    ui.label(RichText::new("Cuenta destino (misma moneda)").size(11.5).color(MUTED));
                    let selected_to = self.accounts.iter().find(|a| a.account.id == self.tx_form.to_account_id).map(|a| a.account.name.clone()).unwrap_or_else(|| "Elige destino".into());
                    ComboBox::from_id_salt("tx-to-account").selected_text(selected_to).show_ui(ui, |ui| {
                        for a in &self.accounts { if a.account.currency == self.tx_form.currency && a.account.id != self.tx_form.account_id { ui.selectable_value(&mut self.tx_form.to_account_id, a.account.id.clone(), &a.account.name); } }
                    });
                    if self.tx_form.to_account_id.is_empty() {
                        ui.label(RichText::new("Necesitas otra cuenta en esta moneda para transferir.").size(11.5).color(WARN));
                    }
                } else {
                    ui.label(RichText::new("Categoría").size(11.5).color(MUTED));
                    let wanted = self.tx_form.kind.as_str();
                    if self.tx_form.creating_category {
                        ui.horizontal(|ui| {
                            ui.add(TextEdit::singleline(&mut self.tx_form.new_category).hint_text("Ej. Mascotas").desired_width(270.0));
                            if primary_button(ui, "Crear y usar").clicked() { create_category = true; }
                            if text_button(ui, "Cancelar").clicked() {
                                self.tx_form.creating_category = false;
                                self.tx_form.new_category.clear();
                                self.tx_form.error = None;
                            }
                        });
                        ui.label(RichText::new("Se agregará a tus categorías y a la sincronización.").size(10.5).color(MUTED));
                    } else {
                        ui.horizontal(|ui| {
                            let selected_category = self.categories.iter().find(|c| c.id == self.tx_form.category_id).map(|c| c.name.clone()).unwrap_or_else(|| "Elige categoría".into());
                            ComboBox::from_id_salt("tx-category").selected_text(selected_category).show_ui(ui, |ui| {
                                for c in &self.categories { if c.kind == wanted { ui.selectable_value(&mut self.tx_form.category_id, c.id.clone(), &c.name); } }
                            });
                            if ui.button("＋ Otra categoría…").clicked() {
                                self.tx_form.creating_category = true;
                                self.tx_form.error = None;
                            }
                        });
                    }
                }
                ui.horizontal(|ui| {
                    ui.vertical(|ui| { ui.label(RichText::new("Fecha").size(11.5).color(MUTED)); ui.add(TextEdit::singleline(&mut self.tx_form.date).desired_width(150.0)); });
                    ui.vertical(|ui| { ui.label(RichText::new("Nota").size(11.5).color(MUTED)); ui.add(TextEdit::singleline(&mut self.tx_form.note).hint_text("Ej. Supermercado").desired_width(250.0)); });
                });
                if let Some(error) = &self.tx_form.error { ui.label(RichText::new(error).color(DANGER).size(12.0)); }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if primary_button(ui, "Guardar movimiento").clicked() { save = true; }
                    if secondary_button(ui, "Cancelar").clicked() { close = true; }
                });
            });
            if create_category {
                let name = self.tx_form.new_category.trim().to_string();
                let kind = self.tx_form.kind.as_str().to_string();
                match self.store.create_category(&name, &kind) {
                    Ok(category) => {
                        self.refresh();
                        self.tx_form.category_id = category.id.clone();
                        self.tx_form.new_category.clear();
                        self.tx_form.creating_category = false;
                        self.tx_form.error = None;
                        self.notify(format!("Categoría «{}» agregada", category.name), false);
                    }
                    Err(error) => self.tx_form.error = Some(error.to_string()),
                }
            }
            if save { self.submit_tx(); }
            if close { self.show_tx_form = false; }
        }
        if self.show_account_form {
            let mut save = false;
            let mut close = false;
            egui::Window::new("Nueva cuenta").collapsible(false).resizable(false).min_width(420.0).max_width(420.0).anchor(Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
                ui.label(RichText::new("Una cuenta es una bolsa de dinero: efectivo, banco, tarjeta o ahorros.").size(12.0).color(MUTED));
                ui.label("Nombre");
                ui.add(TextEdit::singleline(&mut self.account_form.name).hint_text("Ej. Cuenta principal").desired_width(ui.available_width()));
                ui.label("Tipo");
                ui.horizontal(|ui| {
                    for (key, label) in [("cash", "Efectivo"), ("bank", "Banco"), ("card", "Tarjeta"), ("savings", "Ahorros")] {
                        ui.selectable_value(&mut self.account_form.kind, key.to_string(), label);
                    }
                });
                ui.label("Moneda");
                ui.horizontal_wrapped(|ui| {
                    for code in COMMON_CURRENCIES {
                        if ui.selectable_label(!self.account_form.custom_currency && self.account_form.currency == code, code).clicked() {
                            self.account_form.custom_currency = false;
                            self.account_form.currency = code.to_string();
                            self.account_form.error = None;
                        }
                    }
                    if ui.selectable_label(self.account_form.custom_currency, "Otra moneda…").clicked() {
                        self.account_form.custom_currency = true;
                        self.account_form.currency.clear();
                        self.account_form.error = None;
                    }
                });
                if self.account_form.custom_currency {
                    ui.add(TextEdit::singleline(&mut self.account_form.currency).hint_text("Código ISO (Ej. BRL)").desired_width(220.0));
                }
                ui.label("Saldo inicial (opcional)");
                ui.add(TextEdit::singleline(&mut self.account_form.opening).hint_text("0.00").desired_width(ui.available_width()));
                if let Some(error) = &self.account_form.error { ui.label(RichText::new(error).color(DANGER).size(12.0)); }
                ui.add_space(5.0);
                ui.horizontal(|ui| {
                    if primary_button(ui, "Crear cuenta").clicked() { save = true; }
                    if secondary_button(ui, "Cancelar").clicked() { close = true; }
                });
            });
            if save { self.submit_account(); }
            if close { self.show_account_form = false; }
        }
        if self.show_budget_form {
            let mut save = false;
            let mut close = false;
            egui::Window::new("Nuevo presupuesto mensual").collapsible(false).resizable(false).min_width(400.0).max_width(400.0).anchor(Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
                ui.label(RichText::new(format!("Mes: {}", month_label(&self.month))).size(12.0).color(MUTED));
                ui.label("Categoría de gasto");
                let selected = self.categories.iter().find(|c| c.id == self.budget_form.category_id).map(|c| c.name.clone()).unwrap_or_else(|| "Elige".into());
                ComboBox::from_id_salt("budget-category").selected_text(selected).show_ui(ui, |ui| {
                    for c in &self.categories { if c.kind == "expense" { ui.selectable_value(&mut self.budget_form.category_id, c.id.clone(), &c.name); } }
                });
                ui.label("Límite");
                ui.add(TextEdit::singleline(&mut self.budget_form.limit).hint_text("Ej. 600.00").desired_width(ui.available_width()));
                ui.label("Moneda");
                ui.horizontal_wrapped(|ui| {
                    for code in COMMON_CURRENCIES {
                        if ui.selectable_label(!self.budget_form.custom_currency && self.budget_form.currency == code, code).clicked() {
                            self.budget_form.custom_currency = false;
                            self.budget_form.currency = code.to_string();
                            self.budget_form.error = None;
                        }
                    }
                    if ui.selectable_label(self.budget_form.custom_currency, "Otra moneda…").clicked() {
                        self.budget_form.custom_currency = true;
                        self.budget_form.currency.clear();
                        self.budget_form.error = None;
                    }
                });
                if self.budget_form.custom_currency {
                    ui.add(TextEdit::singleline(&mut self.budget_form.currency).hint_text("Código ISO (Ej. BRL)").desired_width(220.0));
                }
                if let Some(error) = &self.budget_form.error { ui.label(RichText::new(error).color(DANGER).size(12.0)); }
                ui.add_space(5.0);
                ui.horizontal(|ui| {
                    if primary_button(ui, "Guardar presupuesto").clicked() { save = true; }
                    if secondary_button(ui, "Cancelar").clicked() { close = true; }
                });
            });
            if save { self.submit_budget(); }
            if close { self.show_budget_form = false; }
        }
        if self.show_restore_backup {
            let mut restore = false;
            let mut close = false;
            egui::Window::new("Restaurar respaldo JSON")
                .collapsible(false)
                .resizable(false)
                .min_width(490.0)
                .max_width(490.0)
                .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label(RichText::new("Esto reemplaza tus cuentas, movimientos, categorías y presupuestos locales con el contenido del respaldo. Antes se guarda una copia de seguridad de los datos actuales. No cambia la configuración del hub.").size(12.5).color(MUTED));
                    ui.add_space(8.0);
                    ui.label("Archivo de respaldo (.json)");
                    ui.add(TextEdit::singleline(&mut self.restore_backup_path).hint_text("Ruta completa del archivo").desired_width(ui.available_width()));
                    if let Some(error) = &self.restore_backup_error {
                        ui.add_space(4.0);
                        ui.label(RichText::new(error).color(DANGER).size(12.0));
                    }
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.add(
                            Button::new(RichText::new("Restaurar y reemplazar").font(body_bold(13.5)).color(BG))
                                .fill(DANGER).stroke(Stroke::NONE).corner_radius(12).min_size(vec2(0.0, 40.0)),
                        ).clicked() {
                            restore = true;
                        }
                        if secondary_button(ui, "Cancelar").clicked() { close = true; }
                    });
                });
            if restore { self.restore_backup(); }
            if close { self.show_restore_backup = false; self.restore_backup_error = None; }
        }
    }
}

fn parse_hex(hex: &str) -> Color32 {
    let hex = hex.trim_start_matches('#');
    if hex.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (u8::from_str_radix(&hex[0..2], 16), u8::from_str_radix(&hex[2..4], 16), u8::from_str_radix(&hex[4..6], 16)) {
            return Color32::from_rgb(r, g, b);
        }
    }
    VIOLET
}

impl App for SolesApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        if self.start_minimized {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Minimized(true));
            self.start_minimized = false;
        }
        if self.hub.handle.is_some() && self.last_hub_refresh.elapsed() > Duration::from_millis(900) {
            self.refresh();
            self.last_hub_refresh = Instant::now();
            ui.ctx().request_repaint_after(Duration::from_millis(900));
        }
        egui::Panel::left("soles-sidebar").exact_size(238.0).resizable(false).frame(Frame::new().fill(SIDEBAR).inner_margin(Margin::symmetric(14, 16))).show(ui, |ui| self.draw_sidebar(ui));
        egui::CentralPanel::default().frame(Frame::new().fill(BG).inner_margin(Margin::symmetric(30, 22))).show(ui, |ui| {
            ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                ui.set_min_width((ui.available_width() - 6.0).max(300.0));
                match self.screen {
                    Screen::Inicio => self.draw_home(ui),
                    Screen::Movimientos => self.draw_movements(ui),
                    Screen::Plan => self.draw_plan(ui),
                    Screen::Ajustes => self.draw_settings(ui),
                }
                ui.add_space(20.0);
            });
        });
        let ctx = ui.ctx().clone();
        self.show_dialogs(&ctx);
        if let Some((message, is_error)) = &self.toast {
            egui::Area::new(egui::Id::unique("soles-toast")).anchor(Align2::RIGHT_BOTTOM, [-24.0, -22.0]).show(&ctx, |ui| {
                let (fill, border, text_color) = if *is_error {
                    (Color32::from_rgb(45, 25, 35), DANGER, DANGER)
                } else {
                    (Color32::from_rgb(24, 36, 38), ACCENT, INK)
                };
                Frame::new().fill(fill).stroke(Stroke::new(1.0, border)).corner_radius(14).shadow(egui::epaint::Shadow { offset: [0, 8], blur: 24, spread: 0, color: Color32::from_black_alpha(100) }).inner_margin(Margin::symmetric(16, 10)).show(ui, |ui| {
                    ui.set_max_width(480.0);
                    ui.label(RichText::new(message).font(body_semibold(12.5)).color(text_color));
                });
            });
        }
    }
}

fn main() -> eframe::Result {
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1260.0, 830.0])
        .with_min_inner_size([980.0, 680.0])
        .with_title("SOLES · Tu dinero, sin vueltas");
    if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../assets/soles_icon.png")) {
        viewport = viewport.with_icon(std::sync::Arc::new(icon));
    }
    let options = NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native("SOLES", options, Box::new(|cc| Ok(Box::new(SolesApp::new(cc)))))
}
