use crate::app::App;
use crate::berkshire::{CompanyType, Pillar};
use crate::i18n::tr;
use crate::ui::split_header_body_footer;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Cell, Paragraph, Row, Table, TableState};
use ratatui::Frame;

const SCREENER_FILTERS: [&str; 7] = [
    "filter_berkshire",
    "filter_moat",
    "filter_no_flags",
    "filter_valuation",
    "filter_capital",
    "filter_ma50",
    "filter_streak",
];

fn score_cell(score: Option<u8>, lang: &str) -> Cell<'static> {
    match score {
        Some(sc) => {
            let color = if sc >= 70 {
                Color::Green
            } else if sc >= 50 {
                Color::Yellow
            } else {
                Color::Red
            };
            Cell::from(format!("{sc}")).style(
                Style::default()
                    .fg(color)
                    .add_modifier(Modifier::BOLD),
            )
        }
        None => Cell::from(tr(lang, "na").to_string()),
    }
}

pub fn draw(frame: &mut Frame, app: &App, area: Rect) {
    let lang = app.lang();
    let s = &app.screener;
    let (header_area, body_area, footer_area) = split_header_body_footer(area, 2, 2);

    let sort_lbl = if s.sort_by_berkshire {
        tr(lang, "sort_bk")
    } else {
        tr(lang, "sort_name")
    };
    let title = if s.loading {
        format!(
            " {} · {sort_lbl} · {}",
            tr(lang, "screener_title"),
            tr(lang, "loading")
        )
    } else {
        format!(
            " {}  ·  {} / {}  ·  {sort_lbl}",
            tr(lang, "screener_title"),
            s.snapshots.len(),
            s.total_universe
        )
    };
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
        .constraints([Constraint::Length(4), Constraint::Min(6)])
        .split(body_area);

    // Two-row filter bar so all 7 Berkshire + flow filters fit comfortably
    let make_span = |i: usize, key: &str| {
        let on = s.filters[i];
        let mark = if on { "☑" } else { "☐" };
        let style = if on {
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::Gray)
        };
        Span::styled(format!(" [{}] {mark} {}  ", i + 1, tr(lang, key)), style)
    };
    let row1: Vec<Span> = SCREENER_FILTERS[..4]
        .iter()
        .enumerate()
        .map(|(i, k)| make_span(i, k))
        .collect();
    let row2: Vec<Span> = SCREENER_FILTERS[4..]
        .iter()
        .enumerate()
        .map(|(i, k)| make_span(i + 4, k))
        .collect();
    frame.render_widget(
        Paragraph::new(vec![Line::from(row1), Line::from(row2)])
            .block(Block::default().borders(Borders::ALL)),
        chunks[0],
    );

    let filtered = app.filtered_screener();
    let ratio_cell = |r: Option<f64>| match r {
        Some(v) => {
            let color = if v < 1.0 {
                Color::Green
            } else if v > 1.0 {
                Color::Red
            } else {
                Color::White
            };
            Cell::from(format!("{v:.2}×")).style(Style::default().fg(color))
        }
        None => Cell::from(tr(lang, "na")),
    };

    let rows: Vec<Row> = if filtered.is_empty() {
        vec![Row::new(vec![Cell::from(tr(lang, "screener_none"))])]
    } else {
        filtered
            .iter()
            .map(|snap| {
                let bk = s.berkshire_scores.get(&snap.symbol);
                let type_lbl = match bk.map(|b| b.company_type) {
                    Some(CompanyType::Bank) => tr(lang, "bk_type_bank"),
                    Some(CompanyType::NonFinancial) => tr(lang, "bk_type_nonfin"),
                    None => tr(lang, "na"),
                };
                let flags_cell = match bk {
                    Some(b) if b.red_flags.is_empty() => {
                        Cell::from("✓").style(Style::default().fg(Color::Green))
                    }
                    Some(b) => Cell::from(format!("!{}", b.red_flags.len())).style(
                        Style::default()
                            .fg(Color::Red)
                            .add_modifier(Modifier::BOLD),
                    ),
                    None => Cell::from(tr(lang, "na")),
                };
                let ma = match snap.above_ma50 {
                    Some(true) => Cell::from("✓").style(Style::default().fg(Color::Green)),
                    Some(false) => Cell::from("✗").style(Style::default().fg(Color::Red)),
                    None => Cell::from(tr(lang, "na")),
                };
                let streak_color = if snap.foreign_streak > 0 {
                    Color::Green
                } else if snap.foreign_streak < 0 {
                    Color::Red
                } else {
                    Color::White
                };
                Row::new(vec![
                    Cell::from(snap.symbol.as_str())
                        .style(Style::default().add_modifier(Modifier::BOLD)),
                    Cell::from(type_lbl).style(Style::default().fg(Color::DarkGray)),
                    score_cell(bk.and_then(|b| b.score), lang),
                    score_cell(bk.and_then(|b| b.pillar_score(Pillar::Moat)), lang),
                    score_cell(bk.and_then(|b| b.pillar_score(Pillar::Valuation)), lang),
                    score_cell(
                        bk.and_then(|b| b.pillar_score(Pillar::CapitalAllocation)),
                        lang,
                    ),
                    flags_cell,
                    ratio_cell(snap.pe_ratio),
                    ratio_cell(snap.pb_ratio),
                    ma,
                    Cell::from(format!("{:+}", snap.foreign_streak))
                        .style(Style::default().fg(streak_color)),
                ])
            })
            .collect()
    };

    let table = Table::new(
        rows,
        [
            Constraint::Length(8),
            Constraint::Length(10),
            Constraint::Length(5),
            Constraint::Length(6),
            Constraint::Length(6),
            Constraint::Length(6),
            Constraint::Length(6),
            Constraint::Length(8),
            Constraint::Length(8),
            Constraint::Length(6),
            Constraint::Min(6),
        ],
    )
    .header(Row::new(vec![
        Cell::from(tr(lang, "col_symbol")).style(Style::default().fg(Color::Cyan)),
        Cell::from(tr(lang, "col_type")).style(Style::default().fg(Color::Cyan)),
        Cell::from("BK").style(Style::default().fg(Color::Cyan)),
        Cell::from("Moat").style(Style::default().fg(Color::Cyan)),
        Cell::from(tr(lang, "col_val_short")).style(Style::default().fg(Color::Cyan)),
        Cell::from(tr(lang, "col_cap_short")).style(Style::default().fg(Color::Cyan)),
        Cell::from(tr(lang, "col_flags")).style(Style::default().fg(Color::Cyan)),
        Cell::from("P/E").style(Style::default().fg(Color::Cyan)),
        Cell::from("P/B").style(Style::default().fg(Color::Cyan)),
        Cell::from("MA50").style(Style::default().fg(Color::Cyan)),
        Cell::from("KN").style(Style::default().fg(Color::Cyan)),
    ]))
    .block(Block::default().borders(Borders::ALL))
    .row_highlight_style(
        Style::default()
            .bg(Color::Rgb(40, 60, 90))
            .add_modifier(Modifier::BOLD),
    )
    .highlight_symbol("▸ ");

    let mut state = TableState::default();
    if !filtered.is_empty() {
        state.select(Some(s.selected.min(filtered.len() - 1)));
    }
    frame.render_stateful_widget(table, chunks[1], &mut state);

    frame.render_widget(
        Paragraph::new(format!(
            " {}  ·  {}",
            tr(lang, "screener_hint"),
            tr(lang, "disclaimer")
        ))
        .block(Block::default().borders(Borders::TOP)),
        footer_area,
    );
}
