use crate::widgets::{
    alpha, bold, category_button, hex, icon_button, label, mono, paint_button, pill, prop,
    DraftTx, Icon, ModalKind, Palette,
};
use defisit_harian::finance::MAX_IDR_AMOUNT;
use defisit_harian::format::{format_datetime_short, format_idr, format_signed_idr};
use defisit_harian::types::{BackupPayload, Category, ThemeCopy, Transaction};
use eframe::egui::{
    self, vec2, Align, CornerRadius, FontId, Key, Layout, Margin, RichText, Stroke, Ui,
};
use std::path::Path;

pub enum TxModalResult {
    None,
    Cancel,
    Save,
}

pub enum ConfirmResult {
    None,
    Cancel,
    Confirm,
}

pub fn apply_num_key(draft: &mut DraftTx, key: &str) {
    draft.error = None;
    match key {
        "DEL" => {
            draft.amount_text.pop();
        }
        "000" => {
            if !draft.amount_text.is_empty() && draft.amount_text != "0" && draft.amount_text.len() + 3 <= 12 {
                draft.amount_text.push_str("000");
            }
        }
        d => {
            if draft.amount_text == "0" {
                draft.amount_text.clear();
            }
            if draft.amount_text.is_empty() && d == "0" {
                draft.amount_text = "0".to_owned();
            } else if draft.amount_text.len() < 12 {
                draft.amount_text.push_str(d);
            }
        }
    }
    if let Ok(v) = draft.amount_text.parse::<i64>() {
        if v > MAX_IDR_AMOUNT {
            draft.amount_text = MAX_IDR_AMOUNT.to_string();
        }
    }
}

fn default_cat<'a>(categories: &'a [Category], kind: &str) -> &'a str {
    categories
        .iter()
        .find(|c| c.kind == kind)
        .map(|c| c.id.as_str())
        .unwrap_or(if kind == "income" { "cat_salary" } else { "cat_food" })
}

fn text_field(ui: &mut Ui, value: &mut String, hint: &str, p: &Palette, limit: Option<usize>) {
    egui::Frame::new()
        .fill(p.elevated)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(CornerRadius::same(p.radius_btn.min(10)))
        .inner_margin(Margin::symmetric(10, 7))
        .show(ui, |ui| {
            let mut te = egui::TextEdit::singleline(value)
                .frame(false)
                .hint_text(RichText::new(hint).color(p.muted))
                .text_color(p.ink)
                .font(FontId::new(13.0, prop()))
                .desired_width(f32::INFINITY);
            if let Some(l) = limit {
                te = te.char_limit(l);
            }
            ui.add(te);
        });
}

fn numpad(ui: &mut Ui, draft: &mut DraftTx, p: &Palette, row_h: f32) {
    let keys = [["1", "2", "3"], ["4", "5", "6"], ["7", "8", "9"], ["000", "0", "DEL"]];
    let gap = 6.0;
    let bw = (ui.available_width() - gap * 2.0) / 3.0;
    for row in keys {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for key in row {
                let resp = paint_button(
                    ui,
                    vec2(bw, row_h),
                    key,
                    p.elevated,
                    p.ink,
                    p.radius_btn.min(10),
                    16.0,
                    true,
                );
                if resp.clicked() {
                    apply_num_key(draft, key);
                }
            }
        });
    }
}

fn footer(ui: &mut Ui, p: &Palette, save_label: &str, save_fill: egui::Color32, save_fg: egui::Color32, save_enabled: bool, save_w: f32) -> ConfirmResult {
    let mut out = ConfirmResult::None;
    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if paint_button(ui, vec2(save_w, 38.0), save_label, save_fill, save_fg, p.radius_btn, 13.0, save_enabled).clicked()
                && save_enabled
            {
                out = ConfirmResult::Confirm;
            }
            if paint_button(ui, vec2(86.0, 38.0), "Batal", p.elevated, p.ink, p.radius_btn, 13.0, true).clicked() {
                out = ConfirmResult::Cancel;
            }
        });
    });
    out
}

