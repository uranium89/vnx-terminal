use crate::app::App;
use crate::i18n::{fmt_div_row, fmt_num, fmt_streak, fmt_vnd, tr};
use crate::ui::charts::{CandlestickChart, VolumeBarChart};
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

    let title = if d.loading {
        format!(" {} — {}", theme::breadcrumb(app), tr(lang, "loading"))
    } else {
        let name = if d.info.name.is_empty() {
            &d.symbol
        } else {
            &d.info.name
        };
        let ex = if d.info.exchange.is_empty() {
            "?"
        } else {
            &d.info.exchange
        };
        format!(" {} — {name} ({ex})", theme::breadcrumb(app))
    };
    let header = Paragraph::new(title).style(theme::header_style());
    frame.render_widget(header, header_area);

    // Body: top (facts + charts) / bottom (news)
    let v_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(78), Constraint::Percentage(22)])
        .split(body_area);

    let top_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(34), Constraint::Percentage(66)])
        .split(v_chunks[0]);

    // Left column: fundamentals + dividend history + signals
    let ind_str = |key: &str| -> String {
        match d.indicators.get(key) {
            Some(i) => match i.value {
                Some(v) => {
                    if let Some(iv) = i.industry_value {
                        format!("{} ({} {})", fmt_num(v, 2), tr(lang, "industry_word"), fmt_num(iv, 2))
                    } else {
                        fmt_num(v, 2)
                    }
                }
                None => tr(lang, "na").to_string(),
            },
            None => tr(lang, "na").to_string(),
        }
    };

    let eps = d
        .indicators
        .get("EPS")
        .and_then(|i| i.value)
        .or(d.fund.eps)
        .map(|v| format!("{} ₫", fmt_vnd(v)))
        .unwrap_or_else(|| tr(lang, "na").to_string());

    let cap = d
        .fund
        .market_cap
        .map(|v| {
            let suffix = if lang == "en" { "B ₫" } else { "tỷ ₫" };
            format!("{} {suffix}", fmt_num(v / 1e9, 1))
        })
        .unwrap_or_else(|| tr(lang, "na").to_string());

    let range52 = match (d.fund.low_52w, d.fund.high_52w) {
        (Some(lo), Some(hi)) => format!("{} – {} ₫", fmt_vnd(lo), fmt_vnd(hi)),
        _ => tr(lang, "na").to_string(),
    };

    let dy = d
        .fund
        .dividend_yield
        .map(|v| format!("{}%", fmt_num(v * 100.0, 2)))
        .unwrap_or_else(|| tr(lang, "na").to_string());

    let avg_vol = d
        .fund
        .avg_volume_10d
        .map(fmt_vnd)
        .unwrap_or_else(|| tr(lang, "na").to_string());

    let kv = |k: &str, v: String| {
        Line::from(vec![
            Span::styled(format!("{k}: "), Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(v),
        ])
    };

    let mut lines = vec![
        kv(tr(lang, "detail_pe"), ind_str("P/E")),
        kv(tr(lang, "detail_pb"), ind_str("P/B")),
        kv(tr(lang, "detail_roe"), ind_str("ROE")),
        kv(tr(lang, "detail_eps"), eps),
        kv(tr(lang, "detail_cap"), cap),
        kv(tr(lang, "detail_52w"), range52),
        kv(tr(lang, "detail_yield"), dy),
        kv(tr(lang, "detail_vol_avg"), avg_vol),
    ];

    if !d.dividends.is_empty() {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            tr(lang, "div_history"),
            Style::default().fg(theme::ACCENT).add_modifier(Modifier::BOLD),
        )));
        for div in &d.dividends {
            lines.push(Line::from(fmt_div_row(
                lang,
                div.year,
                div.cash_dividend,
                div.stock_dividend,
            )));
        }
    }

    if let Some(sig) = &d.signal {
        lines.push(Line::from(""));
        let val = match (sig.pe_ratio, sig.pb_ratio) {
            (Some(pe), Some(pb)) => format!(
                "P/E {:.2}× {} · P/B {:.2}×",
                pe,
                tr(lang, "vs_industry"),
                pb
            ),
            _ => tr(lang, "na").to_string(),
        };
        let trend = match sig.above_ma50 {
            Some(true) => tr(lang, "above_ma50"),
            Some(false) => tr(lang, "below_ma50"),
            None => tr(lang, "na"),
        };
        let d52 = sig
            .dist_52w_pct
            .map(|v| format!("{v:+.1}%"))
            .unwrap_or_else(|| tr(lang, "na").to_string());
        lines.push(kv(tr(lang, "signal_valuation"), val));
        lines.push(kv(tr(lang, "signal_trend"), format!("{trend} · 52w {d52}")));
        lines.push(kv(tr(lang, "signal_flow"), fmt_streak(lang, sig.foreign_streak)));
    }

    if let Some(bk) = &d.berkshire {
        lines.push(Line::from(""));
        let type_lbl = match bk.company_type {
            crate::berkshire::CompanyType::Bank => tr(lang, "bk_type_bank"),
            crate::berkshire::CompanyType::NonFinancial => tr(lang, "bk_type_nonfin"),
        };
        let (score_s, color) = match bk.score {
            Some(sc) if sc >= 70 => (format!("{sc}/100"), theme::STATUS_UP),
            Some(sc) if sc >= 50 => (format!("{sc}/100"), theme::STATUS_WARN),
            Some(sc) => (format!("{sc}/100"), theme::STATUS_DOWN),
            None => (tr(lang, "na").to_string(), theme::TEXT_LABEL),
        };
        lines.push(Line::from(vec![
            Span::styled(
                format!("{}: ", tr(lang, "bk_title")),
                Style::default()
                    .fg(theme::ACCENT)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                score_s,
                Style::default().fg(color).add_modifier(Modifier::BOLD),
            ),
            Span::raw(format!(
                " · {}/{} · {type_lbl} · {} {}: {}",
                bk.passed,
                bk.total_available,
                bk.red_flags.len(),
                tr(lang, "bk_red_flags"),
                if bk.red_flags.is_empty() { "✓" } else { "!" }
            )),
        ]));
        for (rf_key, rf_val) in bk.red_flags.iter().take(2) {
            lines.push(Line::from(Span::styled(
                format!("  ! {} ({rf_val})", tr(lang, rf_key)),
                Style::default().fg(theme::STATUS_ERROR),
            )));
        }
    }

    if let Some(p) = &d.profile {
        if p.state_ownership.is_some() || p.foreign_ownership.is_some() {
            let st = p.state_ownership.unwrap_or(0.0) * 100.0;
            let fg = p.foreign_ownership.unwrap_or(0.0) * 100.0;
            let ot = p
                .other_ownership
                .unwrap_or((1.0 - p.state_ownership.unwrap_or(0.0) - p.foreign_ownership.unwrap_or(0.0)).max(0.0))
                * 100.0;
            lines.push(Line::from(""));
            lines.push(kv(
                tr(lang, "pf_ownership"),
                format!(
                    "{} {:.1}% · {} {:.1}% · {} {:.1}%",
                    tr(lang, "own_state"),
                    st,
                    tr(lang, "own_foreign"),
                    fg,
                    tr(lang, "own_other"),
                    ot
                ),
            ));
        }
    }

    if !d.errors.is_empty() {
        lines.push(Line::from(""));
        for e in &d.errors {
            lines.push(Line::from(Span::styled(
                e.as_str(),
                Style::default().fg(theme::STATUS_WARN),
            )));
        }
    }

    let facts_title = if d.scroll > 0 {
        format!(" ↕ +{} ", d.scroll)
    } else {
        String::new()
    };
    let facts = Paragraph::new(lines)
        .block(Block::default().title(facts_title).borders(Borders::ALL))
        .wrap(Wrap { trim: false })
        .scroll((d.scroll, 0));
    frame.render_widget(facts, top_chunks[0]);

    // Right column: Candlestick + MA20/MA50 + aligned Volume bars
    let chart_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(72), Constraint::Percentage(28)])
        .split(top_chunks[1]);

    frame.render_widget(
        CandlestickChart {
            rows: &d.rows,
            title: tr(lang, "chart_title"),
        },
        chart_chunks[0],
    );
    frame.render_widget(
        VolumeBarChart {
            rows: &d.rows,
            title: tr(lang, "chart_volume"),
        },
        chart_chunks[1],
    );

    // News table
    let news_rows: Vec<Row> = if d.posts.is_empty() {
        vec![Row::new(vec![Cell::from(tr(
            lang,
            if d.loading { "loading" } else { "no_data" },
        ))
        .style(Style::default().fg(theme::TEXT_MUTED))])]
    } else {
        d.posts
            .iter()
            .map(|p| {
                Row::new(vec![
                    Cell::from(p.date.as_str()).style(Style::default().fg(theme::TEXT_MUTED)),
                    Cell::from(p.author.chars().take(18).collect::<String>())
                        .style(Style::default().fg(theme::ACCENT)),
                    Cell::from(p.title.as_str()),
                ])
            })
            .collect()
    };
    let news_table = Table::new(
        news_rows,
        [
            Constraint::Length(17),
            Constraint::Length(18),
            Constraint::Min(20),
        ],
    )
    .header(Row::new(vec![
        Cell::from(tr(lang, "col_time")).style(Style::default().add_modifier(Modifier::BOLD)),
        Cell::from(tr(lang, "col_author")).style(Style::default().add_modifier(Modifier::BOLD)),
        Cell::from(tr(lang, "col_headline")).style(Style::default().add_modifier(Modifier::BOLD)),
    ]))
    .block(
        Block::default()
            .title(format!(" {} ", tr(lang, "news_title")))
            .borders(Borders::ALL),
    );
    frame.render_widget(news_table, v_chunks[1]);

    // Footer
    let footer = Paragraph::new(format!(
        " {}  ·  {}",
        tr(lang, "detail_keys"),
        tr(lang, "disclaimer")
    ))
    .block(Block::default().borders(Borders::TOP));
    frame.render_widget(footer, footer_area);
}
