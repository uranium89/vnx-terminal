use crate::app::{App, Screen};
use ratatui::style::{Color, Modifier, Style};

pub const HEADER_BG: Color = Color::Rgb(20, 45, 80);
pub const HEADER_OFFLINE_BG: Color = Color::Rgb(110, 70, 0);
pub const HEADER_FG: Color = Color::White;
pub const HIGHLIGHT_BG: Color = Color::Rgb(40, 60, 90);
pub const BORDER_ACTIVE: Color = Color::Cyan;
pub const BORDER_INACTIVE: Color = Color::DarkGray;
pub const TEXT_PRIMARY: Color = Color::White;
pub const TEXT_MUTED: Color = Color::DarkGray;
pub const TEXT_LABEL: Color = Color::Gray;
pub const ACCENT: Color = Color::Cyan;
pub const STATUS_UP: Color = Color::Green;
pub const STATUS_DOWN: Color = Color::Red;
pub const STATUS_FLAT: Color = Color::Yellow;
pub const STATUS_WARN: Color = Color::Yellow;
pub const STATUS_ERROR: Color = Color::Red;
pub const CHART_GRID: Color = Color::Rgb(50, 50, 60);

pub fn header_style() -> Style {
    Style::default()
        .bg(HEADER_BG)
        .fg(HEADER_FG)
        .add_modifier(Modifier::BOLD)
}

pub fn header_offline_style() -> Style {
    Style::default()
        .bg(HEADER_OFFLINE_BG)
        .fg(HEADER_FG)
        .add_modifier(Modifier::BOLD)
}

pub fn highlight_style() -> Style {
    Style::default()
        .bg(HIGHLIGHT_BG)
        .add_modifier(Modifier::BOLD)
}

pub fn col_header_style() -> Style {
    Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)
}

pub fn change_color(value: f64) -> Color {
    if value > 0.0 {
        STATUS_UP
    } else if value < 0.0 {
        STATUS_DOWN
    } else {
        STATUS_FLAT
    }
}

pub fn change_glyph(value: f64) -> &'static str {
    if value > 0.0 {
        "▲"
    } else if value < 0.0 {
        "▼"
    } else {
        "–"
    }
}

pub fn screen_label(screen: &Screen, lang: &str) -> String {
    let en = lang == "en";
    match screen {
        Screen::Watchlist => {
            if en {
                "Watchlist".to_string()
            } else {
                "Bảng giá".to_string()
            }
        }
        Screen::Detail(sym) => sym.clone(),
        Screen::Profile(_) => {
            if en {
                "Profile".to_string()
            } else {
                "Hồ sơ".to_string()
            }
        }
        Screen::Financials(_) => {
            if en {
                "Financials".to_string()
            } else {
                "BCTC".to_string()
            }
        }
        Screen::Portfolio => {
            if en {
                "Portfolio".to_string()
            } else {
                "Danh mục".to_string()
            }
        }
        Screen::Market => {
            if en {
                "Market".to_string()
            } else {
                "Thị trường".to_string()
            }
        }
        Screen::Screener => {
            if en {
                "Screener".to_string()
            } else {
                "Bộ lọc".to_string()
            }
        }
        Screen::News => {
            if en {
                "News".to_string()
            } else {
                "Tin tức".to_string()
            }
        }
    }
}

pub fn breadcrumb(app: &App) -> String {
    if app.stack.len() <= 1 {
        return String::new();
    }
    let lang = app.lang();
    app.stack
        .iter()
        .map(|s| screen_label(s, lang))
        .collect::<Vec<_>>()
        .join(" › ")
}
