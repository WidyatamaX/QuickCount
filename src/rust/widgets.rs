use defisit_harian::types::{Category, ThemeId};
use eframe::egui::{self, pos2, vec2, Align2, Color32, CornerRadius, FontFamily, FontId, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ModalKind {
    Income,
    Expense,
    Calibrate,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TxFilter {
    All,
    Income,
    Expense,
    Calibration,
}

#[derive(Clone)]
pub struct DraftTx {
    pub kind: ModalKind,
    pub amount_text: String,
    pub category_id: String,
    pub note: String,
    pub when_text: String,
    pub editing_id: Option<String>,
    pub error: Option<String>,
}

#[derive(Clone, Copy)]
pub enum Icon {
    Home,
    List,
    Gear,
    Trash,
    Edit,
    Close,
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    pub surface: Color32,
    pub elevated: Color32,
    pub ink: Color32,
    pub muted: Color32,
    pub border: Color32,
    pub accent: Color32,
    pub accent_text: Color32,
    pub positive: Color32,
    pub negative: Color32,
    pub chart_grid: Color32,
    pub radius_card: u8,
    pub radius_btn: u8,
    pub dark: bool,
}

pub fn palette(theme: ThemeId) -> Palette {
    match theme {
        ThemeId::Default => Palette {
            bg: hex("#F8FAFC"),
            surface: hex("#FFFFFF"),
            elevated: hex("#F1F5F9"),
            ink: hex("#0F172A"),
            muted: hex("#64748B"),
            border: hex("#E2E8F0"),
            accent: hex("#2563EB"),
            accent_text: Color32::WHITE,
            positive: hex("#10B981"),
            negative: hex("#EF4444"),
            chart_grid: hex("#E2E8F0"),
            radius_card: 12,
            radius_btn: 10,
            dark: false,
        },
        ThemeId::CutePink => Palette {
            bg: hex("#FFF0F5"),
            surface: hex("#FFFFFF"),
            elevated: hex("#FFE4EE"),
            ink: hex("#592E3E"),
            muted: hex("#A66E82"),
            border: hex("#FBCFE8"),
            accent: hex("#FF69B4"),
            accent_text: Color32::WHITE,
            positive: hex("#22C55E"),
            negative: hex("#FB7185"),
            chart_grid: hex("#FCE7F3"),
            radius_card: 22,
            radius_btn: 20,
            dark: false,
        },
        ThemeId::CryptoLarp => Palette {
            bg: hex("#0B0E11"),
            surface: hex("#161A1E"),
            elevated: hex("#1E2329"),
            ink: hex("#EAECEF"),
            muted: hex("#848E9C"),
            border: hex("#2B3139"),
            accent: hex("#F7A600"),
            accent_text: hex("#0B0E11"),
            positive: hex("#00C076"),
            negative: hex("#F6465D"),
            chart_grid: hex("#1E2329"),
            radius_card: 4,
            radius_btn: 4,
            dark: true,
        },
    }
}

pub fn hex(s: &str) -> Color32 {
    let s = s.trim().trim_start_matches('#');
    if s.len() < 6 {
        return Color32::GRAY;
    }
    let r = u8::from_str_radix(&s[0..2], 16).unwrap_or(128);
    let g = u8::from_str_radix(&s[2..4], 16).unwrap_or(128);
    let b = u8::from_str_radix(&s[4..6], 16).unwrap_or(128);
    Color32::from_rgb(r, g, b)
}

pub fn alpha(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let lerp = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(lerp(a.r(), b.r()), lerp(a.g(), b.g()), lerp(a.b(), b.b()), a.a())
}

fn luminance(c: Color32) -> f32 {
    0.299 * c.r() as f32 + 0.587 * c.g() as f32 + 0.114 * c.b() as f32
}

pub fn prop() -> FontFamily {
    FontFamily::Proportional
}

pub fn bold() -> FontFamily {
    FontFamily::Name("bold".into())
}

pub fn mono() -> FontFamily {
    FontFamily::Monospace
}

pub fn label(ui: &mut Ui, text: impl Into<String>, size: f32, color: Color32, family: FontFamily) {
    ui.label(egui::RichText::new(text).font(FontId::new(size, family)).color(color));
}

pub fn section_title(ui: &mut Ui, text: &str, p: &Palette) {
    ui.add_space(2.0);
    label(ui, text.to_uppercase(), 10.5, p.muted, bold());
}

pub fn paint_button(
    ui: &mut Ui,
    size: Vec2,
    text: &str,
    fill: Color32,
    fg: Color32,
    radius: u8,
    font_size: f32,
    enabled: bool,
) -> Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(size, sense);
    let hovered = enabled && resp.hovered();
    let bg = if !enabled {
        alpha(fill, 70)
    } else if hovered {
        mix(fill, if luminance(fill) > 140.0 { Color32::BLACK } else { Color32::WHITE }, 0.10)
    } else {
        fill
    };
    let fg = if enabled { fg } else { alpha(fg, 130) };
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(radius), bg);
    painter.text(rect.center(), Align2::CENTER_CENTER, text, FontId::new(font_size, bold()), fg);
    resp
}