fn title_row(ui: &mut Ui, title: &str, p: &Palette) -> bool {
    let mut close = false;
    ui.horizontal(|ui| {
        label(ui, title, 16.0, p.ink, bold());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if icon_button(ui, Icon::Close, p, p.muted).clicked() {
                close = true;
            }
        });
    });
    close
}

pub fn tx_modal_body(
    ui: &mut Ui,
    p: &Palette,
    draft: &mut DraftTx,
    categories: &[Category],
    current_balance: i64,
    editing_tx: Option<&Transaction>,
    copy: &ThemeCopy,
) -> TxModalResult {
    let locked_calibration = draft.kind == ModalKind::Calibrate && draft.editing_id.is_some();
    let focused = ui.ctx().memory(|m| m.focused()).is_some();

    let mut key: Option<String> = None;
    let mut enter = false;
    if !focused {
        ui.ctx().input(|i| {
            let map = [
                (Key::Num0, "0"),
                (Key::Num1, "1"),
                (Key::Num2, "2"),
                (Key::Num3, "3"),
                (Key::Num4, "4"),
                (Key::Num5, "5"),
                (Key::Num6, "6"),
                (Key::Num7, "7"),
                (Key::Num8, "8"),
                (Key::Num9, "9"),
            ];
            for (k, d) in map {
                if i.key_pressed(k) {
                    key = Some(d.to_owned());
                }
            }
            if i.key_pressed(Key::Backspace) {
                key = Some("DEL".to_owned());
            }
            if i.key_pressed(Key::Enter) {
                enter = true;
            }
        });
    }
    if !locked_calibration {
        if let Some(k) = key {
            apply_num_key(draft, &k);
        }
    }

    let title = match draft.kind {
        ModalKind::Income => {
            if draft.editing_id.is_some() {
                format!("Edit · {}", copy.btn_add_income)
            } else {
                copy.btn_add_income.to_owned()
            }
        }
        ModalKind::Expense => {
            if draft.editing_id.is_some() {
                format!("Edit · {}", copy.btn_add_expense)
            } else {
                copy.btn_add_expense.to_owned()
            }
        }
        ModalKind::Calibrate => {
            if locked_calibration {
                format!("{} · Catatan", copy.btn_calibrate)
            } else {
                copy.btn_calibrate.to_owned()
            }
        }
    };
    if title_row(ui, &title, p) {
        return TxModalResult::Cancel;
    }
    ui.add_space(2.0);

    let mut result = TxModalResult::None;
    let big_family = if p.dark { mono() } else { bold() };
    let save_enabled: bool;
    let save_label: String;
    let mut save_fill = p.accent;
    let mut save_fg = p.accent_text;
    let mut save_w = 104.0_f32;

    if draft.kind == ModalKind::Calibrate {
        if locked_calibration {
            if let Some(tx) = editing_tx {
                label(ui, "Nominal kalibrasi (terkunci)", 10.5, p.muted, prop());
                let col = match tx.direction {
                    defisit_harian::types::CashflowDirection::In => p.positive,
                    defisit_harian::types::CashflowDirection::Out => p.negative,
                };
                label(ui, format_signed_idr(tx.amount, tx.direction), 26.0, col, big_family);
                label(ui, format!("Waktu: {}", format_datetime_short(tx.timestamp)), 10.5, p.muted, mono());
            }
            ui.add_space(6.0);
            label(ui, "Catatan", 10.5, p.muted, prop());
            text_field(ui, &mut draft.note, "Catatan kalibrasi", p, Some(100));
            label(ui, "Tipe dan nominal kalibrasi dikunci untuk menjaga integritas riwayat.", 10.0, p.muted, prop());
            save_enabled = true;
            save_label = "Simpan Catatan".to_owned();
            save_w = 138.0;
        } else {
            label(ui, "Saldo tercatat saat ini", 10.5, p.muted, prop());
            label(ui, format_idr(current_balance, true), 15.0, p.ink, mono());
            ui.add_space(4.0);
            label(ui, "Saldo asli sekarang", 10.5, p.muted, prop());
            ui.horizontal(|ui| {
                let actual = draft.amount_text.parse::<i64>().unwrap_or(0);
                label(ui, format_idr(actual, true), 30.0, p.ink, big_family);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    label(ui, "IDR", 10.0, p.muted, mono());
                });
            });
            let actual = draft.amount_text.parse::<i64>().unwrap_or(0);
            let delta = actual - current_balance;
            ui.horizontal(|ui| {
                label(ui, "Selisih (Delta)", 10.5, p.muted, prop());
                if delta == 0 {
                    label(ui, "Saldo sudah sesuai (selisih Rp 0)", 11.5, p.muted, prop());
                } else if delta > 0 {
                    label(ui, format!("+{}", format_idr(delta, true)), 12.5, p.positive, bold());
                } else {
                    label(ui, format_idr(delta, true), 12.5, p.negative, bold());
                }
            });
            ui.add_space(4.0);
            numpad(ui, draft, p, 38.0);
            ui.add_space(2.0);
            label(ui, "Waktu kalibrasi dicatat sekarang (WIB).", 10.0, p.muted, prop());
            save_enabled = !draft.amount_text.is_empty() && delta != 0 && (0..=MAX_IDR_AMOUNT).contains(&actual);
            save_label = copy.btn_calibrate.to_owned();
            save_w = 150.0;
        }
    } else {
        ui.horizontal(|ui| {
            if pill(
                ui,
                copy.btn_add_income,
                draft.kind == ModalKind::Income,
                p,
                p.radius_btn,
                28.0,
                11.5,
            )
            .clicked()
                && draft.kind != ModalKind::Income
            {
                draft.kind = ModalKind::Income;
                draft.category_id = default_cat(categories, "income").to_owned();
                draft.error = None;
            }
            if pill(
                ui,
                copy.btn_add_expense,
                draft.kind == ModalKind::Expense,
                p,
                p.radius_btn,
                28.0,
                11.5,
            )
            .clicked()
                && draft.kind != ModalKind::Expense
            {
                draft.kind = ModalKind::Expense;
                draft.category_id = default_cat(categories, "expense").to_owned();
                draft.error = None;
            }
        });
        let amount_val = draft.amount_text.parse::<i64>().unwrap_or(0);
        let amt_col = if draft.kind == ModalKind::Income { p.positive } else { p.negative };
        label(ui, "Nominal", 10.5, p.muted, prop());
        ui.horizontal(|ui| {
            label(ui, format_idr(amount_val, true), 30.0, amt_col, big_family);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                label(ui, "IDR", 10.0, p.muted, mono());
            });
        });
        numpad(ui, draft, p, 38.0);

        ui.add_space(2.0);
        label(ui, "Kategori", 10.5, p.muted, prop());
        let kind_str = if draft.kind == ModalKind::Income { "income" } else { "expense" };
        let cats: Vec<&Category> = categories.iter().filter(|c| c.kind == kind_str).collect();
        let gap = 6.0;
        let bw = (ui.available_width() - gap) / 2.0;
        for chunk in cats.chunks(2) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for cat in chunk {
                    let col = hex(&cat.color_hex);
                    if category_button(ui, vec2(bw, 32.0), &cat.name, col, draft.category_id == cat.id, p, 6).clicked()
                    {
                        draft.category_id = cat.id.clone();
                    }
                }
            });
        }

        ui.add_space(2.0);
        label(ui, "Catatan (opsional)", 10.5, p.muted, prop());
        text_field(ui, &mut draft.note, "Contoh: makan siang", p, Some(100));
        label(ui, "Waktu (WIB)", 10.5, p.muted, prop());
        text_field(ui, &mut draft.when_text, "YYYY-MM-DD HH:MM", p, Some(16));

        save_enabled = (1..=MAX_IDR_AMOUNT).contains(&amount_val);
        save_label = "Simpan".to_owned();
        if draft.kind == ModalKind::Income {
            save_fill = p.positive;
            save_fg = egui::Color32::WHITE;
        } else {
            save_fill = p.negative;
            save_fg = egui::Color32::WHITE;
        }
    }

    if let Some(err) = &draft.error {
        let err = err.clone();
        egui::Frame::new()
            .fill(alpha(p.negative, 32))
            .stroke(Stroke::new(1.0_f32, alpha(p.negative, 120)))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(Margin::symmetric(8, 6))
            .show(ui, |ui| {
                label(ui, err, 11.5, p.negative, prop());
            });
    }

    ui.add_space(4.0);
    match footer(ui, p, &save_label, save_fill, save_fg, save_enabled, save_w) {
        ConfirmResult::Confirm => result = TxModalResult::Save,
        ConfirmResult::Cancel => return TxModalResult::Cancel,
        ConfirmResult::None => {}
    }
    if matches!(result, TxModalResult::None) && enter && save_enabled {
        result = TxModalResult::Save;
    }
    result
}

