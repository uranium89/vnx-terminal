use crate::app::App;
use crate::i18n::{fmt_num, fmt_vnd, tr};
use crate::ui::{split_header_body_footer, theme};
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Cell, Paragraph, Row, Table, Wrap};
use ratatui::Frame;

pub fn draw(frame: &mut Frame, app: &App, area: Rect) {
    let lang = app.lang();
    let d = &app.detail;
    let (header_area, body_area, footer_area) = split_header_body_footer(area, 2, 2);

    let name = d
        .profile
        .as_ref()
        .map(|p| p.company_name.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or(if d.info.name.is_empty() {
            &d.symbol
        } else {
            &d.info.name
        });
    let title = format!(" {} — {name}", theme::breadcrumb(app));
    frame.render_widget(Paragraph::new(title).style(theme::header_style()), header_area);

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(52), Constraint::Percentage(48)])
        .split(body_area);

    // Left: Business overview + Business areas + General info
    let mut lines: Vec<Line> = Vec::new();
    if let Some(p) = &d.profile {
        lines.push(Line::from(Span::styled(
            tr(lang, "pf_overview"),
            Style::default().fg(theme::ACCENT).add_modifier(Modifier::BOLD),
        )));
        if p.overview.is_empty() {
            lines.push(Line::from(tr(lang, "no_data")));
        } else {
            for para in p.overview.lines() {
                if !para.trim().is_empty() {
                    lines.push(Line::from(para.trim().to_string()));
                }
            }
        }

        if !p.business_areas.is_empty() {
            lines.push(Line::from(""));
            lines.push(Line::from(Span::styled(
                tr(lang, "pf_business_areas"),
                Style::default().fg(theme::ACCENT).add_modifier(Modifier::BOLD),
            )));
            for line in p.business_areas.lines() {
                lines.push(Line::from(line.to_string()));
            }
        }

        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            tr(lang, "pf_general"),
            Style::default().fg(theme::ACCENT).add_modifier(Modifier::BOLD),
        )));
        let kv = |k: &str, v: String| {
            Line::from(vec![
                Span::styled(format!("{k}: "), Style::default().add_modifier(Modifier::BOLD)),
                Span::raw(v),
            ])
        };
        if !p.headquarters.is_empty() {
            lines.push(kv(tr(lang, "pf_hq"), p.headquarters.clone()));
        }
        if !p.website.is_empty() {
            lines.push(kv("Website", p.website.clone()));
        }
        if let Some(dt) = &p.establishment_date {
            lines.push(kv(tr(lang, "pf_founded"), dt.clone()));
        }
        if let Some(dt) = &p.listing_date {
            lines.push(kv(tr(lang, "pf_listed"), dt.clone()));
        }
        if let Some(emp) = p.employees {
            lines.push(kv(tr(lang, "pf_employees"), fmt_vnd(emp as f64)));
        }
        if let Some(cc) = p.charter_capital {
            let suffix = if lang == "en" { "B ₫" } else { "tỷ ₫" };
            lines.push(kv(
                tr(lang, "pf_charter_cap"),
                format!("{} {suffix}", fmt_num(cc / 1e9, 1)),
            ));
        }
    } else if d.loading {
        lines.push(Line::from(tr(lang, "loading")));
    } else {
        lines.push(Line::from(tr(lang, "no_data")));
    }

    let overview_title = if d.profile_scroll > 0 {
        format!(" {} · ↕ +{} ", tr(lang, "pf_overview"), d.profile_scroll)
    } else {
        format!(" {} ", tr(lang, "pf_overview"))
    };
    frame.render_widget(
        Paragraph::new(lines)
            .block(Block::default().title(overview_title).borders(Borders::ALL))
            .wrap(Wrap { trim: false })
            .scroll((d.profile_scroll, 0)),
        cols[0],
    );

    // Right: Ownership breakdown (top) + Major holders table (bottom)
    let right_rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(7), Constraint::Min(8)])
        .split(cols[1]);

    let own_block = Block::default()
        .title(format!(" {} ", tr(lang, "pf_ownership")))
        .borders(Borders::ALL);
    if let Some(p) = &d.profile {
        let state = p.state_ownership.unwrap_or(0.0).clamp(0.0, 1.0);
        let foreign = p.foreign_ownership.unwrap_or(0.0).clamp(0.0, 1.0);
        let other = p
            .other_ownership
            .unwrap_or((1.0 - state - foreign).max(0.0))
            .clamp(0.0, 1.0);

        let bar_w = right_rows[0].width.saturating_sub(4) as usize;
        let state_w = ((state * bar_w as f64).round() as usize).min(bar_w);
        let foreign_w = ((foreign * bar_w as f64).round() as usize).min(bar_w.saturating_sub(state_w));
        let other_w = bar_w.saturating_sub(state_w + foreign_w);

        let own_lines = vec![
            Line::from(""),
            Line::from(vec![
                Span::styled("█".repeat(state_w), Style::default().fg(theme::STATUS_WARN)),
                Span::styled("█".repeat(foreign_w), Style::default().fg(theme::ACCENT)),
                Span::styled("█".repeat(other_w), Style::default().fg(theme::STATUS_UP)),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::styled("■ ", Style::default().fg(theme::STATUS_WARN)),
                Span::raw(format!("{}: {:.1}%   ", tr(lang, "own_state"), state * 100.0)),
                Span::styled("■ ", Style::default().fg(theme::ACCENT)),
                Span::raw(format!("{}: {:.1}%   ", tr(lang, "own_foreign"), foreign * 100.0)),
                Span::styled("■ ", Style::default().fg(theme::STATUS_UP)),
                Span::raw(format!("{}: {:.1}%", tr(lang, "own_other"), other * 100.0)),
            ]),
        ];
        frame.render_widget(Paragraph::new(own_lines).block(own_block), right_rows[0]);
    } else {
        frame.render_widget(
            Paragraph::new(tr(lang, if d.loading { "loading" } else { "no_data" })).block(own_block),
            right_rows[0],
        );
    }

    let holder_rows: Vec<Row> = if d.holders.is_empty() {
        vec![Row::new(vec![Cell::from(tr(
            lang,
            if d.loading { "loading" } else { "no_data" },
        ))])]
    } else {
        d.holders
            .iter()
            .take(15)
            .map(|h| {
                let tag = if let Some(pos) = &h.position {
                    pos.clone()
                } else if h.is_foreigner {
                    tr(lang, "own_foreign").to_string()
                } else if h.is_organization {
                    tr(lang, "holder_org").to_string()
                } else if h.is_founder {
                    tr(lang, "holder_founder").to_string()
                } else {
                    "—".to_string()
                };
                let name_color = if h.is_foreigner {
                    theme::ACCENT
                } else if h.is_organization {
                    theme::STATUS_WARN
                } else {
                    theme::TEXT_PRIMARY
                };
                Row::new(vec![
                    Cell::from(h.name.as_str()).style(Style::default().fg(name_color)),
                    Cell::from(tag).style(Style::default().fg(theme::TEXT_MUTED)),
                    Cell::from(format!("{}M", fmt_num(h.shares / 1e6, 2))),
                    Cell::from(format!("{:.2}%", h.ownership * 100.0))
                        .style(Style::default().add_modifier(Modifier::BOLD)),
                ])
            })
            .collect()
    };

    let holders_title = if d.holders.len() > 15 {
        format!(" {} (15 / {}) ", tr(lang, "pf_holders"), d.holders.len())
    } else {
        format!(" {} ({}) ", tr(lang, "pf_holders"), d.holders.len())
    };
    let holders_table = Table::new(
        holder_rows,
        [
            Constraint::Min(22),
            Constraint::Length(16),
            Constraint::Length(10),
            Constraint::Length(8),
        ],
    )
    .header(Row::new(vec![
        Cell::from(tr(lang, "holder_name")).style(theme::col_header_style()),
        Cell::from(tr(lang, "holder_role")).style(theme::col_header_style()),
        Cell::from(tr(lang, "col_qty")).style(theme::col_header_style()),
        Cell::from("%").style(theme::col_header_style()),
    ]))
    .block(Block::default().title(holders_title).borders(Borders::ALL));
    frame.render_widget(holders_table, right_rows[1]);

    frame.render_widget(
        Paragraph::new(format!(
            " {}  ·  {}",
            tr(lang, "pf_keys"),
            tr(lang, "disclaimer")
        ))
        .block(Block::default().borders(Borders::TOP)),
        footer_area,
    );
}
