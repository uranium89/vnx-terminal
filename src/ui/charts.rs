use crate::fireant::HistoryRow;
use crate::i18n::{fmt_vnd, tr};
use crate::signals::sma_series;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::symbols::Marker;
use ratatui::text::Span;
use ratatui::widgets::{Axis, Block, Borders, Chart, Dataset, GraphType, Paragraph, Widget};
use ratatui::Frame;

pub fn render_price_preview(
    frame: &mut Frame,
    area: Rect,
    lang: &str,
    symbol: &str,
    rows: Option<&[HistoryRow]>,
) {
    if symbol.is_empty() {
        let p = Paragraph::new(tr(lang, "no_data"))
            .block(Block::default().borders(Borders::ALL));
        frame.render_widget(p, area);
        return;
    }

    let Some(rows) = rows else {
        let p = Paragraph::new(format!("{symbol} · {}", tr(lang, "loading")))
            .block(Block::default().borders(Borders::ALL));
        frame.render_widget(p, area);
        return;
    };

    if rows.is_empty() {
        let p = Paragraph::new(format!("{symbol} · {}", tr(lang, "no_data")))
            .block(Block::default().borders(Borders::ALL));
        frame.render_widget(p, area);
        return;
    }

    let prices: Vec<f64> = rows.iter().map(|r| r.close).collect();
    let min_p = prices.iter().copied().fold(f64::INFINITY, f64::min);
    let max_p = prices.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let pad = ((max_p - min_p) * 0.1).max(100.0);
    let lo = (min_p - pad).max(0.0);
    let hi = max_p + pad;
    let last = *prices.last().unwrap_or(&0.0);
    let first = *prices.first().unwrap_or(&0.0);
    let color = if last >= first {
        Color::Green
    } else {
        Color::Red
    };

    let data: Vec<(f64, f64)> = prices
        .iter()
        .enumerate()
        .map(|(i, &p)| (i as f64, p))
        .collect();

    let first_date = rows.first().map(|r| &r.date[5.min(r.date.len())..]).unwrap_or("");
    let mid_date = rows
        .get(rows.len() / 2)
        .map(|r| &r.date[5.min(r.date.len())..])
        .unwrap_or("");
    let last_date = rows.last().map(|r| &r.date[5.min(r.date.len())..]).unwrap_or("");

    let title = format!(" {symbol} · {} · {} ₫ ", tr(lang, "preview"), fmt_vnd(last));
    let dataset = Dataset::default()
        .marker(Marker::Braille)
        .graph_type(GraphType::Line)
        .style(Style::default().fg(color))
        .data(&data);

    let x_max = (rows.len().saturating_sub(1) as f64).max(1.0);
    let chart = Chart::new(vec![dataset])
        .block(
            Block::default()
                .title(Span::styled(
                    title,
                    Style::default().fg(color).add_modifier(Modifier::BOLD),
                ))
                .borders(Borders::ALL),
        )
        .x_axis(
            Axis::default()
                .bounds([0.0, x_max])
                .labels(vec![
                    Span::raw(first_date.to_string()),
                    Span::raw(mid_date.to_string()),
                    Span::raw(last_date.to_string()),
                ]),
        )
        .y_axis(
            Axis::default()
                .bounds([lo, hi])
                .labels(vec![
                    Span::raw(fmt_vnd(lo)),
                    Span::raw(fmt_vnd((lo + hi) / 2.0)),
                    Span::raw(fmt_vnd(hi)),
                ]),
        );

    frame.render_widget(chart, area);
}

/// Crisp custom Unicode candlestick chart with half-block precision and MA20/MA50 overlay.
pub struct CandlestickChart<'a> {
    pub rows: &'a [HistoryRow],
    pub title: &'a str,
}

