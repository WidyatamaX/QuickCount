use crate::chart_ui::draw_chart;
use crate::modal::{ConfirmResult, TxModalResult};
use crate::widgets::{
    alpha, bold, category_color, draw_icon, hex, icon_button, label, mix, mono, paint_button, palette,
    pill, prop, signed_compact, stat_cell, switch, DraftTx, Icon, ModalKind, Palette, TxFilter,
};
use crate::backup::{make_backup_payload, parse_and_validate_backup_json};
use crate::charts::{build_balance_area_series, build_ohlc_candles};
use crate::finance::{
    calculate_balance_summary, create_calibration_transaction, sort_transactions_newest_first, MAX_IDR_AMOUNT,
};
use crate::format::{
    format_compact_axis, format_date_iso_wib, format_date_short, format_datetime_input_wib, format_idr,
    format_long_date_id, format_pnl_percent, format_signed_idr, format_time_hm_wib, now_unix_ms,
    parse_datetime_input_wib,
};
use crate::storage::{default_db_path, load_db, save_db, LocalDb};
use crate::types::{
    default_categories, find_category, theme_copy, ActiveTab, BackupPayload, BalanceSummary, CandleTimeframe,
    CashflowDirection, Category, PeriodFilter, ThemeCopy, ThemeId, Transaction, TransactionType,
};
use eframe::egui::{
    self, pos2, vec2, Align, Align2, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId,
    Frame, Id, Layout, Margin, Order, Rect, RichText, Sense, Stroke, StrokeKind, Ui,
};
use std::path::PathBuf;

pub fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let proportional_defaults = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let mut bold_list = proportional_defaults;

    // Use system fonts when present; egui defaults stay as fallback.
    let candidates: &[(&str, &[&str])] = &[
        (
            "ui",
            &[
                "C:\\Windows\\Fonts\\segoeui.ttf",
                "C:\\Windows\\Fonts\\arial.ttf",
                "/system/fonts/Roboto-Regular.ttf",
                "/system/fonts/RobotoCondensed-Regular.ttf",
            ],
        ),
        (
            "ui-bold",
            &[
                "C:\\Windows\\Fonts\\segoeuib.ttf",
                "C:\\Windows\\Fonts\\seguisb.ttf",
                "C:\\Windows\\Fonts\\arialbd.ttf",
                "/system/fonts/Roboto-Bold.ttf",
                "/system/fonts/RobotoCondensed-Bold.ttf",
            ],
        ),
        (
            "mono",
            &[
                "C:\\Windows\\Fonts\\consola.ttf",
                "C:\\Windows\\Fonts\\lucon.ttf",
                "/system/fonts/DroidSansMono.ttf",
                "/system/fonts/RobotoMono-Regular.ttf",
            ],
        ),
    ];
    for (name, paths) in candidates {
        if let Some(bytes) = paths.iter().find_map(|p| std::fs::read(p).ok()) {
            fonts
                .font_data
                .insert((*name).to_owned(), std::sync::Arc::new(FontData::from_owned(bytes)));
        }
    }
    if fonts.font_data.contains_key("ui") {
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "ui".to_owned());
    }
    if fonts.font_data.contains_key("ui-bold") {
        bold_list.insert(0, "ui-bold".to_owned());
    }
    fonts.families.insert(FontFamily::Name("bold".into()), bold_list);
    if fonts.font_data.contains_key("mono") {
        fonts
            .families
            .entry(FontFamily::Monospace)
            .or_default()
            .insert(0, "mono".to_owned());
    }
    ctx.set_fonts(fonts);
}

enum RowAction {
    Edit(String),
    Delete(String),
}

pub struct QuickCountApp {
    db: LocalDb,
    db_path: PathBuf,
    tab: ActiveTab,
    period: PeriodFilter,
    candle_tf: CandleTimeframe,
    search: String,
    history_filter: TxFilter,
    draft: Option<DraftTx>,
    delete_target: Option<String>,
    pending_restore: Option<(PathBuf, BackupPayload)>,
    backup_path: String,
    status: Option<(String, bool)>,
    last_export_ms: Option<i64>,
    chart_zoom: f32,
    chart_pan: f32,
    show_ma7: bool,
    show_ma25: bool,
    show_ma99: bool,
    show_vol: bool,
}

impl QuickCountApp {
    pub fn new() -> Self {
        let db_path = default_db_path();
        let mut db = load_db(&db_path).unwrap_or_default();
        if db.categories.is_empty() {
            db.categories = default_categories();
        }
        sort_transactions_newest_first(&mut db.transactions);
        let period = db.settings.default_period_filter;
        let candle_tf = db.settings.default_candle_timeframe;
        Self {
            db,
            db_path,
            tab: ActiveTab::Dashboard,
            period,
            candle_tf,
            search: String::new(),
            history_filter: TxFilter::All,
            draft: None,
            delete_target: None,
            pending_restore: None,
            backup_path: default_export_path(),
            status: None,
            last_export_ms: None,
            chart_zoom: 1.0,
            chart_pan: 0.0,
            show_ma7: true,
            show_ma25: true,
            show_ma99: true,
            show_vol: true,
        }
    }

    fn theme(&self) -> ThemeId {
        self.db.settings.theme
    }

    fn copy(&self) -> ThemeCopy {
        theme_copy(self.theme())
    }

    fn save(&mut self) {
        if let Err(err) = save_db(&self.db_path, &self.db) {
            self.status = Some((err, true));
        }
    }

    fn set_theme(&mut self, theme: ThemeId) {
        self.db.settings.theme = theme;
        self.db.settings.updated_at = now_unix_ms();
        self.chart_zoom = 1.0;
        self.chart_pan = 0.0;
        self.save();
    }

    fn summary(&self) -> BalanceSummary {
        calculate_balance_summary(
            &self.db.transactions,
            self.period,
            self.db.settings.include_calibration_in_stats,
            now_unix_ms(),
        )
    }

    fn open_add(&mut self, kind: ModalKind) {
        let now = now_unix_ms();
        let (cat_id, note) = match kind {
            ModalKind::Income => (default_income_cat(&self.db.categories).to_owned(), String::new()),
            ModalKind::Expense => (default_expense_cat(&self.db.categories).to_owned(), String::new()),
            ModalKind::Calibrate => ("cat_calibration".to_owned(), "Kalibrasi".to_owned()),
        };
        self.draft = Some(DraftTx {
            kind,
            amount_text: String::new(),
            category_id: cat_id,
            note,
            when_text: format_datetime_input_wib(now),
            editing_id: None,
            error: None,
        });
    }

