mod alerts;
mod app;
mod berkshire;
mod config;
mod feed;
mod fireant;
mod i18n;
mod news;
mod signals;
mod ui;

use anyhow::Result;
use app::{App, AppEvent};
use config::load_config;
use crossterm::event::{Event, EventStream, KeyEventKind};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use feed::{market_phase, today_iso_vn};
use fireant::FireAntClient;
use futures::StreamExt;
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use std::io;
use std::sync::{Arc, RwLock};
use std::time::Duration;
use tokio::sync::mpsc;

async fn run_feed(
    client: FireAntClient,
    symbols: Arc<RwLock<Vec<String>>>,
    tx: mpsc::UnboundedSender<AppEvent>,
    interval_secs: f64,
) {
    let mut last_phase: Option<&'static str> = None;
    let mut snapshot_day: Option<String> = None;

    loop {
        let phase = market_phase();
        if last_phase != Some(phase) {
            let _ = tx.send(AppEvent::Phase(phase));
            last_phase = Some(phase);
        }

        let should_fetch = if phase == "open" {
            true
        } else {
            let today = today_iso_vn();
            if snapshot_day.as_deref() != Some(today.as_str()) {
                snapshot_day = Some(today);
                true
            } else {
                false
            }
        };

        if should_fetch {
            let list = symbols.read().map(|v| v.clone()).unwrap_or_default();
            for sym in list {
                match client.get_last_quote(&sym).await {
                    Ok(q) => {
                        let _ = tx.send(AppEvent::Quote(q));
                    }
                    Err(_) => {
                        let _ = tx.send(AppEvent::QuoteError(sym));
                    }
                }
                tokio::time::sleep(Duration::from_millis(120)).await;
            }
        }

        let sleep_secs = if phase == "open" {
            interval_secs.max(2.0)
        } else {
            60.0
        };
        tokio::time::sleep(Duration::from_secs_f64(sleep_secs)).await;
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let cfg = load_config();
    let client = FireAntClient::new()?;
    let feed_symbols = Arc::new(RwLock::new(cfg.watchlist.clone()));
    let (tx, mut rx) = mpsc::unbounded_channel::<AppEvent>();

    let poll_interval = cfg.poll_interval;
    let mut app = App::new(cfg, client.clone(), tx.clone(), Arc::clone(&feed_symbols));

    // Initial preview for first symbol
    if let Some(sym) = app.selected_watchlist_symbol() {
        app.ensure_preview(&sym);
    }

    tokio::spawn(run_feed(client, feed_symbols, tx, poll_interval));

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let res = run_loop(&mut terminal, &mut app, &mut rx).await;

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    res
}

fn should_redraw_after_tick(had_toast: bool, has_toast: bool) -> bool {
    had_toast && !has_toast
}

async fn run_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
    rx: &mut mpsc::UnboundedReceiver<AppEvent>,
) -> Result<()> {
    let mut events = EventStream::new();
    let mut tick = tokio::time::interval(Duration::from_millis(200));
    let mut dirty = true;

    loop {
        if dirty {
            terminal.draw(|f| ui::draw(f, app))?;
            dirty = false;
        }

        tokio::select! {
            Some(ev) = rx.recv() => {
                app.handle_event(ev);
                while let Ok(more) = rx.try_recv() {
                    app.handle_event(more);
                }
                dirty = true;
            }
            maybe_term = events.next() => {
                match maybe_term {
                    Some(Ok(Event::Key(key))) if key.kind == KeyEventKind::Press => {
                        app.handle_key(key);
                        dirty = true;
                    }
                    Some(Ok(Event::Resize(_, _))) => {
                        dirty = true;
                    }
                    _ => {}
                }
            }
            _ = tick.tick() => {
                let had_toast = app.toast.is_some();
                app.tick();
                if should_redraw_after_tick(had_toast, app.toast.is_some()) {
                    dirty = true;
                }
            }
        }

        if app.should_quit {
            break;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_should_redraw_after_tick() {
        assert!(!should_redraw_after_tick(false, false));
        assert!(!should_redraw_after_tick(true, true));
        assert!(should_redraw_after_tick(true, false));
        assert!(!should_redraw_after_tick(false, true));
    }
}
