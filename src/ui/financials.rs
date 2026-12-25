use crate::app::App;
use crate::berkshire::{CompanyType, Grade, Pillar};
use crate::i18n::{fmt_num, tr};
use crate::ui::{split_header_body_footer, theme};
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Cell, Paragraph, Row, Table};
use ratatui::Frame;

fn pillar_key(p: Pillar) -> &'static str {
    match p {
        Pillar::Moat => "bk_pillar_moat",
        Pillar::Health => "bk_pillar_health",
        Pillar::CashFlow => "bk_pillar_cashflow",
        Pillar::Valuation => "bk_pillar_valuation",
        Pillar::CapitalAllocation => "bk_pillar_capital",
    }
}

pub fn draw(frame: &mut Frame, app: &App, area: Rect) {
    let lang = app.lang();
    let f = &app.financials;
    let (header_area, body_area, footer_area) = split_header_body_footer(area, 2, 2);

    let period_tag = if f.period == "Q" { "[Q]" } else { "[Y]" };
    let title = if f.loading {
        format!(
            " {} · {period_tag} · {}",
            theme::breadcrumb(app),
            tr(lang, "loading")
        )
    } else if let Some(err) = &f.error {
        format!(" {} · {period_tag} · {err}", theme::breadcrumb(app))
    } else {
        format!(" {} · {period_tag}", theme::breadcrumb(app))
    };
    let header = Paragraph::new(title).style(theme::header_style());
    frame.render_widget(header, header_area);

    let (table_area, bk_area) = if f.show_berkshire {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Percentage(48), Constraint::Percentage(52)])
            .split(body_area);
        (chunks[0], Some(chunks[1]))
    } else {
        (body_area, None)
    };

    let periods = f.cache.get(&f.period).map(|v| v.as_slice()).unwrap_or(&[]);
    if periods.is_empty() && !f.loading {
        let p = Paragraph::new(tr(lang, "no_data"))
            .block(Block::default().borders(Borders::ALL));
        frame.render_widget(p, table_area);
    } else {
        let mut header_cells =
            vec![Cell::from(tr(lang, "metric")).style(theme::col_header_style())];
        for p in periods {
            let lbl = if p.quarter > 0 {
                format!("Q{}/{}", p.quarter, p.year)
            } else {
                p.year.to_string()
            };
            header_cells.push(Cell::from(lbl).style(theme::col_header_style()));
        }

        let groups: [(&str, &[&str]); 3] = [
            (
                "income",
                &[
                    "NetSale",
                    "NetInterestIncome",
                    "GrossProfit",
                    "ProfitBeforeTax",
                    "ProfitAfterTax",
                ],
            ),
            (
                "balance",
                &["TotalAsset", "TotalDebt", "TotalStockHolderEquity"],
            ),
            (
                "cash_flow",
                &[
                    "CashAndCashEquivalentAtTheBeginningOfPeriod",
                    "CashflowFromOperatingActivity",
                    "CashflowFromInvestingActivity",
                    "CashflowFromFinancingActivity",
                    "CashAndCashEquivalentAtTheEndOfPeriod",
                ],
            ),
        ];

        let mut rows = Vec::new();
        for (group, fields) in groups {
            let mut gcells = vec![Cell::from(tr(lang, group)).style(theme::col_header_style())];
            for _ in periods {
                gcells.push(Cell::from(""));
            }
            rows.push(Row::new(gcells));

            for &field in fields {
                if matches!(field, "NetSale" | "NetInterestIncome" | "GrossProfit")
                    && !periods.iter().any(|p| p.values.contains_key(field))
                {
                    continue;
                }
                let mut cells = vec![Cell::from(format!("  {}", tr(lang, field)))];
                for p in periods {
                    let text = p
                        .values
                        .get(field)
                        .map(|v| fmt_num(v / 1e9, 1))
                        .unwrap_or_else(|| "—".to_string());
                    cells.push(Cell::from(text));
                }
                rows.push(Row::new(cells));
            }
        }

        let mut widths = vec![Constraint::Length(32)];
        for _ in periods {
            widths.push(Constraint::Min(14));
        }

        let table = Table::new(rows, widths)
            .header(Row::new(header_cells).height(1))
            .block(Block::default().borders(Borders::ALL));
        frame.render_widget(table, table_area);
    }

    if let Some(area) = bk_area {
        if let Some(bk) = app.detail.berkshire.as_ref().filter(|_| app.detail.symbol == f.symbol) {
            let type_lbl = match bk.company_type {
                CompanyType::Bank => tr(lang, "bk_type_bank"),
                CompanyType::NonFinancial => tr(lang, "bk_type_nonfin"),
            };
            let score_s = bk
                .score
                .map(|sc| format!("{sc}/100"))
                .unwrap_or_else(|| tr(lang, "na").to_string());
            let title = format!(
                " {} · {score_s} ({}/{} · {type_lbl}) ",
                tr(lang, "bk_title"),
                bk.passed,
                bk.total_available
            );

            let mut rows = Vec::new();
            for c in &bk.criteria {
                let status_color = match c.grade {
                    Grade::Pass => theme::STATUS_UP,
                    Grade::Warn => theme::STATUS_WARN,
                    Grade::Fail => theme::STATUS_DOWN,
                    Grade::NA => theme::TEXT_MUTED,
                };
                rows.push(Row::new(vec![
                    Cell::from(tr(lang, pillar_key(c.pillar)))
                        .style(Style::default().fg(theme::ACCENT)),
                    Cell::from(tr(lang, c.key)),
                    Cell::from(c.value_text.as_str()),
                    Cell::from(c.threshold_text).style(Style::default().fg(theme::TEXT_MUTED)),
                    Cell::from(c.grade.symbol())
                        .style(Style::default().fg(status_color).add_modifier(Modifier::BOLD)),
                ]));
            }
            if !bk.red_flags.is_empty() {
                for (rf_key, rf_val) in &bk.red_flags {
                    rows.push(Row::new(vec![
                        Cell::from(tr(lang, "bk_red_flags")).style(
                            Style::default()
                                .fg(theme::STATUS_ERROR)
                                .add_modifier(Modifier::BOLD),
                        ),
                        Cell::from(tr(lang, rf_key))
                            .style(Style::default().fg(theme::STATUS_ERROR)),
                        Cell::from(rf_val.as_str())
                            .style(Style::default().fg(theme::STATUS_ERROR)),
                        Cell::from(""),
                        Cell::from("!").style(Style::default().fg(theme::STATUS_ERROR)),
                    ]));
                }
            }

            let table = Table::new(
                rows,
                [
                    Constraint::Length(20),
                    Constraint::Length(22),
                    Constraint::Length(12),
                    Constraint::Length(12),
                    Constraint::Length(8),
                ],
            )
            .header(Row::new(vec![
                Cell::from(tr(lang, "bk_col_pillar")).style(Style::default().add_modifier(Modifier::BOLD)),
                Cell::from(tr(lang, "bk_col_criterion")).style(Style::default().add_modifier(Modifier::BOLD)),
                Cell::from(tr(lang, "bk_col_value")).style(Style::default().add_modifier(Modifier::BOLD)),
                Cell::from(tr(lang, "bk_col_target")).style(Style::default().add_modifier(Modifier::BOLD)),
                Cell::from(tr(lang, "bk_col_status")).style(Style::default().add_modifier(Modifier::BOLD)),
            ]))
            .block(
                Block::default()
                    .title(Line::from(Span::styled(
                        title,
                        Style::default().fg(theme::ACCENT).add_modifier(Modifier::BOLD),
                    )))
                    .borders(Borders::ALL),
            );
            frame.render_widget(table, area);
        } else {
            let p = Paragraph::new(tr(lang, "no_data"))
                .block(Block::default().title(format!(" {} ", tr(lang, "bk_title"))).borders(Borders::ALL));
            frame.render_widget(p, area);
        }
    }

    let footer = Paragraph::new(format!(" {}", tr(lang, "report_keys")))
        .block(Block::default().borders(Borders::TOP));
    frame.render_widget(footer, footer_area);
}