    fn open_edit(&mut self, tx: &Transaction) {
        let kind = match tx.tx_type {
            TransactionType::Income => ModalKind::Income,
            TransactionType::Expense => ModalKind::Expense,
            TransactionType::Calibration => ModalKind::Calibrate,
        };
        self.draft = Some(DraftTx {
            kind,
            amount_text: tx.amount.to_string(),
            category_id: tx.category_id.clone(),
            note: tx.note.clone(),
            when_text: format_datetime_input_wib(tx.timestamp),
            editing_id: Some(tx.id.clone()),
            error: None,
        });
    }

    fn set_draft_error(&mut self, msg: &str) {
        if let Some(d) = self.draft.as_mut() {
            d.error = Some(msg.to_owned());
        }
    }

    fn upsert_tx(&mut self) {
        let Some(draft) = self.draft.clone() else { return };
        let when = match parse_datetime_input_wib(&draft.when_text) {
            Some(v) => v,
            None => {
                self.set_draft_error("Format waktu harus YYYY-MM-DD HH:MM (WIB).");
                return;
            }
        };

        match draft.kind {
            ModalKind::Calibrate => {
                if let Some(edit_id) = draft.editing_id.clone() {
                    if let Some(slot) = self.db.transactions.iter_mut().find(|t| t.id == edit_id) {
                        slot.note = if draft.note.trim().is_empty() {
                            "Kalibrasi".to_owned()
                        } else {
                            draft.note.trim().to_owned()
                        };
                    }
                    self.finish_mutation("Catatan kalibrasi diperbarui.");
                    return;
                }
                let actual: i64 = match draft.amount_text.trim().parse() {
                    Ok(v) if (0..=MAX_IDR_AMOUNT).contains(&v) => v,
                    _ => {
                        self.set_draft_error("Saldo asli harus 0 sampai 999.999.999.999.");
                        return;
                    }
                };
                let current = self.summary().current_balance;
                match create_calibration_transaction(actual, current, when) {
                    Ok(Some(mut tx)) => {
                        tx.note = if draft.note.trim().is_empty() {
                            "Kalibrasi".to_owned()
                        } else {
                            draft.note.trim().to_owned()
                        };
                        self.db.transactions.push(tx);
                        self.finish_mutation("Kalibrasi saldo tersimpan.");
                    }
                    Ok(None) => self.set_draft_error("Saldo sudah sesuai (selisih Rp 0)."),
                    Err(err) => self.set_draft_error(&err),
                }
            }
            ModalKind::Income | ModalKind::Expense => {
                let amount: i64 = match draft.amount_text.trim().parse() {
                    Ok(v) if v > 0 && v <= MAX_IDR_AMOUNT => v,
                    _ => {
                        self.set_draft_error("Nominal harus bilangan bulat Rupiah (1..999.999.999.999).");
                        return;
                    }
                };
                let (tx_type, direction) = if draft.kind == ModalKind::Income {
                    (TransactionType::Income, CashflowDirection::In)
                } else {
                    (TransactionType::Expense, CashflowDirection::Out)
                };
                let now = now_unix_ms();
                if let Some(edit_id) = draft.editing_id.clone() {
                    if let Some(slot) = self.db.transactions.iter_mut().find(|t| t.id == edit_id) {
                        slot.tx_type = tx_type;
                        slot.direction = direction;
                        slot.amount = amount;
                        slot.category_id = draft.category_id.clone();
                        slot.note = draft.note.trim().to_owned();
                        slot.timestamp = when;
                        slot.metadata = None;
                    }
                    self.finish_mutation("Transaksi diperbarui.");
                } else {
                    self.db.transactions.push(Transaction {
                        id: format!("tx_{now}_{}", now % 100_000),
                        tx_type,
                        direction,
                        amount,
                        category_id: draft.category_id.clone(),
                        note: draft.note.trim().to_owned(),
                        timestamp: when,
                        created_at: now,
                        metadata: None,
                    });
                    self.finish_mutation("Transaksi disimpan.");
                }
            }
        }
    }

    fn finish_mutation(&mut self, msg: &str) {
        self.draft = None;
        sort_transactions_newest_first(&mut self.db.transactions);
        self.db.settings.updated_at = now_unix_ms();
        self.save();
        self.status = Some((msg.to_owned(), false));
    }

    fn confirm_delete(&mut self) {
        if let Some(id) = self.delete_target.take() {
            self.db.transactions.retain(|t| t.id != id);
            self.finish_mutation("Transaksi dihapus.");
        }
    }

    fn do_export(&mut self) {
        let path = PathBuf::from(self.backup_path.trim());
        let payload = make_backup_payload(
            self.db.settings.clone(),
            self.db.categories.clone(),
            self.db.transactions.clone(),
        );
        match serde_json::to_string_pretty(&payload) {
            Ok(json) => {
                if let Some(parent) = path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                match std::fs::write(&path, json) {
                    Ok(()) => {
                        self.last_export_ms = Some(now_unix_ms());
                        self.status = Some((format!("Backup diekspor ke {}", path.display()), false));
                    }
                    Err(err) => self.status = Some((format!("Gagal ekspor: {err}"), true)),
                }
            }
            Err(err) => self.status = Some((format!("Gagal serialisasi backup: {err}"), true)),
        }
    }

    fn stage_import(&mut self) {
        let path = PathBuf::from(self.backup_path.trim());
        match std::fs::read_to_string(&path) {
            Ok(text) => match parse_and_validate_backup_json(&text) {
                Ok(payload) => self.pending_restore = Some((path, payload)),
                Err(err) => self.status = Some((err, true)),
            },
            Err(err) => self.status = Some((format!("Gagal membaca file: {err}"), true)),
        }
    }

    fn apply_restore(&mut self, payload: BackupPayload, path: PathBuf) {
        self.db.settings = payload.settings;
        self.db.categories = if payload.categories.is_empty() {
            default_categories()
        } else {
            payload.categories
        };
        self.db.transactions = payload.transactions;
        sort_transactions_newest_first(&mut self.db.transactions);
        self.period = self.db.settings.default_period_filter;
        self.candle_tf = self.db.settings.default_candle_timeframe;
        self.chart_zoom = 1.0;
        self.chart_pan = 0.0;
        self.save();
        self.status = Some((format!("Restore berhasil dari {}", path.display()), false));
    }

