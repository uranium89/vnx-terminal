use crate::app::App;
use crate::i18n::tr;
use crate::ui::split_header_body_footer;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap};
use ratatui::Frame;

pub fn draw(frame: &mut Frame, app: &App, area: Rect) {
    let lang = app.lang();
    let n = &app.news;
    let (header_area, body_area, footer_area) = split_header_body_footer(area, 2, 2);

    let title = if n.loading {
        format!(
            " {} · {} {}/{} · {}",
            tr(lang, "mkt_news_title"),
            tr(lang, "mkt_news_page"),
            n.page,
            n.total_pages,
            tr(lang, "loading")
        )
    } else if let Some(err) = &n.error {
        format!(" {} · {err}", tr(lang, "mkt_news_title"))
    } else {
        format!(
            " {} · {} {}/{}",
            tr(lang, "mkt_news_title"),
            tr(lang, "mkt_news_page"),
            n.page,
            n.total_pages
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

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(44), Constraint::Percentage(56)])
        .split(body_area);

    // Left: Paginated news list
    let list_border = if !n.reading {
        Color::Cyan
    } else {
        Color::DarkGray
    };
    let items: Vec<ListItem> = if n.items.is_empty() {
        vec![ListItem::new(tr(
            lang,
            if n.loading { "loading" } else { "no_data" },
        ))]
    } else {
        n.items
            .iter()
            .map(|it| {
                let src = match it.source.as_str() {
                    "TAPCHICONGTHUONG" => "TCCT",
                    other => other,
                };
                let mut meta = vec![
                    Span::styled(
                        format!("{} ", it.date),
                        Style::default().fg(Color::DarkGray),
                    ),
                    Span::styled(format!("[{src}]"), Style::default().fg(Color::Cyan)),
                ];
                if !it.tag_codes.is_empty() {
                    meta.push(Span::styled(
                        format!(" {}", it.tag_codes),
                        Style::default()
                            .fg(Color::Yellow)
                            .add_modifier(Modifier::BOLD),
                    ));
                }
                ListItem::new(vec![
                    Line::from(meta),
                    Line::from(it.title.as_str()),
                    Line::from(""),
                ])
            })
            .collect()
    };

    let list = List::new(items)
        .block(
            Block::default()
                .title(format!(" {} ", tr(lang, "mkt_news_list")))
                .borders(Borders::ALL)
                .border_style(Style::default().fg(list_border)),
        )
        .highlight_style(
            Style::default()
                .bg(Color::Rgb(40, 60, 90))
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▸ ");

    let mut state = ListState::default();
    if !n.items.is_empty() {
        state.select(Some(n.selected.min(n.items.len() - 1)));
    }
    frame.render_stateful_widget(list, cols[0], &mut state);

    // Right: Article reader
    let reader_border = if n.reading {
        Color::Cyan
    } else {
        Color::DarkGray
    };
    let mut reader_lines: Vec<Line> = Vec::new();
    if let Some(art) = &n.article {
        reader_lines.push(Line::from(Span::styled(
            art.title.as_str(),
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        )));
        let mut meta = format!("{} · {} {}", art.source, art.date, art.time);
        if !art.tag_codes.is_empty() {
            meta.push_str(&format!(" · {}", art.tag_codes));
        }
        reader_lines.push(Line::from(Span::styled(
            meta,
            Style::default().fg(Color::Cyan),
        )));
        if !art.url.is_empty() {
            reader_lines.push(Line::from(Span::styled(
                art.url.as_str(),
                Style::default().fg(Color::DarkGray),
            )));
        }
        reader_lines.push(Line::from(""));
        if !art.abstract_text.is_empty() {
            reader_lines.push(Line::from(Span::styled(
                art.abstract_text.as_str(),
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::ITALIC),
            )));
            reader_lines.push(Line::from(""));
        }
        if n.detail_loading && art.content.is_empty() {
            reader_lines.push(Line::from(tr(lang, "loading")));
        } else if !art.content.is_empty() {
            for para in art.content.lines() {
                reader_lines.push(Line::from(para.to_string()));
                reader_lines.push(Line::from(""));
            }
        }
    } else {
        reader_lines.push(Line::from(Span::styled(
            tr(lang, "mkt_news_pick"),
            Style::default().fg(Color::DarkGray),
        )));
    }

    frame.render_widget(
        Paragraph::new(reader_lines)
            .block(
                Block::default()
                    .title(format!(
                        " {} {}",
                        tr(lang, "mkt_news_article"),
                        if n.detail_loading { "…" } else { "" }
                    ))
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(reader_border)),
            )
            .wrap(Wrap { trim: false })
            .scroll((n.article_scroll, 0)),
        cols[1],
    );

    frame.render_widget(
        Paragraph::new(format!(
            " {}  ·  {}",
            tr(lang, "mkt_news_hint"),
            tr(lang, "disclaimer")
        ))
        .block(Block::default().borders(Borders::TOP)),
        footer_area,
    );
}