pub fn delete_modal_body(
    ui: &mut Ui,
    p: &Palette,
    tx: &Transaction,
    cat: Option<&Category>,
    copy: &ThemeCopy,
) -> ConfirmResult {
    if title_row(ui, "Hapus transaksi?", p) {
        return ConfirmResult::Cancel;
    }
    label(ui, "Transaksi ini akan dihapus permanen dari catatan lokal:", 12.0, p.muted, prop());
    ui.add_space(4.0);
    egui::Frame::new()
        .fill(p.elevated)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(CornerRadius::same(p.radius_btn.min(10)))
        .inner_margin(Margin::symmetric(10, 8))
        .show(ui, |ui| {
            let name = cat.map(|c| c.name.as_str()).unwrap_or(copy.calibration_badge);
            let col = if tx.direction == defisit_harian::types::CashflowDirection::In { p.positive } else { p.negative };
            label(ui, name, 12.5, p.ink, bold());
            if !tx.note.is_empty() {
                label(ui, &tx.note, 11.0, p.muted, prop());
            }
            label(ui, format_signed_idr(tx.amount, tx.direction), 15.0, col, mono());
            label(ui, format_datetime_short(tx.timestamp), 10.5, p.muted, mono());
        });
    ui.add_space(6.0);
    footer(ui, p, "Hapus", p.negative, egui::Color32::WHITE, true, 104.0)
}

