use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeId {
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "cute-pink")]
    CutePink,
    #[serde(rename = "crypto-larp")]
    CryptoLarp,
}

impl ThemeId {
    pub fn label(self) -> &'static str {
        match self {
            Self::Default => "Simple Default",
            Self::CutePink => "Cute Pink Lucu",
            Self::CryptoLarp => "Larper Crypto (Bybit)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TransactionType {
    Income,
    Expense,
    Calibration,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CashflowDirection {
    In,
    Out,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PeriodFilter {
    #[serde(rename = "TODAY")]
    Today,
    #[serde(rename = "7D")]
    Days7,
    #[serde(rename = "30D")]
    Days30,
    #[serde(rename = "ALL")]
    All,
}

impl PeriodFilter {
    pub fn label(self) -> &'static str {
        match self {
            Self::Today => "Hari ini",
            Self::Days7 => "7 hari",
            Self::Days30 => "30 hari",
            Self::All => "Semua",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CandleTimeframe {
    #[serde(rename = "1D")]
    Day1,
    #[serde(rename = "1W")]
    Week1,
    #[serde(rename = "1M")]
    Month1,
}

impl CandleTimeframe {
    pub fn label(self) -> &'static str {
        match self {
            Self::Day1 => "1D",
            Self::Week1 => "1W",
            Self::Month1 => "1M",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveTab {
    Dashboard,
    History,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalibrationMetadata {
    pub previous_balance: i64,
    pub actual_balance: i64,
    pub delta: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Transaction {
    pub id: String,
    #[serde(rename = "type")]
    pub tx_type: TransactionType,
    pub direction: CashflowDirection,
    pub amount: i64,
    pub category_id: String,
    pub note: String,
    pub timestamp: i64,
    pub created_at: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<CalibrationMetadata>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Category {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub icon_name: String,
    pub color_hex: String,
    pub sort_order: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub id: String,
    pub theme: ThemeId,
    pub include_calibration_in_stats: bool,
    pub default_period_filter: PeriodFilter,
    pub default_candle_timeframe: CandleTimeframe,
    pub updated_at: i64,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            id: "app_settings".to_owned(),
            theme: ThemeId::CryptoLarp,
            include_calibration_in_stats: false,
            default_period_filter: PeriodFilter::Days30,
            default_candle_timeframe: CandleTimeframe::Day1,
            updated_at: 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BalanceSummary {
    pub current_balance: i64,
    pub opening_balance: i64,
    pub period_income: i64,
    pub period_expense: i64,
    pub period_net: i64,
    pub period_pnl_percent: f64,
    pub period_calibration_net: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AreaPoint {
    pub time_sec: i64,
    pub value: i64,
    pub label_date: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OhlcCandle {
    pub time_sec: i64,
    pub open: i64,
    pub high: i64,
    pub low: i64,
    pub close: i64,
    pub tx_count: usize,
    pub volume: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupPayload {
    pub app: String,
    pub version: u32,
    pub exported_at: String,
    pub settings: AppSettings,
    pub categories: Vec<Category>,
    pub transactions: Vec<Transaction>,
}

pub struct ThemeCopy {
    pub app_title: &'static str,
    pub app_subtitle: &'static str,
    pub balance_label: &'static str,
    pub net_flow_label: &'static str,
    pub income_stat_label: &'static str,
    pub expense_stat_label: &'static str,
    pub btn_add_income: &'static str,
    pub btn_add_expense: &'static str,
    pub btn_calibrate: &'static str,
    pub chart_title: &'static str,
    pub history_title: &'static str,
    pub calibration_badge: &'static str,
    pub empty_history_text: &'static str,
    pub tab_dashboard: &'static str,
    pub tab_history: &'static str,
    pub tab_settings: &'static str,
}

pub fn theme_copy(theme: ThemeId) -> ThemeCopy {
    match theme {
        ThemeId::Default => ThemeCopy {
            app_title: "Defisit Harian",
            app_subtitle: "Catatan Keuangan Pribadi",
            balance_label: "Total Saldo Saat Ini",
            net_flow_label: "Net Cashflow",
            income_stat_label: "Total Pemasukan (+)",
            expense_stat_label: "Total Pengeluaran (-)",
            btn_add_income: "+ Pemasukan",
            btn_add_expense: "- Pengeluaran",
            btn_calibrate: "Kalibrasi Saldo",
            chart_title: "Tren Saldo",
            history_title: "Riwayat Transaksi",
            calibration_badge: "KALIBRASI",
            empty_history_text: "Belum ada transaksi tercatat.",
            tab_dashboard: "Ringkasan",
            tab_history: "Riwayat",
            tab_settings: "Pengaturan",
        },
        ThemeId::CutePink => ThemeCopy {
            app_title: "Dompet Imutku",
            app_subtitle: "Tabungan & Jajan Harian",
            balance_label: "Isi Celengan Sekarang",
            net_flow_label: "Sisa Uang Jajan",
            income_stat_label: "Uang Masuk (+)",
            expense_stat_label: "Uang Jajan (-)",
            btn_add_income: "+ Tambah Tabungan",
            btn_add_expense: "- Catat Jajan",
            btn_calibrate: "Cocokkan Celengan",
            chart_title: "Tren Tabunganku",
            history_title: "Catatan Jajanku",
            calibration_badge: "KOREKSI",
            empty_history_text: "Masih kosong nih, yuk mulai catat!",
            tab_dashboard: "Beranda",
            tab_history: "Catatan",
            tab_settings: "Tema & Data",
        },
        ThemeId::CryptoLarp => ThemeCopy {
            app_title: "IDR/USDT Perp",
            app_subtitle: "Personal finance terminal · SIM",
            balance_label: "TOTAL EQUITY (IDR)",
            net_flow_label: "TODAY'S PNL",
            income_stat_label: "DEPOSIT / LONG",
            expense_stat_label: "WITHDRAW / SHORT",
            btn_add_income: "Long · Deposit",
            btn_add_expense: "Short · Withdraw",
            btn_calibrate: "Rebalance",
            chart_title: "IDR / EQUITY · OHLC",
            history_title: "Order & Trade History",
            calibration_badge: "REBALANCE",
            empty_history_text: "No active orders or trade history.",
            tab_dashboard: "Trade",
            tab_history: "Orders",
            tab_settings: "Terminal",
        },
    }
}

pub fn default_categories() -> Vec<Category> {
    vec![
        cat("cat_salary", "Gaji / Upah", "income", "Wallet", "#10B981", 1),
        cat("cat_bonus", "Bonus & THR", "income", "Gift", "#34D399", 2),
        cat("cat_profit", "Bisnis / Profit", "income", "TrendingUp", "#059669", 3),
        cat("cat_income_other", "Pemasukan Lain", "income", "CirclePlus", "#6EE7B7", 4),
        cat("cat_food", "Makan & Minum", "expense", "Utensils", "#F97316", 5),
        cat("cat_transport", "Transportasi", "expense", "Car", "#3B82F6", 6),
        cat("cat_shopping", "Belanja", "expense", "ShoppingBag", "#EC4899", 7),
        cat("cat_bills", "Tagihan & Kuota", "expense", "Zap", "#EAB308", 8),
        cat("cat_entertainment", "Hiburan & Hobi", "expense", "Gamepad2", "#8B5CF6", 9),
        cat("cat_expense_other", "Pengeluaran Lain", "expense", "CircleMinus", "#64748B", 10),
        cat("cat_calibration", "Kalibrasi", "system", "SlidersHorizontal", "#F7A600", 99),
    ]
}

fn cat(
    id: &str,
    name: &str,
    kind: &str,
    icon_name: &str,
    color_hex: &str,
    sort_order: u32,
) -> Category {
    Category {
        id: id.to_owned(),
        name: name.to_owned(),
        kind: kind.to_owned(),
        icon_name: icon_name.to_owned(),
        color_hex: color_hex.to_owned(),
        sort_order,
    }
}

pub fn find_category<'a>(id: &str, categories: &'a [Category]) -> Option<&'a Category> {
    categories
        .iter()
        .find(|c| c.id == id)
        .or_else(|| categories.iter().find(|c| c.id == "cat_calibration"))
        .or_else(|| categories.first())
}
