use crate::app::App;
use crate::i18n::{fmt_num, fmt_vnd, tr};
use crate::ui::split_header_body_footer;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::{Block, Borders, Cell, Paragraph, Row, Table, TableState};
use ratatui::Frame;

pub fn draw(frame: &mut Frame, app: &App, area: Rect) {
    let lang = app.lang();
    let m = &app.market;
    let (header_area, body_area, footer_area) = split_header_body_footer(area, 2, 2);

    let title = format!(
        " {}{}",
        tr(lang, "market_title"),
        if m.loading {
            format!(" · {}", tr(lang, "loading"))
        } else {
            String::new()
        }
    );
    frame.render_widget(
        Paragraph::new(title).style(
            Style::default()
                .bg(Color::Rgb(20, 45, 80))
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        ),
        header_area,
    );

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(6),
            Constraint::Min(8),
            Constraint::Length(8),
        ])
        .split(body_area);

    // Indices
    let idx_rows: Vec<Row> = m
        .indices
        .iter()
        .map(|(sym, q)| match q {
            None => Row::new(vec![
                Cell::from(sym.as_str()),
                Cell::from(tr(lang, "na")),
                Cell::from(""),
                Cell::from(""),
            ]),
            Some(q) => {
                let color = if q.change > 0.0 {
                    Color::Green
                } else if q.change < 0.0 {
                    Color::Red
                } else {
                    Color::Yellow
                };
                Row::new(vec![
                    Cell::from(sym.as_str()).style(Style::default().add_modifier(Modifier::BOLD)),
                    Cell::from(fmt_num(q.last, 2)),
                    Cell::from(format!("{:+.2}", q.change)).style(Style::default().fg(color)),
                    Cell::from(format!("{:+.2}%", q.pct)).style(Style::default().fg(color)),
                ])
            }
        })
        .collect();
    let idx_table = Table::new(
        idx_rows,
        [
            Constraint::Length(12),
            Constraint::Length(14),
            Constraint::Length(12),
            Constraint::Min(10),
        ],
    )
    .header(Row::new(vec![
        Cell::from(tr(lang, "col_symbol")).style(Style::default().fg(Color::Cyan)),
        Cell::from(tr(lang, "col_last")).style(Style::default().fg(Color::Cyan)),
        Cell::from(tr(lang, "col_change")).style(Style::default().fg(Color::Cyan)),
        Cell::from(tr(lang, "col_pct")).style(Style::default().fg(Color::Cyan)),
    ]))
    .block(
        Block::default()
            .title(format!(" {} ", tr(lang, "sec_indices")))
            .borders(Borders::ALL),
    );
    frame.render_widget(idx_table, chunks[0]);

    // Movers
    let mov_rows: Vec<Row> = m
        .movers
        .iter()
        .map(|(sym, q)| match q {
            None => Row::new(vec![
                Cell::from(sym.as_str()),
                Cell::from(tr(lang, "na")),
                Cell::from(""),
                Cell::from(""),
                Cell::from(""),
            ]),
            Some(q) => {
                let color = if q.change > 0.0 {
                    Color::Green
                } else if q.change < 0.0 {
                    Color::Red
                } else {
                    Color::Yellow
                };
                Row::new(vec![
                    Cell::from(sym.as_str()).style(Style::default().add_modifier(Modifier::BOLD)),
                    Cell::from(fmt_vnd(q.last)),
                    Cell::from(format!("{:+}", q.change.round() as i64))
                        .style(Style::default().fg(color)),
                    Cell::from(format!("{:+.2}%", q.pct)).style(Style::default().fg(color)),
                    Cell::from(fmt_vnd(q.volume)),
                ])
            }
        })
        .collect();
    let mov_table = Table::new(
        mov_rows,
        [
            Constraint::Length(10),
            Constraint::Length(14),
            Constraint::Length(12),
            Constraint::Length(10),
            Constraint::Min(14),
        ],
    )
    .header(Row::new(vec![
        Cell::from(tr(lang, "col_symbol")).style(Style::default().fg(Color::Cyan)),
        Cell::from(tr(lang, "col_last")).style(Style::default().fg(Color::Cyan)),
        Cell::from(tr(lang, "col_change")).style(Style::default().fg(Color::Cyan)),
        Cell::from(tr(lang, "col_pct")).style(Style::default().fg(Color::Cyan)),
        Cell::from(tr(lang, "col_volume")).style(Style::default().fg(Color::Cyan)),
    ]))
    .block(
        Block::default()
            .title(format!(" {} ", tr(lang, "sec_movers")))
            .borders(Borders::ALL),
    )
    .row_highlight_style(
        Style::default()
            .bg(Color::Rgb(40, 60, 90))
            .add_modifier(Modifier::BOLD),
    )
    .highlight_symbol("▸ ");
    let mut mov_state = TableState::default();
    if !m.movers.is_empty() {
        mov_state.select(Some(m.selected_mover.min(m.movers.len() - 1)));
    }
    frame.render_stateful_widget(mov_table, chunks[1], &mut mov_state);

    // Industries
    let ind_rows: Vec<Row> = m
        .industries
        .iter()
        .map(|i| {
            let color = if i.change_pct > 0.0 {
                Color::Green
            } else if i.change_pct < 0.0 {
                Color::Red
            } else {
                Color::Yellow
            };
            Row::new(vec![
                Cell::from(i.name.as_str()),
                Cell::from(fmt_num(i.index, 2)),
                Cell::from(format!("{:+.2}%", i.change_pct)).style(Style::default().fg(color)),
            ])
        })
        .collect();
    let ind_table = Table::new(
        ind_rows,
        [
            Constraint::Min(28),
            Constraint::Length(14),
            Constraint::Length(12),
        ],
    )
    .header(Row::new(vec![
        Cell::from(tr(lang, "col_industry")).style(Style::default().fg(Color::Cyan)),
        Cell::from(tr(lang, "col_index")).style(Style::default().fg(Color::Cyan)),
        Cell::from(tr(lang, "col_pct")).style(Style::default().fg(Color::Cyan)),
    ]))
    .block(
        Block::default()
            .title(format!(" {} ", tr(lang, "sec_industries")))
            .borders(Borders::ALL),
    );
    frame.render_widget(ind_table, chunks[2]);

    frame.render_widget(
        Paragraph::new(format!(" {}", tr(lang, "refresh_hint")))
            .block(Block::default().borders(Borders::TOP)),
        footer_area,
    );
}
