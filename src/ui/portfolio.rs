use crate::app::App;
use crate::i18n::{fmt_signed_vnd, fmt_vnd, tr};
use crate::ui::charts::{render_portfolio_pnl_chart, render_price_preview};
use crate::ui::split_header_body_footer;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Cell, Paragraph, Row, Table, TableState};
use ratatui::Frame;

pub fn draw(frame: &mut Frame, app: &App, area: Rect) {
    let lang = app.lang();
    let (header_area, body_area, footer_area) = split_header_body_footer(area, 2, 3);

    let header = Paragraph::new(format!(
        " {}{}",
        tr(lang, "portfolio_title"),
        if app.pf_loading {
            format!(" · {}", tr(lang, "loading"))
        } else {
            String::new()
        }
    ))
    .style(
        Style::default()
            .bg(Color::Rgb(20, 45, 80))
            .fg(Color::White)
            .add_modifier(Modifier::BOLD),
    );
    frame.render_widget(header, header_area);

    let body_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(58), Constraint::Percentage(42)])
        .split(body_area);

    let mut total_value = 0.0;
    let mut total_cost = 0.0;
    let mut total_pnl = 0.0;
    let mut unpriced = 0usize;

    let rows: Vec<Row> = app
        .holdings
        .iter()
        .map(|h| {
            let quote = app.pf_quotes.get(&h.symbol).and_then(|q| q.as_ref());
            match quote {
                None => {
                    if app.pf_quotes.contains_key(&h.symbol) {
                        unpriced += 1;
                    }
                    Row::new(vec![
                        Cell::from(h.symbol.as_str())
                            .style(Style::default().add_modifier(Modifier::BOLD)),
                        Cell::from(fmt_vnd(h.qty)),
                        Cell::from(fmt_vnd(h.avg_cost)),
                        Cell::from(tr(lang, "na")),
                        Cell::from(""),
                        Cell::from(""),
                        Cell::from(""),
                    ])
                }
                Some(q) => {
                    let value = h.qty * q.last;
                    let cost = h.qty * h.avg_cost;
                    let pnl = value - cost;
                    let pct = if cost > 0.0 { pnl / cost * 100.0 } else { 0.0 };
                    total_value += value;
                    total_cost += cost;
                    total_pnl += pnl;
                    let color = if pnl > 0.0 {
                        Color::Green
                    } else if pnl < 0.0 {
                        Color::Red
                    } else {
                        Color::White
                    };
                    Row::new(vec![
                        Cell::from(h.symbol.as_str())
                            .style(Style::default().add_modifier(Modifier::BOLD)),
                        Cell::from(fmt_vnd(h.qty)),
                        Cell::from(fmt_vnd(h.avg_cost)),
                        Cell::from(fmt_vnd(q.last)),
                        Cell::from(fmt_vnd(value)),
                        Cell::from(fmt_signed_vnd(pnl)).style(Style::default().fg(color)),
                        Cell::from(format!("{pct:+.2}%")).style(Style::default().fg(color)),
                    ])
                }
            }
        })
        .collect();

    let header_cells = [
        "col_symbol",
        "col_qty",
        "col_avg",
        "col_last",
        "col_value",
        "col_pnl",
        "col_pct",
    ]
    .into_iter()
    .map(|k| {
        Cell::from(tr(lang, k)).style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )
    });

    let table = Table::new(
        rows,
        [
            Constraint::Length(10),
            Constraint::Length(10),
            Constraint::Length(12),
            Constraint::Length(12),
            Constraint::Length(16),
            Constraint::Length(15),
            Constraint::Min(10),
        ],
    )
    .header(Row::new(header_cells).height(1))
    .block(Block::default().borders(Borders::ALL))
    .row_highlight_style(
        Style::default()
            .bg(Color::Rgb(40, 60, 90))
            .add_modifier(Modifier::BOLD),
    )
    .highlight_symbol("▸ ");

    let mut state = TableState::default();
    if !app.holdings.is_empty() {
        state.select(Some(app.pf_selected.min(app.holdings.len() - 1)));
    }
    frame.render_stateful_widget(table, body_chunks[0], &mut state);

    let chart_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(58), Constraint::Percentage(42)])
        .split(body_chunks[1]);

    render_portfolio_pnl_chart(
        frame,
        chart_chunks[0],
        lang,
        app.pf_range_days,
        app.pf_history_loading,
        &app.pf_history,
    );

    let sel_sym = app
        .holdings
        .get(app.pf_selected)
        .map(|h| h.symbol.as_str())
        .unwrap_or("");
    let preview_rows = app.preview_cache.get(sel_sym).map(|(_, r)| r.as_slice());
    render_price_preview(frame, chart_chunks[1], lang, sel_sym, preview_rows);

    let summary_line = if app.holdings.is_empty() {
        Line::from(format!(" {}", tr(lang, "portfolio_empty")))
    } else {
        let pct = if total_cost > 0.0 {
            total_pnl / total_cost * 100.0
        } else {
            0.0
        };
        let color = if total_pnl > 0.0 {
            Color::Green
        } else if total_pnl < 0.0 {
            Color::Red
        } else {
            Color::White
        };
        let mut spans = vec![
            Span::styled(
                format!(" {}: ", tr(lang, "total")),
                Style::default().add_modifier(Modifier::BOLD),
            ),
            Span::raw(format!("{} ₫  ·  ", fmt_vnd(total_value))),
            Span::styled(
                format!("{} ₫ ({pct:+.2}%)", fmt_signed_vnd(total_pnl)),
                Style::default().fg(color).add_modifier(Modifier::BOLD),
            ),
        ];
        if unpriced > 0 {
            let note = if lang == "en" {
                format!("  ·  Excludes {unpriced} unpriced")
            } else {
                format!("  ·  Chưa tính {unpriced} mã thiếu giá")
            };
            spans.push(Span::styled(note, Style::default().fg(Color::Yellow)));
        }
        Line::from(spans)
    };

    let footer = Paragraph::new(vec![
        summary_line,
        Line::from(Span::styled(
            format!(" {}", tr(lang, "position_keys")),
            Style::default().fg(Color::DarkGray),
        )),
    ])
    .block(Block::default().borders(Borders::TOP));
    frame.render_widget(footer, footer_area);
}