pub fn pill(
    ui: &mut Ui,
    text: &str,
    selected: bool,
    p: &Palette,
    radius: u8,
    height: f32,
    font_size: f32,
) -> Response {
    let fam = if selected { bold() } else { prop() };
    let font = FontId::new(font_size, fam);
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font.clone(), p.ink);
    let w = (galley.size().x + height * 0.9).max(height * 1.9);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, height), Sense::click());
    let (bg, fg, stroke) = if selected {
        (p.accent, p.accent_text, Stroke::new(1.0_f32, p.accent))
    } else {
        (p.elevated, p.muted, Stroke::new(1.0_f32, p.border))
    };
    let bg = if resp.hovered() && !selected { mix(bg, p.ink, 0.07) } else { bg };
    let painter = ui.painter();
    painter.rect(rect, CornerRadius::same(radius), bg, stroke, StrokeKind::Inside);
    painter.text(rect.center(), Align2::CENTER_CENTER, text, font, fg);
    resp
}

pub fn icon_button(ui: &mut Ui, icon: Icon, p: &Palette, color: Color32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, CornerRadius::same(6), p.elevated);
    }
    draw_icon(ui.painter(), rect.center(), 15.0, icon, color);
    resp
}

pub fn draw_icon(painter: &egui::Painter, c: Pos2, s: f32, icon: Icon, color: Color32) {
    let st = Stroke::new(1.6_f32, color);
    let h = s * 0.5;
    match icon {
        Icon::Home => {
            painter.add(egui::Shape::line(
                vec![pos2(c.x - h, c.y - h * 0.05), pos2(c.x, c.y - h), pos2(c.x + h, c.y - h * 0.05)],
                st,
            ));
            painter.rect_stroke(
                Rect::from_min_max(pos2(c.x - h * 0.68, c.y - h * 0.05), pos2(c.x + h * 0.68, c.y + h * 0.9)),
                CornerRadius::same(2),
                st,
                StrokeKind::Middle,
            );
        }
        Icon::List => {
            for k in [-1.0_f32, 0.0, 1.0] {
                let y = c.y + k * h * 0.48;
                painter.line_segment([pos2(c.x - h * 0.75, y), pos2(c.x + h * 0.75, y)], st);
            }
        }
        Icon::Gear => {
            painter.circle_stroke(c, h * 0.5, st);
            painter.circle_filled(c, h * 0.16, color);
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::TAU / 8.0;
                painter.line_segment(
                    [
                        pos2(c.x + a.cos() * h * 0.68, c.y + a.sin() * h * 0.68),
                        pos2(c.x + a.cos() * h * 0.95, c.y + a.sin() * h * 0.95),
                    ],
                    st,
                );
            }
        }
        Icon::Trash => {
            painter.line_segment([pos2(c.x - h * 0.8, c.y - h * 0.6), pos2(c.x + h * 0.8, c.y - h * 0.6)], st);
            painter.line_segment([pos2(c.x - h * 0.3, c.y - h * 0.85), pos2(c.x + h * 0.3, c.y - h * 0.85)], st);
            painter.rect_stroke(
                Rect::from_min_max(pos2(c.x - h * 0.58, c.y - h * 0.45), pos2(c.x + h * 0.58, c.y + h * 0.85)),
                CornerRadius::same(2),
                st,
                StrokeKind::Middle,
            );
        }
        Icon::Edit => {
            painter.line_segment([pos2(c.x - h * 0.75, c.y + h * 0.75), pos2(c.x + h * 0.65, c.y - h * 0.65)], st);
            painter.line_segment([pos2(c.x - h * 0.75, c.y + h * 0.75), pos2(c.x - h * 0.2, c.y + h * 0.62)], st);
            painter.line_segment([pos2(c.x + h * 0.45, c.y - h * 0.45), pos2(c.x + h * 0.8, c.y - h * 0.8)], Stroke::new(2.2_f32, color));
        }
        Icon::Close => {
            painter.line_segment([pos2(c.x - h * 0.65, c.y - h * 0.65), pos2(c.x + h * 0.65, c.y + h * 0.65)], st);
            painter.line_segment([pos2(c.x - h * 0.65, c.y + h * 0.65), pos2(c.x + h * 0.65, c.y - h * 0.65)], st);
        }
    }
}

