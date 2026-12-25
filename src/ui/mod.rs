pub mod charts;
pub mod detail;
pub mod financials;
pub mod market;
pub mod news;
pub mod portfolio;
pub mod profile;
pub mod screener;
pub mod watchlist;

use crate::app::{App, Modal, Screen};
use crate::i18n::{fmt_confirm_delete, tr};
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Wrap};
use ratatui::Frame;

pub fn draw(frame: &mut Frame, app: &App) {
    let area = frame.area();
    match app.current_screen() {
        Screen::Watchlist => watchlist::draw(frame, app, area),
        Screen::Detail(_) => detail::draw(frame, app, area),
        Screen::Profile(_) => profile::draw(frame, app, area),
        Screen::Financials(_) => financials::draw(frame, app, area),
        Screen::Portfolio => portfolio::draw(frame, app, area),
        Screen::Market => market::draw(frame, app, area),
        Screen::News => news::draw(frame, app, area),
        Screen::Screener => screener::draw(frame, app, area),
    }

    if let Some(modal) = &app.modal {
        draw_modal(frame, app, modal, area);
    }

    if let Some(toast) = &app.toast {
        let width = (toast.text.chars().count() as u16 + 4).min(area.width.saturating_sub(2));
        let toast_area = Rect {
            x: area.width.saturating_sub(width + 1),
            y: area.y + 1,
            width,
            height: 3,
        };
        let color = if toast.is_error {
            Color::Red
        } else {
            Color::Yellow
        };
        frame.render_widget(Clear, toast_area);
        let p = Paragraph::new(toast.text.as_str())
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(color)),
            )
            .wrap(Wrap { trim: true });
        frame.render_widget(p, toast_area);
    }
}

fn centered_rect(percent_x: u16, height: u16, area: Rect) -> Rect {
    let width = (area.width * percent_x / 100).max(40).min(area.width);
    let x = area.x + area.width.saturating_sub(width) / 2;
    let y = area.y + area.height.saturating_sub(height) / 2;
    Rect {
        x,
        y,
        width,
        height: height.min(area.height),
    }
}

fn draw_modal(frame: &mut Frame, app: &App, modal: &Modal, area: Rect) {
    let lang = app.lang();
    match modal {
        Modal::WatchlistDelete { symbol } | Modal::PositionDelete { symbol, .. } => {
            let popup = centered_rect(45, 5, area);
            frame.render_widget(Clear, popup);
            let p = Paragraph::new(Line::from(Span::styled(
                fmt_confirm_delete(lang, symbol),
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
            )))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::Red)),
            );
            frame.render_widget(p, popup);
        }
        Modal::WatchlistInput { input, error, .. } => {
            let popup = centered_rect(46, 7, area);
            frame.render_widget(Clear, popup);
            let mut lines = vec![
                Line::from(Span::styled(
                    tr(lang, "watchlist_form"),
                    Style::default().fg(Color::Cyan),
                )),
                Line::from(""),
                Line::from(vec![
                    Span::raw(format!("{}: ", tr(lang, "col_symbol"))),
                    Span::styled(
                        format!("{input}▏"),
                        Style::default()
                            .fg(Color::White)
                            .add_modifier(Modifier::BOLD),
                    ),
                ]),
            ];
            if let Some(err) = error {
                lines.push(Line::from(Span::styled(
                    err.as_str(),
                    Style::default().fg(Color::Red),
                )));
            }
            let p = Paragraph::new(lines).block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::Cyan)),
            );
            frame.render_widget(p, popup);
        }
        Modal::PositionInput {
            original_idx,
            symbol,
            qty,
            cost,
            focus,
            error,
        } => {
            let popup = centered_rect(54, 10, area);
            frame.render_widget(Clear, popup);
            let field = |label: &str, val: &str, active: bool, disabled: bool| {
                let style = if disabled {
                    Style::default().fg(Color::DarkGray)
                } else if active {
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::White)
                };
                let cursor = if active && !disabled { "▏" } else { "" };
                Line::from(vec![
                    Span::styled(
                        format!("{label:<14}: "),
                        Style::default().fg(Color::Gray),
                    ),
                    Span::styled(format!("{val}{cursor}"), style),
                ])
            };
            let mut lines = vec![
                Line::from(Span::styled(
                    tr(lang, "position_form"),
                    Style::default().fg(Color::Cyan),
                )),
                Line::from(""),
                field(tr(lang, "col_symbol"), symbol, *focus == 0, original_idx.is_some()),
                field(tr(lang, "col_qty"), qty, *focus == 1, false),
                field(tr(lang, "col_avg"), cost, *focus == 2, false),
            ];
            if let Some(err) = error {
                lines.push(Line::from(""));
                lines.push(Line::from(Span::styled(
                    err.as_str(),
                    Style::default().fg(Color::Red),
                )));
            }
            let p = Paragraph::new(lines).block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::Cyan)),
            );
            frame.render_widget(p, popup);
        }
    }
}

pub fn split_header_body_footer(area: Rect, header_h: u16, footer_h: u16) -> (Rect, Rect, Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(header_h),
            Constraint::Min(4),
            Constraint::Length(footer_h),
        ])
        .split(area);
    (chunks[0], chunks[1], chunks[2])
}