    fn apply_style(&self, ctx: &egui::Context, p: &Palette) {
        let mut v = if p.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
        v.panel_fill = p.bg;
        v.window_fill = p.surface;
        v.extreme_bg_color = p.elevated;
        v.faint_bg_color = p.elevated;
        v.override_text_color = Some(p.ink);
        v.hyperlink_color = p.accent;
        v.selection.bg_fill = alpha(p.accent, 90);
        v.selection.stroke = Stroke::new(1.0_f32, p.ink);
        v.widgets.noninteractive.bg_fill = p.surface;
        v.widgets.noninteractive.weak_bg_fill = p.surface;
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border);
        v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.ink);
        v.widgets.inactive.bg_fill = p.elevated;
        v.widgets.inactive.weak_bg_fill = p.elevated;
        v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border);
        v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.ink);
        v.widgets.inactive.corner_radius = CornerRadius::same(p.radius_btn.min(10));
        v.widgets.hovered.bg_fill = mix(p.elevated, p.ink, 0.08);
        v.widgets.hovered.weak_bg_fill = mix(p.elevated, p.ink, 0.08);
        v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.accent);
        v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.ink);
        v.widgets.hovered.corner_radius = CornerRadius::same(p.radius_btn.min(10));
        v.widgets.active.bg_fill = mix(p.elevated, p.ink, 0.14);
        v.widgets.active.weak_bg_fill = mix(p.elevated, p.ink, 0.14);
        v.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.accent);
        v.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.ink);
        v.widgets.active.corner_radius = CornerRadius::same(p.radius_btn.min(10));
        v.widgets.open = v.widgets.active.clone();
        ctx.style_mut(|s| {
            s.visuals = v;
            s.spacing.item_spacing = vec2(8.0, 6.0);
            s.spacing.button_padding = vec2(8.0, 4.0);
        });
    }

    fn bottom_panel(&mut self, ctx: &egui::Context, p: &Palette) {
        let copy = self.copy();
        let mut action: Option<ModalKind> = None;
        let mut goto: Option<ActiveTab> = None;
        egui::TopBottomPanel::bottom("qc_bottom")
            .frame(
                Frame::new()
                    .fill(p.surface)
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .inner_margin(Margin::symmetric(12, 8)),
            )
            .show(ctx, |ui| {
                let full_w = ui.available_width();
                let cw = full_w.min(560.0);
                ui.horizontal(|ui| {
                    ui.add_space(((full_w - cw) * 0.5).max(0.0));
                    ui.vertical(|ui| {
                        ui.set_width(cw);
                        if self.tab == ActiveTab::Dashboard {
                            let gap = 8.0;
                            let bw = (cw - gap * 2.0) / 3.0;
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = gap;
                                let specs = [
                                    (copy.btn_add_income, p.positive, Color32::WHITE, ModalKind::Income),
                                    (copy.btn_add_expense, p.negative, Color32::WHITE, ModalKind::Expense),
                                    (
                                        copy.btn_calibrate,
                                        p.elevated,
                                        if p.dark { p.accent } else { p.ink },
                                        ModalKind::Calibrate,
                                    ),
                                ];
                                for (text, fill, fg, kind) in specs {
                                    if paint_button(ui, vec2(bw, 40.0), text, fill, fg, p.radius_btn, 11.5, true)
                                        .clicked()
                                    {
                                        action = Some(kind);
                                    }
                                }
                            });
                            ui.add_space(6.0);
                        }
                        let gap = 8.0;
                        let bw = (cw - gap * 2.0) / 3.0;
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = gap;
                            let tabs = [
                                (ActiveTab::Dashboard, Icon::Home, copy.tab_dashboard),
                                (ActiveTab::History, Icon::List, copy.tab_history),
                                (ActiveTab::Settings, Icon::Gear, copy.tab_settings),
                            ];
                            for (tab, icon, text) in tabs {
                                let selected = self.tab == tab;
                                let (rect, resp) = ui.allocate_exact_size(vec2(bw, 46.0), Sense::click());
                                if selected {
                                    ui.painter().rect_filled(
                                        rect,
                                        CornerRadius::same(p.radius_btn.min(10)),
                                        alpha(p.accent, 32),
                                    );
                                }
                                let col = if selected { p.accent } else { p.muted };
                                draw_icon(ui.painter(), pos2(rect.center().x, rect.top() + 15.0), 15.0, icon, col);
                                ui.painter().text(
                                    pos2(rect.center().x, rect.bottom() - 11.0),
                                    Align2::CENTER_CENTER,
                                    text,
                                    FontId::new(10.5, if selected { bold() } else { prop() }),
                                    col,
                                );
                                if resp.clicked() {
                                    goto = Some(tab);
                                }
                            }
                        });
                    });
                });
            });
        if let Some(kind) = action {
            self.open_add(kind);
        }
        if let Some(tab) = goto {
            self.tab = tab;
        }
    }

    fn dashboard_ui(&mut self, ui: &mut Ui, p: &Palette) {
        let copy = self.copy();
        let theme = self.theme();
        let crypto = theme == ThemeId::CryptoLarp;
        let now = now_unix_ms();
        let summary = calculate_balance_summary(
            &self.db.transactions,
            self.period,
            self.db.settings.include_calibration_in_stats,
            now,
        );
        let candles = build_ohlc_candles(&self.db.transactions, self.candle_tf, now);
        let area = build_balance_area_series(&self.db.transactions, self.period, now);
        let has_tx = !self.db.transactions.is_empty();
        let last_candle = candles.last().copied();
        let pnl_positive = summary.period_pnl_percent >= 0.0;
        let pnl_color = if pnl_positive { p.positive } else { p.negative };
        let mut goto: Option<ActiveTab> = None;
        let mut new_period: Option<PeriodFilter> = None;
        let mut new_tf: Option<CandleTimeframe> = None;
        let mut reset_chart = false;

        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                label(ui, copy.app_title, if crypto { 16.0 } else { 18.0 }, p.ink, bold());
                label(ui, copy.app_subtitle, 10.5, p.muted, prop());
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(66.0, 22.0), Sense::hover());
                ui.painter().rect(
                    rect,
                    CornerRadius::same(11),
                    alpha(p.positive, 24),
                    Stroke::new(1.0_f32, alpha(p.positive, 80)),
                    StrokeKind::Inside,
                );
                ui.painter().circle_filled(pos2(rect.left() + 11.0, rect.center().y), 3.0, p.positive);
                ui.painter().text(
                    pos2(rect.left() + 19.0, rect.center().y),
                    Align2::LEFT_CENTER,
                    if crypto { "SIM" } else { "OFFLINE" },
                    FontId::new(9.0, mono()),
                    p.positive,
                );
            });
        });

        if crypto {
            Frame::new()
                .fill(p.surface)
                .stroke(Stroke::new(1.0_f32, p.border))
                .corner_radius(CornerRadius::same(p.radius_card))
                .inner_margin(Margin::symmetric(10, 8))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        label(ui, "IDR/USDT", 15.0, p.ink, bold());
                        let (badge, _) = ui.allocate_exact_size(vec2(38.0, 18.0), Sense::hover());
                        ui.painter().rect_filled(badge, CornerRadius::same(2), p.elevated);
                        ui.painter().text(badge.center(), Align2::CENTER_CENTER, "PERP", FontId::new(9.0, mono()), p.muted);
                        let (pnl, _) = ui.allocate_exact_size(vec2(70.0, 20.0), Sense::hover());
                        ui.painter().rect_filled(pnl, CornerRadius::same(2), alpha(pnl_color, 28));
                        ui.painter().text(
                            pnl.center(),
                            Align2::CENTER_CENTER,
                            format_pnl_percent(summary.period_pnl_percent),
                            FontId::new(10.5, mono()),
                            pnl_color,
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            label(ui, "24H", 9.5, p.muted, mono());
                        });
                    });
                });

            ui.horizontal(|ui| {
                let tabs = [
                    (ActiveTab::Dashboard, copy.tab_dashboard),
                    (ActiveTab::History, copy.tab_history),
                    (ActiveTab::Settings, copy.tab_settings),
                ];
                for (tab, text) in tabs {
                    let selected = self.tab == tab;
                    let font = FontId::new(12.0, if selected { bold() } else { prop() });
                    let galley = ui.painter().layout_no_wrap(text.to_owned(), font.clone(), p.ink);
                    let w = galley.size().x + 18.0;
                    let (rect, resp) = ui.allocate_exact_size(vec2(w, 30.0), Sense::click());
                    let col = if selected { p.accent } else { p.muted };
                    ui.painter().text(rect.center(), Align2::CENTER_CENTER, text, font, col);
                    if selected {
                        ui.painter().rect_filled(
                            Rect::from_min_size(pos2(rect.left() + 8.0, rect.bottom() - 2.0), vec2(rect.width() - 16.0, 2.0)),
                            CornerRadius::same(1),
                            p.accent,
                        );
                    }
                    if resp.clicked() {
                        goto = Some(tab);
                    }
                }
            });

            Frame::new()
                .fill(p.surface)
                .stroke(Stroke::new(1.0_f32, p.border))
                .corner_radius(CornerRadius::same(p.radius_card))
                .inner_margin(Margin::same(12))
                .show(ui, |ui| {
                    let total = ui.available_width();
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.set_width((total - 136.0).max(140.0));
                            label(ui, copy.balance_label, 9.5, p.muted, prop());
                            ui.add_space(1.0);
                            ui.add(
                                egui::Label::new(
                                    RichText::new(format_idr(summary.current_balance, true))
                                        .font(FontId::new(30.0, mono()))
                                        .color(pnl_color),
                                )
                                .truncate(),
                            );
                            ui.add_space(2.0);
                            let net_col = if summary.period_net >= 0 { p.positive } else { p.negative };
                            let (r, _) = ui.allocate_exact_size(vec2(150.0, 22.0), Sense::hover());
                            ui.painter().rect_filled(r, CornerRadius::same(2), alpha(net_col, 26));
                            ui.painter().text(
                                pos2(r.left() + 8.0, r.center().y),
                                Align2::LEFT_CENTER,
                                copy.net_flow_label,
                                FontId::new(8.5, prop()),
                                p.muted,
                            );
                            ui.painter().text(
                                pos2(r.right() - 8.0, r.center().y),
                                Align2::RIGHT_CENTER,
                                signed_compact(summary.period_net),
                                FontId::new(10.0, mono()),
                                net_col,
                            );
                        });
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.set_width(132.0);
                            let high = last_candle.map(|c| c.high).unwrap_or(0);
                            let low = last_candle.map(|c| c.low).unwrap_or(0);
                            let turnover: i64 = candles.iter().map(|c| c.volume).sum();
                            crate::widgets::meta_pair(ui, "HIGH", &format_idr(high, false), p.ink, p);
                            crate::widgets::meta_pair(ui, "LOW", &format_idr(low, false), p.ink, p);
                            crate::widgets::meta_pair(ui, "MARK", &format_idr(summary.current_balance, false), p.ink, p);
                            crate::widgets::meta_pair(ui, "TURNOVER", &format_compact_axis(turnover), p.muted, p);
                        });
                    });
                });

            Frame::new()
                .fill(p.surface)
                .stroke(Stroke::new(1.0_f32, p.border))
                .corner_radius(CornerRadius::same(p.radius_card))
                .inner_margin(Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    let total = ui.available_width();
                    let w = (total - 16.0) / 3.0;
                    ui.horizontal(|ui| {
                        stat_cell(ui, w, copy.income_stat_label, &format_idr(summary.period_income, false), p.positive, p, 12.0);
                        stat_cell(ui, w, copy.expense_stat_label, &format_idr(summary.period_expense, false), p.negative, p, 12.0);
                        stat_cell(
                            ui,
                            w,
                            copy.net_flow_label,
                            &signed_compact(summary.period_net),
                            if summary.period_net >= 0 { p.positive } else { p.negative },
                            p,
                            12.0,
                        );
                    });
                });

            ui.horizontal(|ui| {
                label(ui, "Time", 10.5, p.muted, prop());
                for tf in [CandleTimeframe::Day1, CandleTimeframe::Week1, CandleTimeframe::Month1] {
                    if pill(ui, tf.label(), self.candle_tf == tf, p, p.radius_btn, 26.0, 11.0).clicked() {
                        new_tf = Some(tf);
                    }
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if paint_button(ui, vec2(58.0, 24.0), "Reset", p.elevated, p.muted, p.radius_btn.min(10), 10.0, true)
                        .clicked()
                    {
                        reset_chart = true;
                    }
                });
            });
        } else {
            Frame::new()
                .fill(p.surface)
                .stroke(Stroke::new(1.0_f32, p.border))
                .corner_radius(CornerRadius::same(p.radius_card))
                .inner_margin(Margin::same(14))
                .show(ui, |ui| {
                    label(ui, copy.balance_label, 11.5, p.muted, prop());
                    ui.add_space(1.0);
                    ui.add(
                        egui::Label::new(
                            RichText::new(format_idr(summary.current_balance, true))
                                .font(FontId::new(30.0, bold()))
                                .color(p.ink),
                        )
                        .truncate(),
                    );
                    ui.add_space(4.0);
                    let (r, _) = ui.allocate_exact_size(vec2(150.0, 24.0), Sense::hover());
                    ui.painter().rect_filled(r, CornerRadius::same(12), alpha(pnl_color, 26));
                    ui.painter().text(
                        pos2(r.left() + 10.0, r.center().y),
                        Align2::LEFT_CENTER,
                        copy.net_flow_label,
                        FontId::new(9.0, prop()),
                        p.muted,
                    );
                    ui.painter().text(
                        pos2(r.right() - 10.0, r.center().y),
                        Align2::RIGHT_CENTER,
                        signed_compact(summary.period_net),
                        FontId::new(10.0, mono()),
                        pnl_color,
                    );
                    ui.add_space(10.0);
                    let total = ui.available_width();
                    let w = (total - 8.0) / 2.0;
                    ui.horizontal(|ui| {
                        stat_card(ui, w, copy.income_stat_label, &format_idr(summary.period_income, false), p.positive, p);
                        stat_card(ui, w, copy.expense_stat_label, &format_idr(summary.period_expense, false), p.negative, p);
                    });
                });
            ui.horizontal_wrapped(|ui| {
                for f in [PeriodFilter::Today, PeriodFilter::Days7, PeriodFilter::Days30, PeriodFilter::All] {
                    if pill(ui, f.label(), self.period == f, p, p.radius_btn, 28.0, 11.0).clicked() {
                        new_period = Some(f);
                    }
                }
            });
        }

        let ma_colors = match theme {
            ThemeId::CryptoLarp => (hex("#F7A600"), hex("#E879F9"), hex("#8B5CF6")),
            ThemeId::Default => (hex("#2563EB"), hex("#0EA5E9"), hex("#8B5CF6")),
            ThemeId::CutePink => (hex("#FF69B4"), hex("#C084FC"), hex("#60A5FA")),
        };

        Frame::new()
            .fill(p.surface)
            .stroke(Stroke::new(1.0_f32, p.border))
            .corner_radius(CornerRadius::same(p.radius_card))
            .inner_margin(Margin::same(12))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    label(ui, copy.chart_title, 12.5, p.ink, bold());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let info = if crypto {
                            format!("{} · {}", self.candle_tf.label(), format_compact_axis(summary.current_balance))
                        } else {
                            format!(
                                "{} · {}",
                                self.period.label(),
                                format_compact_axis(area.last().map(|a| a.value).unwrap_or(0))
                            )
                        };
                        label(ui, info, 9.5, p.muted, mono());
                    });
                });
                if has_tx {
                    draw_chart(
                        ui,
                        p,
                        crypto,
                        &area,
                        &candles,
                        &mut self.chart_zoom,
                        &mut self.chart_pan,
                        (self.show_ma7, self.show_ma25, self.show_ma99, self.show_vol),
                        ma_colors,
                    );
                    ui.add_space(2.0);
                    if crypto {
                        ui.horizontal_wrapped(|ui| {
                            if pill(ui, "MA7", self.show_ma7, p, p.radius_btn, 24.0, 10.0).clicked() {
                                self.show_ma7 = !self.show_ma7;
                            }
                            if pill(ui, "MA25", self.show_ma25, p, p.radius_btn, 24.0, 10.0).clicked() {
                                self.show_ma25 = !self.show_ma25;
                            }
                            if pill(ui, "MA99", self.show_ma99, p, p.radius_btn, 24.0, 10.0).clicked() {
                                self.show_ma99 = !self.show_ma99;
                            }
                            if pill(ui, "VOL", self.show_vol, p, p.radius_btn, 24.0, 10.0).clicked() {
                                self.show_vol = !self.show_vol;
                            }
                        });
                        label(ui, "Scroll = zoom · drag = pan · double-click = reset", 9.0, p.muted, prop());
                    } else {
                        label(ui, "Area saldo harian · scroll zoom · drag pan · double-click reset", 9.5, p.muted, prop());
                    }
                } else {
                    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 168.0), Sense::hover());
                    let painter = ui.painter();
                    painter.circle_stroke(rect.center() - vec2(0.0, 18.0), 18.0, Stroke::new(1.4_f32, p.border));
                    painter.text(
                        rect.center() - vec2(0.0, 18.0),
                        Align2::CENTER_CENTER,
                        "+",
                        FontId::new(22.0, bold()),
                        p.muted,
                    );
                    painter.text(
                        rect.center() + vec2(0.0, 8.0),
                        Align2::CENTER_CENTER,
                        "Belum ada transaksi",
                        FontId::new(12.5, bold()),
                        p.ink,
                    );
                    painter.text(
                        rect.center() + vec2(0.0, 26.0),
                        Align2::CENTER_CENTER,
                        format!("Tekan {} untuk mulai mencatat", copy.btn_add_income),
                        FontId::new(10.0, prop()),
                        p.muted,
                    );
                }
            });

        ui.horizontal(|ui| {
            let recent_title = match theme {
                ThemeId::CryptoLarp => "Recent Fills",
                ThemeId::CutePink => "Jajan Terakhir",
                ThemeId::Default => "Transaksi Terbaru",
            };
            label(ui, recent_title, 13.0, p.ink, bold());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if pill(ui, "Lihat Semua", false, p, p.radius_btn, 24.0, 10.0).clicked() {
                    goto = Some(ActiveTab::History);
                }
            });
        });
        let recent: Vec<Transaction> = self.db.transactions.iter().take(5).cloned().collect();
        if recent.is_empty() {
            Frame::new()
                .fill(p.surface)
                .stroke(Stroke::new(1.0_f32, p.border))
                .corner_radius(CornerRadius::same(p.radius_card))
                .inner_margin(Margin::same(14))
                .show(ui, |ui| {
                    label(ui, copy.empty_history_text, 11.5, p.muted, prop());
                });
        } else {
            for tx in &recent {
                let cat = find_category(&tx.category_id, &self.db.categories);
                let _ = tx_row(ui, p, tx, cat, &copy, false);
            }
        }

        if let Some(tab) = goto {
            self.tab = tab;
        }
        if let Some(f) = new_period {
            self.period = f;
            self.chart_zoom = 1.0;
            self.chart_pan = 0.0;
        }
        if let Some(tf) = new_tf {
            self.candle_tf = tf;
            self.chart_zoom = 1.0;
            self.chart_pan = 0.0;
        }
        if reset_chart {
            self.chart_zoom = 1.0;
            self.chart_pan = 0.0;
        }
    }

    fn history_ui(&mut self, ui: &mut Ui, p: &Palette) {
        let copy = self.copy();
        ui.horizontal(|ui| {
            label(ui, copy.history_title, 17.0, p.ink, bold());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                label(ui, format!("{} entri", self.db.transactions.len()), 10.5, p.muted, mono());
            });
        });

        Frame::new()
            .fill(p.elevated)
            .stroke(Stroke::new(1.0_f32, p.border))
            .corner_radius(CornerRadius::same(p.radius_btn.min(10)))
            .inner_margin(Margin::symmetric(10, 7))
            .show(ui, |ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.search)
                        .frame(false)
                        .hint_text(RichText::new("Cari catatan atau kategori…").color(p.muted))
                        .text_color(p.ink)
                        .font(FontId::new(12.5, prop()))
                        .desired_width(f32::INFINITY),
                );
            });

        ui.horizontal_wrapped(|ui| {
            let filters = [
                (TxFilter::All, "Semua"),
                (TxFilter::Income, "Pemasukan (+)"),
                (TxFilter::Expense, "Pengeluaran (-)"),
                (TxFilter::Calibration, copy.calibration_badge),
            ];
            for (filter, text) in filters {
                if pill(ui, text, self.history_filter == filter, p, p.radius_btn, 26.0, 10.5).clicked() {
                    self.history_filter = filter;
                }
            }
        });

        let query = self.search.trim().to_lowercase();
        let txs: Vec<Transaction> = self
            .db
            .transactions
            .iter()
            .filter(|tx| match self.history_filter {
                TxFilter::All => true,
                TxFilter::Income => tx.tx_type == TransactionType::Income,
                TxFilter::Expense => tx.tx_type == TransactionType::Expense,
                TxFilter::Calibration => tx.tx_type == TransactionType::Calibration,
            })
            .filter(|tx| {
                if query.is_empty() {
                    return true;
                }
                let cat_name = find_category(&tx.category_id, &self.db.categories)
                    .map(|c| c.name.to_lowercase())
                    .unwrap_or_default();
                tx.note.to_lowercase().contains(&query) || cat_name.contains(&query)
            })
            .cloned()
            .collect();

        if txs.is_empty() {
            Frame::new()
                .fill(p.surface)
                .stroke(Stroke::new(1.0_f32, p.border))
                .corner_radius(CornerRadius::same(p.radius_card))
                .inner_margin(Margin::same(14))
                .show(ui, |ui| {
                    let msg = if self.db.transactions.is_empty() {
                        copy.empty_history_text.to_owned()
                    } else {
                        "Tidak ada transaksi yang cocok dengan filter.".to_owned()
                    };
                    label(ui, msg, 11.5, p.muted, prop());
                });
            return;
        }

        let mut action: Option<RowAction> = None;
        let mut last_day: Option<String> = None;
        for tx in &txs {
            let day = format_date_iso_wib(tx.timestamp);
            if last_day.as_deref() != Some(day.as_str()) {
                ui.add_space(3.0);
                label(ui, format_long_date_id(tx.timestamp), 10.5, p.muted, bold());
                last_day = Some(day);
            }
            let cat = find_category(&tx.category_id, &self.db.categories);
            if let Some(a) = tx_row(ui, p, tx, cat, &copy, true) {
                action = Some(a);
            }
        }
        if let Some(a) = action {
            match a {
                RowAction::Edit(id) => {
                    if let Some(tx) = self.db.transactions.iter().find(|t| t.id == id).cloned() {
                        self.open_edit(&tx);
                    }
                }
                RowAction::Delete(id) => self.delete_target = Some(id),
            }
        }
    }

    fn settings_ui(&mut self, ui: &mut Ui, p: &Palette) {
        let copy = self.copy();
        label(ui, copy.tab_settings, 17.0, p.ink, bold());

        crate::widgets::section_title(ui, "Tema Tampilan", p);
        let mut theme_choice: Option<ThemeId> = None;
        for theme in [ThemeId::Default, ThemeId::CutePink, ThemeId::CryptoLarp] {
            let selected = self.theme() == theme;
            let inner = Frame::new()
                .fill(if selected { alpha(p.accent, 24) } else { p.surface })
                .stroke(Stroke::new(
                    if selected { 1.4 } else { 1.0_f32 },
                    if selected { p.accent } else { p.border },
                ))
                .corner_radius(CornerRadius::same(p.radius_card))
                .inner_margin(Margin::symmetric(12, 10))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(vec2(44.0, 44.0), Sense::hover());
                        let tp = palette(theme);
                        ui.painter().rect(
                            r,
                            CornerRadius::same(6),
                            tp.bg,
                            Stroke::new(1.0_f32, tp.border),
                            StrokeKind::Inside,
                        );
                        ui.painter().rect_filled(
                            Rect::from_min_size(pos2(r.left() + 6.0, r.top() + 6.0), vec2(32.0, 13.0)),
                            CornerRadius::same(3),
                            tp.surface,
                        );
                        ui.painter().rect_filled(
                            Rect::from_min_size(pos2(r.left() + 6.0, r.top() + 23.0), vec2(15.0, 13.0)),
                            CornerRadius::same(3),
                            tp.accent,
                        );
                        ui.painter().rect_filled(
                            Rect::from_min_size(pos2(r.left() + 23.0, r.top() + 23.0), vec2(15.0, 13.0)),
                            CornerRadius::same(3),
                            tp.positive,
                        );
                        ui.vertical(|ui| {
                            label(ui, theme.label(), 13.0, p.ink, bold());
                            let desc = match theme {
                                ThemeId::Default => "Minimalis · grafik area",
                                ThemeId::CutePink => "Pastel pink · bahasa ramah",
                                ThemeId::CryptoLarp => "Terminal Bybit · candlestick OHLC",
                            };
                            label(ui, desc, 10.5, p.muted, prop());
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let (rr, _) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::hover());
                            ui.painter().circle_stroke(
                                rr.center(),
                                8.0,
                                Stroke::new(1.4_f32, if selected { p.accent } else { p.border }),
                            );
                            if selected {
                                ui.painter().circle_filled(rr.center(), 4.5, p.accent);
                            }
                        });
                    });
                });
            let resp = ui.interact(
                inner.response.rect,
                ui.id().with(("theme_card", theme.label())),
                Sense::click(),
            );
            if resp.clicked() {
                theme_choice = Some(theme);
            }
        }

        crate::widgets::section_title(ui, "Statistik", p);
        let mut toggle_cal = false;
        Frame::new()
            .fill(p.surface)
            .stroke(Stroke::new(1.0_f32, p.border))
            .corner_radius(CornerRadius::same(p.radius_card))
            .inner_margin(Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width((ui.available_width() - 56.0).max(120.0));
                        label(ui, "Hitung kalibrasi ke statistik", 12.5, p.ink, bold());
                        label(
                            ui,
                            "Jika aktif, transaksi kalibrasi ikut masuk ke total pemasukan / pengeluaran.",
                            10.5,
                            p.muted,
                            prop(),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if switch(ui, self.db.settings.include_calibration_in_stats, p).clicked() {
                            toggle_cal = true;
                        }
                    });
                });
            });

        crate::widgets::section_title(ui, "Backup & Restore", p);
        label(ui, "Path file backup (.json)", 10.5, p.muted, prop());
        Frame::new()
            .fill(p.elevated)
            .stroke(Stroke::new(1.0_f32, p.border))
            .corner_radius(CornerRadius::same(p.radius_btn.min(10)))
            .inner_margin(Margin::symmetric(10, 7))
            .show(ui, |ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.backup_path)
                        .frame(false)
                        .hint_text(RichText::new("dist/backup.json").color(p.muted))
                        .text_color(p.ink)
                        .font(FontId::new(12.0, mono()))
                        .desired_width(f32::INFINITY),
                );
            });
        let candidates = backup_candidates(&self.backup_path);
        let mut pick_path: Option<String> = None;
        if !candidates.is_empty() {
            label(ui, "File backup terdeteksi (klik untuk memilih):", 10.0, p.muted, prop());
            ui.horizontal_wrapped(|ui| {
                for path in &candidates {
                    let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("backup.json");
                    let shown = if name.len() > 26 {
                        format!("…{}", &name[name.len() - 24..])
                    } else {
                        name.to_owned()
                    };
                    if pill(ui, &shown, false, p, p.radius_btn, 22.0, 9.5).clicked() {
                        pick_path = Some(path.to_string_lossy().to_string());
                    }
                }
            });
        }
        let mut do_export = false;
        let mut do_import = false;
        let bw = (ui.available_width() - 8.0) / 2.0;
        ui.horizontal(|ui| {
            if paint_button(ui, vec2(bw, 38.0), "Export Backup (.json)", p.accent, p.accent_text, p.radius_btn, 11.5, true)
                .clicked()
            {
                do_export = true;
            }
            if paint_button(ui, vec2(bw, 38.0), "Import / Restore (.json)", p.elevated, p.ink, p.radius_btn, 11.5, true)
                .clicked()
            {
                do_import = true;
            }
        });
        if let Some(ms) = self.last_export_ms {
            label(ui, format!("Export terakhir: {}", format_datetime_input_wib(ms)), 10.0, p.muted, mono());
        }

        crate::widgets::section_title(ui, "Data Lokal", p);
        Frame::new()
            .fill(p.surface)
            .stroke(Stroke::new(1.0_f32, p.border))
            .corner_radius(CornerRadius::same(p.radius_card))
            .inner_margin(Margin::symmetric(14, 10))
            .show(ui, |ui| {
                label(ui, "Database", 10.0, p.muted, prop());
                label(ui, self.db_path.display().to_string(), 10.0, p.ink, mono());
                label(
                    ui,
                    format!(
                        "{} transaksi · {} kategori · offline-first",
                        self.db.transactions.len(),
                        self.db.categories.len()
                    ),
                    10.5,
                    p.muted,
                    prop(),
                );
                label(ui, "Tanpa akun, tanpa cloud. Semua data tersimpan di perangkat ini.", 10.5, p.muted, prop());
            });

        if let Some(theme) = theme_choice {
            self.set_theme(theme);
        }
        if toggle_cal {
            self.db.settings.include_calibration_in_stats = !self.db.settings.include_calibration_in_stats;
            self.db.settings.updated_at = now_unix_ms();
            self.save();
        }
        if let Some(path) = pick_path {
            self.backup_path = path;
        }
        if do_export {
            self.do_export();
        }
        if do_import {
            self.stage_import();
        }
    }

    fn modal_ui(&mut self, ctx: &egui::Context, p: &Palette) {
        if self.draft.is_none() && self.delete_target.is_none() && self.pending_restore.is_none() {
            return;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.draft = None;
            self.delete_target = None;
            self.pending_restore = None;
            return;
        }
        let copy = self.copy();
        egui::Area::new(Id::new("qc_backdrop"))
            .order(Order::Foreground)
            .fixed_pos(pos2(0.0, 0.0))
            .show(ctx, |ui| {
                let screen = ctx.input(|i| i.screen_rect());
                let (rect, _) = ui.allocate_exact_size(screen.size(), Sense::click());
                ui.painter().rect_filled(rect, CornerRadius::same(0), Color32::from_rgba_unmultiplied(0, 0, 0, 165));
            });
        let screen = ctx.input(|i| i.screen_rect());
        let width = (screen.width() - 28.0).clamp(300.0, 430.0);
        let max_h = (screen.height() - 70.0).max(260.0);
        egui::Area::new(Id::new("qc_modal"))
            .order(Order::Foreground)
            .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .show(ctx, |ui| {
                Frame::new()
                    .fill(p.surface)
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .corner_radius(CornerRadius::same(if p.dark { 6 } else { 16 }))
                    .inner_margin(Margin::same(16))
                    .show(ui, |ui| {
                        ui.set_width(width - 32.0);
                        egui::ScrollArea::vertical()
                            .max_height(max_h)
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                if let Some(mut draft) = self.draft.take() {
                                    let current = self.summary().current_balance;
                                    let editing = draft
                                        .editing_id
                                        .as_ref()
                                        .and_then(|id| self.db.transactions.iter().find(|t| &t.id == id).cloned());
                                    let res = crate::modal::tx_modal_body(
                                        ui,
                                        p,
                                        &mut draft,
                                        &self.db.categories,
                                        current,
                                        editing.as_ref(),
                                        &copy,
                                    );
                                    match res {
                                        TxModalResult::Save => {
                                            self.draft = Some(draft);
                                            self.upsert_tx();
                                        }
                                        TxModalResult::Cancel => self.draft = None,
                                        TxModalResult::None => self.draft = Some(draft),
                                    }
                                } else if let Some(id) = self.delete_target.clone() {
                                    if let Some(tx) = self.db.transactions.iter().find(|t| t.id == id).cloned() {
                                        let cat = find_category(&tx.category_id, &self.db.categories).cloned();
                                        match crate::modal::delete_modal_body(ui, p, &tx, cat.as_ref(), &copy) {
                                            ConfirmResult::Confirm => self.confirm_delete(),
                                            ConfirmResult::Cancel => self.delete_target = None,
                                            ConfirmResult::None => {}
                                        }
                                    } else {
                                        self.delete_target = None;
                                    }
                                } else if let Some((path, payload)) = self.pending_restore.clone() {
                                    match crate::modal::restore_modal_body(ui, p, &payload, &path) {
                                        ConfirmResult::Confirm => {
                                            self.pending_restore = None;
                                            self.apply_restore(payload, path);
                                        }
                                        ConfirmResult::Cancel => self.pending_restore = None,
                                        ConfirmResult::None => {}
                                    }
                                }
                            });
                    });
            });
    }
}