impl<'a> Widget for CandlestickChart<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let block = Block::default()
            .title(Span::styled(
                format!(" {} ", self.title),
                Style::default().add_modifier(Modifier::BOLD),
            ))
            .borders(Borders::ALL);
        let inner = block.inner(area);
        block.render(area, buf);

        if inner.width < 12 || inner.height < 5 || self.rows.is_empty() {
            let msg = if self.rows.is_empty() { "—" } else { "" };
            buf.set_string(inner.x, inner.y, msg, Style::default().fg(Color::DarkGray));
            return;
        }

        let y_axis_w: u16 = 9;
        let x_axis_h: u16 = 1;
        let plot_w = inner.width.saturating_sub(y_axis_w) as usize;
        let plot_h = inner.height.saturating_sub(x_axis_h) as usize;
        if plot_w == 0 || plot_h == 0 {
            return;
        }

        // Compute MA20 and MA50 across full history before slicing visible window
        let closes: Vec<f64> = self.rows.iter().map(|r| r.close).collect();
        let ma20_all = sma_series(&closes, 20);
        let ma50_all = sma_series(&closes, 50);

        let start = self.rows.len().saturating_sub(plot_w);
        let vis = &self.rows[start..];
        let ma20 = &ma20_all[start..];
        let ma50 = &ma50_all[start..];

        let mut lo = vis.iter().map(|r| r.low).fold(f64::INFINITY, f64::min);
        let mut hi = vis.iter().map(|r| r.high).fold(f64::NEG_INFINITY, f64::max);
        for v in ma20.iter().chain(ma50.iter()).flatten() {
            lo = lo.min(*v);
            hi = hi.max(*v);
        }
        if !lo.is_finite() || !hi.is_finite() {
            return;
        }
        let span = (hi - lo).max(1.0);
        lo -= span * 0.04;
        hi += span * 0.04;
        let total_span = (hi - lo).max(1.0);

        // Helper: price -> sub-row coordinate in [0, plot_h * 2 - 1] (0 = top, bottom = max)
        let sub_h = (plot_h * 2) as f64;
        let to_sub_y = |price: f64| -> usize {
            let norm = ((hi - price) / total_span).clamp(0.0, 1.0);
            ((norm * (sub_h - 1.0)).round() as usize).min(plot_h * 2 - 1)
        };

        // Subtle horizontal grid + Y-axis labels
        let y_ticks = (plot_h / 3).clamp(2, 5);
        for t in 0..=y_ticks {
            let row_idx = if y_ticks == 0 {
                0
            } else {
                t * (plot_h - 1) / y_ticks
            };
            let price = hi - (row_idx as f64 / (plot_h.max(1) - 1).max(1) as f64) * total_span;
            let y = inner.y + row_idx as u16;
            for x in inner.x..inner.x + plot_w as u16 {
                buf[(x, y)].set_symbol("·").set_style(Style::default().fg(Color::Rgb(50, 50, 60)));
            }
            let lbl = format!("{:>8}", fmt_vnd(price));
            buf.set_string(
                inner.x + plot_w as u16 + 1,
                y,
                lbl,
                Style::default().fg(Color::DarkGray),
            );
        }

        // Draw candles aligned to the right edge of the plot area
        let x_offset = plot_w.saturating_sub(vis.len());
        for (i, r) in vis.iter().enumerate() {
            let x = inner.x + (x_offset + i) as u16;
            let bullish = r.close > r.open;
            let bearish = r.close < r.open;
            let color = if bullish {
                Color::Green
            } else if bearish {
                Color::Red
            } else {
                Color::Yellow
            };

            let y_high = to_sub_y(r.high);
            let y_low = to_sub_y(r.low);
            let body_top = to_sub_y(r.open.max(r.close));
            let body_bot = to_sub_y(r.open.min(r.close));

            for cell_y in 0..plot_h {
                let top_sub = cell_y * 2;
                let bot_sub = top_sub + 1;
                let in_body_top = top_sub >= body_top && top_sub <= body_bot;
                let in_body_bot = bot_sub >= body_top && bot_sub <= body_bot;
                let in_wick_top = top_sub >= y_high && top_sub <= y_low;
                let in_wick_bot = bot_sub >= y_high && bot_sub <= y_low;

                let sym = if in_body_top && in_body_bot {
                    "█"
                } else if in_body_top {
                    if in_wick_bot { "╿" } else { "▀" }
                } else if in_body_bot {
                    if in_wick_top { "╽" } else { "▄" }
                } else if in_wick_top || in_wick_bot {
                    "│"
                } else {
                    continue;
                };

                // Doji flat candle
                let sym = if (r.close - r.open).abs() < 1e-6 && body_top == body_bot && (top_sub == body_top || bot_sub == body_top) {
                    "─"
                } else {
                    sym
                };

                buf[(x, inner.y + cell_y as u16)]
                    .set_symbol(sym)
                    .set_style(Style::default().fg(color));
            }
        }

        // Overlay MA50 (yellow) then MA20 (cyan)
        for (series, color) in [(ma50, Color::Yellow), (ma20, Color::Cyan)] {
            for (i, val) in series.iter().enumerate() {
                if let Some(p) = val {
                    let x = inner.x + (x_offset + i) as u16;
                    let cell_y = (to_sub_y(*p) / 2).min(plot_h - 1);
                    buf[(x, inner.y + cell_y as u16)]
                        .set_symbol("•")
                        .set_style(Style::default().fg(color).add_modifier(Modifier::BOLD));
                }
            }
        }

        // X-axis date labels
        let x_y = inner.y + plot_h as u16;
        let step = (plot_w / 4).max(10);
        let mut last_label_end = 0usize;
        for (i, r) in vis.iter().enumerate() {
            if i == 0 || i == vis.len() - 1 || i % step == 0 {
                let col = x_offset + i;
                let lbl = r.date.get(5..).unwrap_or(&r.date);
                if col >= last_label_end && col + lbl.len() <= plot_w {
                    buf.set_string(
                        inner.x + col as u16,
                        x_y,
                        lbl,
                        Style::default().fg(Color::DarkGray),
                    );
                    last_label_end = col + lbl.len() + 2;
                }
            }
        }
    }
}

