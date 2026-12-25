use crate::config::Holding;
use crate::fireant::HistoryRow;
use crate::i18n::{fmt_signed_vnd, fmt_vnd, tr};
use crate::signals::sma_series;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::symbols::Marker;
use ratatui::text::Span;
use ratatui::widgets::{Axis, Block, Borders, Chart, Dataset, GraphType, Paragraph, Widget};
use ratatui::Frame;
use std::collections::{BTreeSet, HashMap};

/// Compute daily unrealized P&L (VND) for current holdings using historical closes.
/// Uses forward-fill across the union of trading dates and emits points once every
/// holding with available history has a price.
pub fn compute_pnl_curve(
    holdings: &[Holding],
    histories: &HashMap<String, Vec<HistoryRow>>,
) -> Vec<(String, f64)> {
    let active: Vec<(&Holding, HashMap<&str, f64>)> = holdings
        .iter()
        .filter_map(|h| {
            let rows = histories.get(&h.symbol)?;
            if rows.is_empty() {
                return None;
            }
            let by_date: HashMap<&str, f64> =
                rows.iter().map(|r| (r.date.as_str(), r.close)).collect();
            Some((h, by_date))
        })
        .collect();
    if active.is_empty() {
        return Vec::new();
    }

    let mut dates: BTreeSet<&str> = BTreeSet::new();
    for (_, by_date) in &active {
        for &d in by_date.keys() {
            dates.insert(d);
        }
    }

    let total_cost: f64 = active.iter().map(|(h, _)| h.qty * h.avg_cost).sum();
    let mut last_close: Vec<Option<f64>> = vec![None; active.len()];
    let mut out = Vec::new();

    for date in dates {
        for (i, (_, by_date)) in active.iter().enumerate() {
            if let Some(&c) = by_date.get(date) {
                last_close[i] = Some(c);
            }
        }
        if last_close.iter().all(|c| c.is_some()) {
            let value: f64 = active
                .iter()
                .zip(last_close.iter())
                .map(|((h, _), c)| h.qty * c.unwrap_or(0.0))
                .sum();
            out.push((date.to_string(), value - total_cost));
        }
    }
    out
}

fn fmt_short_vnd(v: f64) -> String {
    let abs = v.abs();
    let sign = if v < 0.0 { "-" } else if v > 0.0 { "+" } else { "" };
    if abs >= 1_000_000_000.0 {
        format!("{sign}{:.1}B", abs / 1_000_000_000.0)
    } else if abs >= 1_000_000.0 {
        format!("{sign}{:.1}M", abs / 1_000_000.0)
    } else if abs >= 1_000.0 {
        format!("{sign}{:.0}K", abs / 1_000.0)
    } else {
        format!("{sign}{abs:.0}")
    }
}

