use crate::widgets::{alpha, bold, hex, mix, mono, prop, Palette};
use defisit_harian::charts::compute_moving_average;
use defisit_harian::format::{
    format_compact_axis, format_date_axis, format_date_short_with_year, format_idr,
};
use defisit_harian::types::{AreaPoint, OhlcCandle};
use eframe::egui::{
    self, pos2, vec2, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui,
};

const LEGEND_H: f32 = 32.0;

fn y_of(value: f64, lo: f64, hi: f64, rect: Rect) -> f32 {
    let span = (hi - lo).max(f64::EPSILON);
    rect.bottom() - (((value - lo) / span) as f32) * rect.height()
}

fn dashed_line(painter: &egui::Painter, a: Pos2, b: Pos2, stroke: Stroke) {
    let d = b - a;
    let len = d.length();
    if len <= 0.1 {
        return;
    }
    let dir = d / len;
    let mut t = 0.0_f32;
    while t < len {
        let t2 = (t + 4.0).min(len);
        painter.line_segment([a + dir * t, a + dir * t2], stroke);
        t += 8.0;
    }
}

fn smooth_curve(points: &[Pos2], steps: usize) -> Vec<Pos2> {
    if points.len() < 3 {
        return points.to_vec();
    }
    let mut out = Vec::with_capacity((points.len() - 1) * steps + 1);
    for i in 0..points.len() - 1 {
        let p0 = if i == 0 { points[0] } else { points[i - 1] };
        let p1 = points[i];
        let p2 = points[i + 1];
        let p3 = if i + 2 < points.len() { points[i + 2] } else { points[points.len() - 1] };
        for s in 0..steps {
            let t = s as f32 / steps as f32;
            let t2 = t * t;
            let t3 = t2 * t;
            let x = 0.5
                * (2.0 * p1.x
                    + (-p0.x + p2.x) * t
                    + (2.0 * p0.x - 5.0 * p1.x + 4.0 * p2.x - p3.x) * t2
                    + (-p0.x + 3.0 * p1.x - 3.0 * p2.x + p3.x) * t3);
            let y = 0.5
                * (2.0 * p1.y
                    + (-p0.y + p2.y) * t
                    + (2.0 * p0.y - 5.0 * p1.y + 4.0 * p2.y - p3.y) * t2
                    + (-p0.y + 3.0 * p1.y - 3.0 * p2.y + p3.y) * t3);
            out.push(pos2(x, y));
        }
    }
    if let Some(last) = points.last() {
        out.push(*last);
    }
    out
}

fn axis_pill(painter: &egui::Painter, rect: Rect, text: &str, bg: Color32, fg: Color32, radius: u8) {
    painter.rect_filled(rect, CornerRadius::same(radius), bg);
    painter.text(rect.center(), Align2::CENTER_CENTER, text, FontId::new(9.5, mono()), fg);
}

fn draw_tooltip(
    painter: &egui::Painter,
    bounds: Rect,
    anchor: Pos2,
    lines: &[(String, Color32)],
    p: &Palette,
    radius: u8,
) {
    let font = FontId::new(10.0, mono());
    let line_h = 14.5;
    let mut w = 110.0_f32;
    for (text, color) in lines {
        let g = painter.layout_no_wrap(text.clone(), font.clone(), *color);
        w = w.max(g.size().x + 16.0);
    }
    let h = lines.len() as f32 * line_h + 10.0;
    let mut x = anchor.x + 14.0;
    let mut y = anchor.y + 14.0;
    if x + w > bounds.right() {
        x = anchor.x - w - 14.0;
    }
    if y + h > bounds.bottom() {
        y = anchor.y - h - 14.0;
    }
    x = x.max(bounds.left() + 2.0);
    y = y.max(bounds.top() + 2.0);
    let rect = Rect::from_min_size(pos2(x, y), vec2(w, h));
    painter.rect(
        rect,
        CornerRadius::same(radius.min(8)),
        alpha(p.surface, 245),
        Stroke::new(1.0_f32, p.border),
        StrokeKind::Inside,
    );
    let mut ty = rect.top() + 7.0;
    for (text, color) in lines {
        painter.text(pos2(rect.left() + 8.0, ty), Align2::LEFT_TOP, text, font.clone(), *color);
        ty += line_h;
    }
}