/// Compact volume bar chart aligned 1:1 with `CandlestickChart`.
pub struct VolumeBarChart<'a> {
    pub rows: &'a [HistoryRow],
    pub title: &'a str,
}

fn fmt_short_vol(v: f64) -> String {
    if v >= 1_000_000.0 {
        format!("{:.1}M", v / 1_000_000.0)
    } else if v >= 1_000.0 {
        format!("{:.0}K", v / 1_000.0)
    } else {
        format!("{v:.0}")
    }
}

impl<'a> Widget for VolumeBarChart<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let block = Block::default()
            .title(Span::styled(
                format!(" {} ", self.title),
                Style::default().add_modifier(Modifier::BOLD),
            ))
            .borders(Borders::ALL);
        let inner = block.inner(area);
        block.render(area, buf);

        if inner.width < 12 || inner.height < 2 || self.rows.is_empty() {
            return;
        }
        let y_axis_w: u16 = 9;
        let plot_w = inner.width.saturating_sub(y_axis_w) as usize;
        let plot_h = inner.height as usize;
        if plot_w == 0 || plot_h == 0 {
            return;
        }

        let start = self.rows.len().saturating_sub(plot_w);
        let vis = &self.rows[start..];
        let max_v = vis.iter().map(|r| r.volume).fold(0.0_f64, f64::max).max(1.0);

        let top_lbl = format!("{:>8}", fmt_short_vol(max_v));
        buf.set_string(
            inner.x + plot_w as u16 + 1,
            inner.y,
            top_lbl,
            Style::default().fg(Color::DarkGray),
        );

        let blocks = ["▁", "▂", "▃", "▄", "▅", "▆", "▇", "█"];
        let x_offset = plot_w.saturating_sub(vis.len());
        for (i, r) in vis.iter().enumerate() {
            let x = inner.x + (x_offset + i) as u16;
            let color = if r.close >= r.open {
                Color::Green
            } else {
                Color::Red
            };
            let eighths = ((r.volume / max_v) * (plot_h as f64 * 8.0)).round() as usize;
            for row_from_bot in 0..plot_h {
                let y = inner.y + (plot_h - 1 - row_from_bot) as u16;
                let base = row_from_bot * 8;
                if eighths > base {
                    let level = (eighths - base).min(8) - 1;
                    buf[(x, y)]
                        .set_symbol(blocks[level])
                        .set_style(Style::default().fg(color));
                }
            }
        }
    }
}