pub fn category_button(
    ui: &mut Ui,
    size: Vec2,
    name: &str,
    color: Color32,
    selected: bool,
    p: &Palette,
    radius: u8,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let bg = if selected {
        alpha(p.accent, 40)
    } else if resp.hovered() {
        mix(p.elevated, p.ink, 0.06)
    } else {
        p.elevated
    };
    let stroke = if selected {
        Stroke::new(1.2_f32, p.accent)
    } else {
        Stroke::new(1.0_f32, p.border)
    };
    let painter = ui.painter_at(rect);
    painter.rect(rect, CornerRadius::same(radius), bg, stroke, StrokeKind::Inside);
    painter.circle_filled(pos2(rect.left() + 15.0, rect.center().y), 4.5, color);
    painter.text(
        pos2(rect.left() + 26.0, rect.center().y),
        Align2::LEFT_CENTER,
        name,
        FontId::new(11.5, if selected { bold() } else { prop() }),
        if selected { p.ink } else { p.muted },
    );
    resp
}

pub fn switch(ui: &mut Ui, on: bool, p: &Palette) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(44.0, 24.0), Sense::click());
    let track = if on { p.accent } else { if p.dark { p.border } else { hex("#CBD5E1") } };
    ui.painter().rect_filled(rect, CornerRadius::same(12), track);
    let cx = if on { rect.right() - 12.0 } else { rect.left() + 12.0 };
    ui.painter().circle_filled(pos2(cx, rect.center().y), 9.0, Color32::WHITE);
    resp
}

pub fn stat_cell(ui: &mut Ui, width: f32, caption: &str, value: &str, color: Color32, p: &Palette, value_size: f32) {
    ui.allocate_ui_with_layout(vec2(width, 44.0), egui::Layout::top_down(egui::Align::Min), |ui| {
        ui.set_width(width);
        label(ui, caption, 9.5, p.muted, prop());
        ui.add_space(1.0);
        ui.add(egui::Label::new(egui::RichText::new(value).font(FontId::new(value_size, mono())).color(color)).truncate());
    });
}

pub fn meta_pair(ui: &mut Ui, key: &str, value: &str, color: Color32, p: &Palette) {
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        label(ui, value, 11.0, color, mono());
        label(ui, key, 9.5, p.muted, prop());
    });
}

pub fn signed_compact(net: i64) -> String {
    if net > 0 {
        format!("+{}", defisit_harian::format::format_compact_axis(net))
    } else {
        defisit_harian::format::format_compact_axis(net)
    }
}

pub fn category_color(categories: &[Category], cat: &Category) -> Color32 {
    let _ = categories;
    hex(&cat.color_hex)
}
