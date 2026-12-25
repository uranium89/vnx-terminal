use crate::app::App;
use crate::i18n::{fmt_num, fmt_status, fmt_vnd, tr};
use crate::ui::charts::render_price_preview;
use crate::ui::split_header_body_footer;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Cell, Paragraph, Row, Table, TableState};
use ratatui::Frame;

pub fn draw(frame: &mut Frame, app: &App, area: Rect) {
    let lang = app.lang();
    let (header_area, body_area, footer_area) = split_header_body_footer(area, 2, 3);

    // Header
    let order_key = match app.wl_order {
        1 => "gainers",
        2 => "losers",
        _ => "watch_order",
    };
    let status = if app.net_error {
        tr(lang, "offline").to_string()
    } else {
        fmt_status(
            lang,
            app.phase,
            app.last_update.as_deref(),
            app.last_session_date.as_deref(),
        )
    };
    let header_style = if app.net_error {
        Style::default()
            .bg(Color::Rgb(110, 70, 0))
            .fg(Color::White)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default()
            .bg(Color::Rgb(20, 45, 80))
            .fg(Color::White)
            .add_modifier(Modifier::BOLD)
    };
    let header = Paragraph::new(format!(" VNX  ·  G: {}  ·  {status}", tr(lang, order_key)))
        .style(header_style);
    frame.render_widget(header, header_area);

    // Body: table on top + Braille preview chart below
    let body_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(58), Constraint::Percentage(42)])
        .split(body_area);

    let list = app.sorted_watchlist();
    let header_cells = [
        tr(lang, "col_symbol"),
        tr(lang, "col_last"),
        tr(lang, "col_change"),
        tr(lang, "col_pct"),
        tr(lang, "col_volume"),
    ]
    .into_iter()
    .map(|h| {
        Cell::from(h).style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )
    });

    let rows: Vec<Row> = list
        .iter()
        .map(|sym| {
            let failed = app.failed.get(sym).copied().unwrap_or(false);
            match app.quotes.get(sym) {
                None => {
                    let last = if failed { tr(lang, "na") } else { "…" };
                    Row::new(vec![
                        Cell::from(sym.as_str()).style(Style::default().add_modifier(Modifier::BOLD)),
                        Cell::from(last),
                        Cell::from(""),
                        Cell::from(""),
                        Cell::from(""),
                    ])
                }
                Some(q) => {
                    let color = if q.change > 0.0 {
                        Color::Green
                    } else if q.change < 0.0 {
                        Color::Red
                    } else {
                        Color::Yellow
                    };
                    let last_cell = if failed {
                        Cell::from(format!("{} · {}", fmt_vnd(q.last), tr(lang, "stale")))
                            .style(Style::default().fg(Color::Yellow))
                    } else {
                        Cell::from(fmt_vnd(q.last)).style(Style::default().fg(color))
                    };
                    Row::new(vec![
                        Cell::from(sym.as_str()).style(Style::default().add_modifier(Modifier::BOLD)),
                        last_cell,
                        Cell::from(format!("{:+}", q.change.round() as i64))
                            .style(Style::default().fg(color)),
                        Cell::from(format!("{:+.2}%", q.pct))
                            .style(Style::default().fg(color)),
                        Cell::from(fmt_num(q.volume, 0)),
                    ])
                }
            }
        })
        .collect();

    let table = Table::new(
        rows,
        [
            Constraint::Length(10),
            Constraint::Length(18),
            Constraint::Length(12),
            Constraint::Length(10),
            Constraint::Min(14),
        ],
    )
    .header(Row::new(header_cells).height(1))
    .block(
        Block::default()
            .title(format!(" {} ", tr(lang, "app_title")))
            .borders(Borders::ALL),
    )
    .row_highlight_style(
        Style::default()
            .bg(Color::Rgb(40, 60, 90))
            .add_modifier(Modifier::BOLD),
    )
    .highlight_symbol("▸ ");

    let mut state = TableState::default();
    if !list.is_empty() {
        state.select(Some(app.wl_selected.min(list.len() - 1)));
    }
    frame.render_stateful_widget(table, body_chunks[0], &mut state);

    // Mini price preview
    let selected_sym = app.selected_watchlist_symbol().unwrap_or_default();
    let preview_rows = app
        .preview_cache
        .get(&selected_sym)
        .map(|(_, r)| r.as_slice());
    render_price_preview(frame, body_chunks[1], lang, &selected_sym, preview_rows);

    // Footer
    let footer = Paragraph::new(vec![
        Line::from(Span::styled(
            format!(" {}", tr(lang, "hints")),
            Style::default().fg(Color::White),
        )),
        Line::from(Span::styled(
            format!(" {}", tr(lang, "disclaimer")),
            Style::default().fg(Color::DarkGray),
        )),
    ])
    .block(Block::default().borders(Borders::TOP));
    frame.render_widget(footer, footer_area);
}
