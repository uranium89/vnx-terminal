use crate::app::App;
use crate::berkshire::{CompanyType, Pillar};
use crate::i18n::tr;
use crate::ui::{split_header_body_footer, theme};
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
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
                theme::STATUS_UP
            } else if sc >= 50 {
                theme::STATUS_WARN
            } else {
                theme::STATUS_DOWN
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
            theme::breadcrumb(app),
            tr(lang, "loading")
        )
    } else {
        format!(
            " {}  ·  {} / {}  ·  {sort_lbl}",
            theme::breadcrumb(app),
            s.snapshots.len(),
            s.total_universe
        )
    };
    frame.render_widget(Paragraph::new(title).style(theme::header_style()), header_area);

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
                .fg(theme::STATUS_UP)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(theme::TEXT_LABEL)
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
                theme::STATUS_UP
            } else if v > 1.0 {
                theme::STATUS_DOWN
            } else {
                theme::TEXT_PRIMARY
            };
            Cell::from(format!("{v:.2}×")).style(Style::default().fg(color))
        }
        None => Cell::from(tr(lang, "na")),
    };

    let rows: Vec<Row> = if filtered.is_empty() {
        let msg = if s.loading && s.snapshots.is_empty() {
            tr(lang, "screener_empty_loading").to_string()
        } else if s.filters.iter().any(|&on| on) {
            format!("{} — {}", tr(lang, "screener_none"), tr(lang, "screener_clear"))
        } else {
            tr(lang, "no_data").to_string()
        };
        vec![Row::new(vec![Cell::from(msg).style(Style::default().fg(theme::TEXT_MUTED))])]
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
                        Cell::from("✓").style(Style::default().fg(theme::STATUS_UP))
                    }
                    Some(b) => Cell::from(format!("!{}", b.red_flags.len())).style(
                        Style::default()
                            .fg(theme::STATUS_DOWN)
                            .add_modifier(Modifier::BOLD),
                    ),
                    None => Cell::from(tr(lang, "na")),
                };
                let ma = match snap.above_ma50 {
                    Some(true) => Cell::from("✓").style(Style::default().fg(theme::STATUS_UP)),
                    Some(false) => Cell::from("✗").style(Style::default().fg(theme::STATUS_DOWN)),
                    None => Cell::from(tr(lang, "na")),
                };
                let streak_color = theme::change_color(snap.foreign_streak as f64);
                Row::new(vec![
                    Cell::from(snap.symbol.as_str())
                        .style(Style::default().add_modifier(Modifier::BOLD)),
                    Cell::from(type_lbl).style(Style::default().fg(theme::TEXT_MUTED)),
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
        Cell::from(tr(lang, "col_symbol")).style(theme::col_header_style()),
        Cell::from(tr(lang, "col_type")).style(theme::col_header_style()),
        Cell::from("BK").style(theme::col_header_style()),
        Cell::from("Moat").style(theme::col_header_style()),
        Cell::from(tr(lang, "col_val_short")).style(theme::col_header_style()),
        Cell::from(tr(lang, "col_cap_short")).style(theme::col_header_style()),
        Cell::from(tr(lang, "col_flags")).style(theme::col_header_style()),
        Cell::from("P/E").style(theme::col_header_style()),
        Cell::from("P/B").style(theme::col_header_style()),
        Cell::from("MA50").style(theme::col_header_style()),
        Cell::from("KN").style(theme::col_header_style()),
    ]))
    .block(Block::default().borders(Borders::ALL))
    .row_highlight_style(theme::highlight_style())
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