impl eframe::App for QuickCountApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let p = palette(self.theme());
        self.apply_style(ctx, &p);
        self.bottom_panel(ctx, &p);

        let mut status_clicked = false;
        egui::CentralPanel::default()
            .frame(Frame::new().fill(p.bg).inner_margin(Margin::symmetric(12, 10)))
            .show(ctx, |ui| {
                let full_w = ui.available_width();
                let cw = full_w.min(560.0);
                egui::ScrollArea::vertical()
                    .id_salt("qc_main_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.add_space(((full_w - cw) * 0.5).max(0.0));
                            ui.vertical(|ui| {
                                ui.set_width(cw);
                                ui.spacing_mut().item_spacing.y = 8.0;
                                if let Some((msg, is_err)) = self.status.clone() {
                                    let color = if is_err { p.negative } else { p.positive };
                                    let resp = Frame::new()
                                        .fill(alpha(color, 28))
                                        .stroke(Stroke::new(1.0_f32, alpha(color, 110)))
                                        .corner_radius(CornerRadius::same(p.radius_btn.min(10)))
                                        .inner_margin(Margin::symmetric(10, 7))
                                        .show(ui, |ui| {
                                            ui.horizontal(|ui| {
                                                label(ui, if is_err { "Gagal" } else { "Info" }, 11.0, color, bold());
                                                ui.add(
                                                    egui::Label::new(
                                                        RichText::new(msg).font(FontId::new(11.5, prop())).color(p.ink),
                                                    )
                                                    .truncate(),
                                                );
                                            });
                                        })
                                        .response;
                                    if resp.interact(Sense::click()).clicked() {
                                        status_clicked = true;
                                    }
                                }
                                match self.tab {
                                    ActiveTab::Dashboard => self.dashboard_ui(ui, &p),
                                    ActiveTab::History => self.history_ui(ui, &p),
                                    ActiveTab::Settings => self.settings_ui(ui, &p),
                                }
                                ui.add_space(14.0);
                            });
                        });
                    });
            });
        if status_clicked {
            self.status = None;
        }
        self.modal_ui(ctx, &p);
    }
}