pub fn restore_modal_body(
    ui: &mut Ui,
    p: &Palette,
    payload: &BackupPayload,
    path: &Path,
) -> ConfirmResult {
    if title_row(ui, "Restore Backup?", p) {
        return ConfirmResult::Cancel;
    }
    label(ui, "Data lokal saat ini akan ditimpa sepenuhnya.", 12.0, p.negative, bold());
    ui.add_space(4.0);
    egui::Frame::new()
        .fill(p.elevated)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(CornerRadius::same(p.radius_btn.min(10)))
        .inner_margin(Margin::symmetric(10, 8))
        .show(ui, |ui| {
            let fname = path.file_name().and_then(|s| s.to_str()).unwrap_or("backup.json");
            label(ui, format!("File: {fname}"), 11.5, p.ink, mono());
            label(ui, format!("Dibuat: {}", payload.exported_at), 11.0, p.muted, mono());
            label(ui, format!("Transaksi: {} entri", payload.transactions.len()), 11.5, p.ink, prop());
            label(ui, format!("Kategori: {} entri", payload.categories.len()), 11.5, p.ink, prop());
            label(ui, format!("Tema tersimpan: {}", payload.settings.theme.label()), 11.5, p.ink, prop());
        });
    ui.add_space(6.0);
    footer(ui, p, "Timpa & Restore", p.negative, egui::Color32::WHITE, true, 140.0)
}