pub fn draw_chart(
    ui: &mut Ui,
    p: &Palette,
    candle_mode: bool,
    area: &[AreaPoint],
    candles: &[OhlcCandle],
    zoom: &mut f32,
    pan: &mut f32,
    show: (bool, bool, bool, bool),
    ma_colors: (Color32, Color32, Color32),
) {
    let legend_h = if candle_mode { LEGEND_H } else { 0.0 };
    let plot_h = if candle_mode { 300.0 } else { 240.0 };
    let total_w = ui.available_width().max(200.0);
    let (outer, resp) = ui.allocate_exact_size(vec2(total_w, legend_h + plot_h), Sense::click_and_drag());
    let painter = ui.painter_at(outer);

    let legend_rect = Rect::from_min_size(outer.min, vec2(outer.width(), legend_h));
    let plot_rect = Rect::from_min_size(pos2(outer.left(), outer.top() + legend_h), vec2(outer.width(), plot_h));
    let axis_w = 48.0;
    let time_h = 18.0;
    let chart_rect = Rect::from_min_max(
        plot_rect.min,
        pos2(plot_rect.right() - axis_w, plot_rect.bottom() - time_h),
    );
    if chart_rect.width() < 30.0 || chart_rect.height() < 30.0 {
        return;
    }

    let n = if candle_mode { candles.len() } else { area.len() };
    if n == 0 {
        painter.text(plot_rect.center(), Align2::CENTER_CENTER, "Belum ada data grafik", FontId::new(12.0, prop()), p.muted);
        return;
    }

    // Interactions: wheel/pinch zoom, drag pan, double-click reset.
    let hovered = resp.hovered();
    let scroll = if hovered { ui.input(|i| i.smooth_scroll_delta.y) } else { 0.0 };
    if scroll.abs() > 0.1 {
        let factor = (scroll * 0.0025).exp();
        *zoom = (*zoom * factor).clamp(1.0, 12.0);
        ui.input_mut(|i| i.smooth_scroll_delta.y = 0.0);
    }
    let pinch = if hovered { ui.input(|i| i.zoom_delta()) } else { 1.0 };
    if (pinch - 1.0).abs() > 0.001 {
        *zoom = (*zoom * pinch).clamp(1.0, 12.0);
    }
    if resp.dragged() && *zoom > 1.0 {
        let dx = resp.drag_delta().x;
        *pan = (*pan - dx / chart_rect.width()).clamp(0.0, 1.0);
    }
    if resp.double_clicked() {
        *zoom = 1.0;
        *pan = 0.0;
    }
    if *zoom <= 1.001 {
        *pan = 0.0;
    }

    let vis = ((n as f32 / *zoom).ceil() as usize).clamp(3.min(n), n);
    let max_start = n - vis;
    let start = ((max_start as f32) * (1.0 - *pan).clamp(0.0, 1.0)).round() as usize;
    let end = (start + vis).min(n);
    let vis = end - start;
    let slot = chart_rect.width() / vis as f32;

    // Visible range & price domain.
    let (lo, hi) = if candle_mode {
        let mut lo = i64::MAX;
        let mut hi = i64::MIN;
        for c in &candles[start..end] {
            lo = lo.min(c.low);
            hi = hi.max(c.high);
        }
        (lo as f64, hi as f64)
    } else {
        let mut lo = i64::MAX;
        let mut hi = i64::MIN;
        for pt in &area[start..end] {
            lo = lo.min(pt.value);
            hi = hi.max(pt.value);
        }
        (lo as f64, hi as f64)
    };
    let (lo, hi) = if (hi - lo).abs() < 1.0 {
        let mid = (hi + lo) * 0.5;
        let pad = (mid.abs() * 0.03).max(1.0);
        (mid - pad, mid + pad)
    } else {
        let pad = (hi - lo) * 0.08;
        (lo - pad, hi + pad)
    };

    let show_vol = candle_mode && show.3;
    let price_rect = if show_vol {
        Rect::from_min_max(
            chart_rect.min,
            pos2(chart_rect.right(), chart_rect.top() + chart_rect.height() * 0.74),
        )
    } else {
        chart_rect
    };
    let vol_rect = if show_vol {
        let top = price_rect.bottom() + 6.0;
        Rect::from_min_max(pos2(chart_rect.left(), top), chart_rect.max)
    } else {
        Rect::NOTHING
    };

    let x_of = |idx: usize| -> f32 { chart_rect.left() + (idx - start) as f32 * slot + slot * 0.5 };

    // Grid + price axis labels.
    let grid_stroke = Stroke::new(1.0_f32, p.chart_grid);
    let axis_font = FontId::new(9.5, mono());
    for k in 0..=4 {
        let t = k as f32 / 4.0;
        let val = hi - (hi - lo) * t as f64;
        let y = y_of(val, lo, hi, price_rect);
        painter.line_segment([pos2(chart_rect.left(), y), pos2(chart_rect.right(), y)], grid_stroke);
        painter.text(
            pos2(chart_rect.right() + 4.0, y),
            Align2::LEFT_CENTER,
            format_compact_axis(val as i64),
            axis_font.clone(),
            p.muted,
        );
    }
    for k in 0..=3 {
        let t = k as f32 / 3.0;
        let idx = start + ((vis.saturating_sub(1)) as f32 * t).round() as usize;
        let idx = idx.min(end - 1);
        let x = x_of(idx);
        painter.line_segment([pos2(x, chart_rect.top()), pos2(x, chart_rect.bottom())], grid_stroke);
        let ms = if candle_mode { candles[idx].time_sec * 1000 } else { area[idx].time_sec * 1000 };
        let txt = format_date_axis(ms);
        let tx = x.clamp(chart_rect.left() + 18.0, chart_rect.right() - 18.0);
        painter.text(pos2(tx, chart_rect.bottom() + 4.0), Align2::CENTER_TOP, txt, axis_font.clone(), p.muted);
    }

    let cpainter = ui.painter_at(chart_rect);
    let ma7 = if candle_mode { compute_moving_average(candles, 7) } else { Vec::new() };
    let ma25 = if candle_mode { compute_moving_average(candles, 25) } else { Vec::new() };
    let ma99 = if candle_mode { compute_moving_average(candles, 99) } else { Vec::new() };

    if candle_mode {
        // Volume pane.
        if show_vol {
            let max_vol = candles[start..end].iter().map(|c| c.volume).max().unwrap_or(0).max(1);
            let bw = (slot * 0.62).clamp(1.5, 12.0);
            for idx in start..end {
                let c = &candles[idx];
                let x = x_of(idx);
                let h = (c.volume as f32 / max_vol as f32) * (vol_rect.height() - 2.0);
                let col = if c.close >= c.open { p.positive } else { p.negative };
                let r = Rect::from_min_max(pos2(x - bw * 0.5, vol_rect.bottom() - h), pos2(x + bw * 0.5, vol_rect.bottom()));
                cpainter.rect_filled(r, CornerRadius::same(0), alpha(col, 150));
            }
            cpainter.line_segment(
                [pos2(chart_rect.left(), vol_rect.top() - 3.0), pos2(chart_rect.right(), vol_rect.top() - 3.0)],
                Stroke::new(1.0_f32, alpha(p.border, 140)),
            );
        }

        // Moving average overlays.
        let draw_ma = |vals: &[Option<f64>], color: Color32| {
            let mut pts: Vec<Pos2> = Vec::new();
            for idx in start..end {
                match vals.get(idx).copied().flatten() {
                    Some(v) => pts.push(pos2(x_of(idx), y_of(v, lo, hi, price_rect))),
                    None => {
                        if pts.len() >= 2 {
                            cpainter.add(Shape::line(pts.clone(), Stroke::new(1.4_f32, color)));
                        }
                        pts.clear();
                    }
                }
            }
            if pts.len() >= 2 {
                cpainter.add(Shape::line(pts, Stroke::new(1.4_f32, color)));
            }
        };
        if show.0 {
            draw_ma(&ma7, ma_colors.0);
        }
        if show.1 {
            draw_ma(&ma25, ma_colors.1);
        }
        if show.2 {
            draw_ma(&ma99, ma_colors.2);
        }

        // Candles.
        let bw = (slot * 0.62).clamp(2.0, 14.0);
        for idx in start..end {
            let c = &candles[idx];
            let x = x_of(idx);
            let up = c.close >= c.open;
            let col = if up { p.positive } else { p.negative };
            let yh = y_of(c.high as f64, lo, hi, price_rect);
            let yl = y_of(c.low as f64, lo, hi, price_rect);
            cpainter.line_segment([pos2(x, yh), pos2(x, yl)], Stroke::new(1.1_f32, col));
            let yo = y_of(c.open as f64, lo, hi, price_rect);
            let yc = y_of(c.close as f64, lo, hi, price_rect);
            let top = yo.min(yc);
            let bottom = yo.max(yc).max(top + 1.4);
            let body = Rect::from_min_max(pos2(x - bw * 0.5, top), pos2(x + bw * 0.5, bottom));
            cpainter.rect_filled(body, CornerRadius::same(0), col);
        }
    } else {
        // Area spline + vertical gradient fill.
        let pts: Vec<Pos2> = (start..end)
            .map(|idx| pos2(x_of(idx), y_of(area[idx].value as f64, lo, hi, price_rect)))
            .collect();
        let curve = smooth_curve(&pts, 10);
        if curve.len() >= 2 {
            let mut mesh = egui::epaint::Mesh::default();
            let top_col = alpha(p.accent, 88);
            let bottom_col = alpha(p.accent, 4);
            for pt in &curve {
                mesh.colored_vertex(*pt, top_col);
                mesh.colored_vertex(pos2(pt.x, price_rect.bottom()), bottom_col);
            }
            for i in 0..curve.len() - 1 {
                let a = (i * 2) as u32;
                mesh.add_triangle(a, a + 1, a + 3);
                mesh.add_triangle(a, a + 3, a + 2);
            }
            cpainter.add(Shape::mesh(mesh));
            cpainter.add(Shape::line(curve.clone(), Stroke::new(2.2_f32, p.accent)));
        }
        if let Some(last) = pts.last() {
            cpainter.circle_filled(*last, 3.5, p.accent);
            cpainter.circle_stroke(*last, 3.5, Stroke::new(2.0_f32, p.surface));
        }
    }

    // Crosshair + hover index.
    let hover = resp.hover_pos().filter(|q| chart_rect.contains(*q));
    let hovered_idx = hover.map(|q| {
        let rel = ((q.x - chart_rect.left()) / slot).floor().max(0.0) as usize;
        (start + rel).min(end - 1)
    });

    // Legend strip above the chart (candles only).
    if candle_mode {
        let legend_idx = hovered_idx.unwrap_or(end - 1);
        let y1 = legend_rect.top() + 8.0;
        let y2 = legend_rect.top() + 23.0;
        let mut x = legend_rect.left();
        let legend_font = FontId::new(10.0, mono());
        if show.0 {
            let r = painter.text(pos2(x, y1), Align2::LEFT_CENTER, "MA(7)", legend_font.clone(), ma_colors.0);
            let v = ma7.get(legend_idx).copied().flatten();
            let txt = v.map(|v| format_compact_axis(v.round() as i64)).unwrap_or_else(|| "--".to_owned());
            let r2 = painter.text(pos2(r.right() + 3.0, y1), Align2::LEFT_CENTER, txt, legend_font.clone(), ma_colors.0);
            x = r2.right() + 9.0;
        }
        if show.1 {
            let r = painter.text(pos2(x, y1), Align2::LEFT_CENTER, "MA(25)", legend_font.clone(), ma_colors.1);
            let v = ma25.get(legend_idx).copied().flatten();
            let txt = v.map(|v| format_compact_axis(v.round() as i64)).unwrap_or_else(|| "--".to_owned());
            let r2 = painter.text(pos2(r.right() + 3.0, y1), Align2::LEFT_CENTER, txt, legend_font.clone(), ma_colors.1);
            x = r2.right() + 9.0;
        }
        if show.2 {
            let r = painter.text(pos2(x, y1), Align2::LEFT_CENTER, "MA(99)", legend_font.clone(), ma_colors.2);
            let v = ma99.get(legend_idx).copied().flatten();
            let txt = v.map(|v| format_compact_axis(v.round() as i64)).unwrap_or_else(|| "--".to_owned());
            let r2 = painter.text(pos2(r.right() + 3.0, y1), Align2::LEFT_CENTER, txt, legend_font.clone(), ma_colors.2);
            let _ = r2;
        }
        if !show.0 && !show.1 && !show.2 {
            painter.text(pos2(x, y1), Align2::LEFT_CENTER, "MA off", legend_font.clone(), p.muted);
        }
        let c = &candles[legend_idx];
        let mut ox = legend_rect.left();
        let dir_col = if c.close >= c.open { p.positive } else { p.negative };
        let items: [(&str, i64, Color32); 4] = [
            ("O", c.open, p.ink),
            ("H", c.high, p.ink),
            ("L", c.low, p.ink),
            ("C", c.close, dir_col),
        ];
        for (k, v, col) in items {
            let r = painter.text(pos2(ox, y2), Align2::LEFT_CENTER, k, legend_font.clone(), p.muted);
            let r2 = painter.text(
                pos2(r.right() + 2.0, y2),
                Align2::LEFT_CENTER,
                format_compact_axis(v),
                legend_font.clone(),
                col,
            );
            ox = r2.right() + 9.0;
        }
        if show_vol {
            let r = painter.text(pos2(ox, y2), Align2::LEFT_CENTER, "V", legend_font.clone(), p.muted);
            painter.text(
                pos2(r.right() + 2.0, y2),
                Align2::LEFT_CENTER,
                format_compact_axis(c.volume),
                legend_font,
                p.muted,
            );
        }
    }

    if let Some(idx) = hovered_idx {
        let q = hover.expect("hover pos present");
        let snap_x = x_of(idx);
        let cross = Stroke::new(1.0_f32, alpha(p.muted, 180));
        dashed_line(&painter, pos2(snap_x, chart_rect.top()), pos2(snap_x, chart_rect.bottom()), cross);
        let radius_axis = if p.radius_card >= 12 { 4 } else { 2 };

        if candle_mode {
            let c = &candles[idx];
            let pointer_y = q.y.clamp(price_rect.top(), price_rect.bottom());
            dashed_line(&painter, pos2(chart_rect.left(), pointer_y), pos2(chart_rect.right(), pointer_y), cross);
            let val = hi - ((pointer_y - price_rect.top()) / price_rect.height()) as f64 * (hi - lo);
            let pill_rect = Rect::from_min_size(pos2(chart_rect.right() + 2.0, pointer_y - 8.0), vec2(axis_w - 4.0, 16.0));
            axis_pill(&painter, pill_rect, &format_compact_axis(val.round() as i64), p.accent, p.accent_text, radius_axis);

            let dir_col = if c.close >= c.open { p.positive } else { p.negative };
            let date_txt = format_date_short_with_year(c.time_sec * 1000);
            let lines = vec![
                (date_txt, p.ink),
                (format!("O  {}", format_idr(c.open, true)), p.ink),
                (format!("H  {}", format_idr(c.high, true)), p.ink),
                (format!("L  {}", format_idr(c.low, true)), p.ink),
                (format!("C  {}", format_idr(c.close, true)), dir_col),
                (format!("Vol {} · {} tx", format_idr(c.volume, false), c.tx_count), p.muted),
            ];
            draw_tooltip(&painter, chart_rect, q, &lines, p, radius_axis);
        } else {
            let pt = &area[idx];
            let py = y_of(pt.value as f64, lo, hi, price_rect);
            dashed_line(&painter, pos2(chart_rect.left(), py), pos2(chart_rect.right(), py), cross);
            let pill_rect = Rect::from_min_size(pos2(chart_rect.right() + 2.0, py - 8.0), vec2(axis_w - 4.0, 16.0));
            axis_pill(&painter, pill_rect, &format_compact_axis(pt.value), p.accent, p.accent_text, radius_axis);
            let lines = vec![
                (format_date_short_with_year(pt.time_sec * 1000), p.ink),
                (format_idr(pt.value, true), p.accent),
            ];
            draw_tooltip(&painter, chart_rect, q, &lines, p, radius_axis);
        }

        // Time pill under snapped x.
        let ms = if candle_mode { candles[idx].time_sec * 1000 } else { area[idx].time_sec * 1000 };
        let txt = format_date_axis(ms);
        let tw = painter.layout_no_wrap(txt.clone(), FontId::new(9.5, mono()), p.ink).size().x + 12.0;
        let tx = snap_x.clamp(chart_rect.left() + tw * 0.5, chart_rect.right() - tw * 0.5);
        let trect = Rect::from_min_size(pos2(tx - tw * 0.5, chart_rect.bottom() + 2.0), vec2(tw, 15.0));
        axis_pill(&painter, trect, &txt, p.ink, p.bg, radius_axis);
    }

    let _ = (bold, hex, mix);
}