fn default_income_cat(categories: &[Category]) -> &str {
    categories
        .iter()
        .find(|c| c.kind == "income")
        .map(|c| c.id.as_str())
        .unwrap_or("cat_salary")
}

fn default_expense_cat(categories: &[Category]) -> &str {
    categories
        .iter()
        .find(|c| c.kind == "expense")
        .map(|c| c.id.as_str())
        .unwrap_or("cat_food")
}

fn default_export_path() -> String {
    let ms = now_unix_ms();
    let local_ms = ms + 7 * 3_600_000;
    let days = local_ms.div_euclid(86_400_000);
    let (y, m, d) = crate::format::civil_from_days(days);
    crate::storage::data_dir()
        .join(format!("quickcount-backup-{y:04}-{m:02}-{d:02}.json"))
        .to_string_lossy()
        .to_string()
}

fn stat_card(ui: &mut Ui, width: f32, caption: &str, value: &str, color: Color32, p: &Palette) {
    Frame::new()
        .fill(p.elevated)
        .corner_radius(CornerRadius::same(p.radius_card.saturating_sub(4).max(6)))
        .inner_margin(Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_width((width - 20.0).max(40.0));
            label(ui, caption, 9.5, p.muted, prop());
            ui.add(
                egui::Label::new(RichText::new(value).font(FontId::new(13.0, mono())).color(color)).truncate(),
            );
        });
}