pub fn render_portfolio_pnl_chart(
    frame: &mut Frame,
    area: Rect,
    lang: &str,
    range_days: i64,
    loading: bool,
    curve: &[(String, f64)],
) {
    let range_lbl = match range_days {
        90 => "3M",
        180 => "6M",
        _ => "12M",
    };
    let base_title = format!(" {} ({range_lbl}) ", tr(lang, "pf_pnl_chart"));

    if loading && curve.is_empty() {
        let p = Paragraph::new(tr(lang, "loading"))
            .block(Block::default().title(base_title).borders(Borders::ALL));
        frame.render_widget(p, area);
        return;
    }
    if curve.is_empty() {
        let p = Paragraph::new(tr(lang, "no_data"))
            .block(Block::default().title(base_title).borders(Borders::ALL));
        frame.render_widget(p, area);
        return;
    }

    let min_v = curve.iter().map(|(_, v)| *v).fold(f64::INFINITY, f64::min);
    let max_v = curve.iter().map(|(_, v)| *v).fold(f64::NEG_INFINITY, f64::max);
    let min_y = min_v.min(0.0);
    let max_y = max_v.max(0.0);
    let pad = ((max_y - min_y) * 0.1).max(1_000.0);
    let lo = min_y - pad;
    let hi = max_y + pad;

    let last = curve.last().map(|(_, v)| *v).unwrap_or(0.0);
    let color = if last >= 0.0 {
        Color::Green
    } else {
        Color::Red
    };
    let x_max = (curve.len().saturating_sub(1) as f64).max(1.0);

    let data: Vec<(f64, f64)> = curve
        .iter()
        .enumerate()
        .map(|(i, (_, v))| (i as f64, *v))
        .collect();
    let zero_line = [(0.0, 0.0), (x_max, 0.0)];

    let mut datasets = vec![Dataset::default()
        .marker(Marker::Braille)
        .graph_type(GraphType::Line)
        .style(Style::default().fg(Color::DarkGray))
        .data(&zero_line)];
    datasets.push(
        Dataset::default()
            .marker(Marker::Braille)
            .graph_type(GraphType::Line)
            .style(Style::default().fg(color))
            .data(&data),
    );

    let fmt_date: fn(&str) -> &str = if range_days >= 365 {
        |d| d.get(..7).unwrap_or(d)
    } else {
        |d| d.get(5..).unwrap_or(d)
    };
    let first_date = curve.first().map(|(d, _)| fmt_date(d)).unwrap_or("");
    let mid_date = curve.get(curve.len() / 2).map(|(d, _)| fmt_date(d)).unwrap_or("");
    let last_date = curve.last().map(|(d, _)| fmt_date(d)).unwrap_or("");

    let title = format!(
        " {} ({range_lbl}) · {} ₫{} ",
        tr(lang, "pf_pnl_chart"),
        fmt_signed_vnd(last),
        if loading { " …" } else { "" }
    );

    let chart = Chart::new(datasets)
        .block(
            Block::default()
                .title(Span::styled(
                    title,
                    Style::default().fg(color).add_modifier(Modifier::BOLD),
                ))
                .borders(Borders::ALL),
        )
        .x_axis(Axis::default().bounds([0.0, x_max]).labels(vec![
            Span::raw(first_date.to_string()),
            Span::raw(mid_date.to_string()),
            Span::raw(last_date.to_string()),
        ]))
        .y_axis(Axis::default().bounds([lo, hi]).labels(vec![
            Span::raw(fmt_short_vnd(lo)),
            Span::raw("0".to_string()),
            Span::raw(fmt_short_vnd(hi)),
        ]));

    frame.render_widget(chart, area);
}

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

#[cfg(test)]
mod tests {
    use super::*;

    fn row(symbol: &str, date: &str, close: f64) -> HistoryRow {
        HistoryRow {
            symbol: symbol.into(),
            date: date.into(),
            open: close,
            high: close,
            low: close,
            close,
            basic: close,
            volume: 100.0,
            foreign_buy_value: 0.0,
            foreign_sell_value: 0.0,
            prop_net: None,
        }
    }

    #[test]
    fn test_compute_pnl_curve_forward_fill_and_start() {
        let holdings = vec![
            Holding {
                symbol: "FPT".into(),
                qty: 100.0,
                avg_cost: 40_000.0,
            },
            Holding {
                symbol: "VCB".into(),
                qty: 200.0,
                avg_cost: 30_000.0,
            },
        ];
        let mut histories = HashMap::new();
        histories.insert(
            "FPT".into(),
            vec![
                row("FPT", "2026-12-01", 41_000.0),
                row("FPT", "2026-12-02", 42_000.0),
                // 2026-12-03 missing -> forward-fills 42,000
                row("FPT", "2026-12-04", 43_000.0),
            ],
        );
        histories.insert(
            "VCB".into(),
            vec![
                // VCB starts 2026-12-02 -> 2026-12-01 skipped
                row("VCB", "2026-12-02", 31_000.0),
                row("VCB", "2026-12-03", 29_500.0),
                row("VCB", "2026-12-04", 30_000.0),
            ],
        );

        let curve = compute_pnl_curve(&holdings, &histories);
        assert_eq!(curve.len(), 3);
        // Cost = 100*40k + 200*30k = 10M
        // 12-02: 100*42k + 200*31k = 10.4M -> +400k
        assert_eq!(curve[0], ("2026-12-02".into(), 400_000.0));
        // 12-03: 100*42k (ff) + 200*29.5k = 10.1M -> +100k
        assert_eq!(curve[1], ("2026-12-03".into(), 100_000.0));
        // 12-04: 100*43k + 200*30k = 10.3M -> +300k
        assert_eq!(curve[2], ("2026-12-04".into(), 300_000.0));
    }
}