fn tx_row(
    ui: &mut Ui,
    p: &Palette,
    tx: &Transaction,
    cat: Option<&Category>,
    copy: &ThemeCopy,
    with_actions: bool,
) -> Option<RowAction> {
    let color = cat.map(|c| category_color(&[], c)).unwrap_or(p.accent);
    let name = cat.map(|c| c.name.as_str()).unwrap_or(copy.calibration_badge);
    let is_cal = tx.tx_type == TransactionType::Calibration;
    let amount_col = match tx.direction {
        CashflowDirection::In => p.positive,
        CashflowDirection::Out => p.negative,
    };
    let mut action = None;
    Frame::new()
        .fill(p.surface)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(CornerRadius::same(p.radius_card.min(12)))
        .inner_margin(Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::hover());
                ui.painter().circle_filled(r.center(), 14.0, alpha(color, 38));
                ui.painter().circle_filled(r.center(), 5.0, color);
                let avail = ui.available_width();
                let left_w = (avail - if with_actions { 150.0 } else { 108.0 }).max(88.0);
                ui.vertical(|ui| {
                    ui.set_width(left_w);
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::Label::new(RichText::new(name).font(FontId::new(12.5, bold())).color(p.ink))
                                .truncate(),
                        );
                        if is_cal {
                            let (br, _) = ui.allocate_exact_size(vec2(66.0, 16.0), Sense::hover());
                            ui.painter().rect_filled(br, CornerRadius::same(3), alpha(p.accent, 30));
                            ui.painter().text(
                                br.center(),
                                Align2::CENTER_CENTER,
                                copy.calibration_badge,
                                FontId::new(8.0, bold()),
                                p.accent,
                            );
                        }
                    });
                    if !tx.note.is_empty() {
                        ui.add(
                            egui::Label::new(RichText::new(&tx.note).font(FontId::new(10.5, prop())).color(p.muted))
                                .truncate(),
                        );
                    }
                    label(
                        ui,
                        format!(
                            "{} WIB · {}",
                            format_time_hm_wib(tx.timestamp),
                            format_date_short(tx.timestamp)
                        ),
                        9.5,
                        p.muted,
                        mono(),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if with_actions {
                        if icon_button(ui, Icon::Trash, p, p.muted).clicked() {
                            action = Some(RowAction::Delete(tx.id.clone()));
                        }
                        if icon_button(ui, Icon::Edit, p, p.muted).clicked() {
                            action = Some(RowAction::Edit(tx.id.clone()));
                        }
                    }
                    label(
                        ui,
                        format_signed_idr(tx.amount, tx.direction),
                        12.0,
                        amount_col,
                        if p.dark { mono() } else { bold() },
                    );
                });
            });
        });
    action
}

fn backup_candidates(current: &str) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    let path = PathBuf::from(current.trim());
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            dirs.push(parent.to_path_buf());
        }
    }
    dirs.push(PathBuf::from("dist"));
    dirs.push(PathBuf::from("."));
    let mut out: Vec<PathBuf> = Vec::new();
    for dir in dirs {
        if let Ok(rd) = std::fs::read_dir(&dir) {
            for entry in rd.flatten() {
                let path = entry.path();
                if path.extension().and_then(|s| s.to_str()) != Some("json") {
                    continue;
                }
                let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
                if (name.contains("backup") || name.starts_with("quickcount")) && !out.iter().any(|q| q == &path) {
                    out.push(path);
                }
            }
        }
    }
    out.truncate(6);
    out
}
