mod events;
mod keys;
mod loaders;

use crate::alerts::AlertEngine;
use crate::berkshire::{BerkshireScore, Pillar};
use crate::config::{load_portfolio, Config, Holding};
use crate::feed::market_phase;
use crate::fireant::{
    CompanyProfile, Dividend, FinancialPeriod, FireAntClient, Fundamental, HistoryRow, Indicator,
    IndustrySnapshot, MajorHolder, Post, Quote, SymbolInfo,
};
use crate::news::{MarketNewsItem, NewsClient, NewsPage};
use crate::signals::SignalSnapshot;
#[cfg(test)]
use crate::signals::evaluate;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Screen {
    Watchlist,
    Detail(String),
    Profile(String),
    Financials(String),
    Portfolio,
    Market,
    Screener,
    News,
}

#[derive(Debug, Clone)]
pub enum Modal {
    WatchlistInput {
        original: Option<String>,
        input: String,
        error: Option<String>,
    },
    WatchlistDelete {
        symbol: String,
    },
    PositionInput {
        original_idx: Option<usize>,
        symbol: String,
        qty: String,
        cost: String,
        focus: usize, // 0=symbol, 1=qty, 2=cost
        error: Option<String>,
    },
    PositionDelete {
        index: usize,
        symbol: String,
    },
}

#[derive(Debug, Clone)]
pub struct Toast {
    pub text: String,
    pub is_error: bool,
    pub expires: Instant,
}

#[derive(Debug, Default)]
pub struct DetailState {
    pub symbol: String,
    pub loading: bool,
    pub pending_parts: u8,
    pub info: SymbolInfo,
    pub fund: Fundamental,
    pub indicators: HashMap<String, Indicator>,
    pub dividends: Vec<Dividend>,
    pub financials_y: Vec<FinancialPeriod>,
    pub profile: Option<CompanyProfile>,
    pub holders: Vec<MajorHolder>,
    pub rows: Vec<HistoryRow>,
    pub posts: Vec<Post>,
    pub signal: Option<SignalSnapshot>,
    pub berkshire: Option<BerkshireScore>,
    pub errors: Vec<String>,
    pub scroll: u16,
    pub profile_scroll: u16,
}

#[derive(Debug, Default)]
pub struct FinancialsState {
    pub symbol: String,
    pub period: String, // "Q" | "Y"
    pub loading: bool,
    pub show_berkshire: bool,
    pub cache: HashMap<String, Vec<FinancialPeriod>>,
    pub error: Option<String>,
}

#[derive(Debug, Default)]
pub struct MarketState {
    pub loading: bool,
    pub pending_parts: usize,
    pub indices: Vec<(String, Option<Quote>)>,
    pub movers: Vec<(String, Option<Quote>)>,
    pub industries: Vec<IndustrySnapshot>,
    pub selected_mover: usize,
    pub errors: Vec<String>,
}

#[derive(Debug, Default)]
pub struct ScreenerState {
    pub loading: bool,
    pub snapshots: Vec<SignalSnapshot>,
    pub berkshire_scores: HashMap<String, BerkshireScore>,
    pub total_universe: usize,
    pub filters: [bool; 7],
    pub sort_by_berkshire: bool,
    pub selected: usize,
}

#[derive(Debug, Default)]
pub struct NewsState {
    pub loading: bool,
    pub detail_loading: bool,
    pub page: usize,
    pub total_pages: usize,
    pub items: Vec<MarketNewsItem>,
    pub selected: usize,
    pub article: Option<MarketNewsItem>,
    pub article_scroll: u16,
    pub reading: bool,
    pub error: Option<String>,
}

#[derive(Debug)]
pub enum DetailPart {
    Symbol(Result<SymbolInfo, String>),
    Fundamental(Result<Fundamental, String>),
    Indicators(Result<HashMap<String, Indicator>, String>),
    Dividends(Result<Vec<Dividend>, String>),
    FinancialsY(Result<Vec<FinancialPeriod>, String>),
    Profile(Result<CompanyProfile, String>),
    Holders(Result<Vec<MajorHolder>, String>),
    Posts(Result<Vec<Post>, String>),
    History(Result<Vec<HistoryRow>, String>),
}

#[derive(Debug)]
pub enum MarketPart {
    Index {
        symbol: String,
        quote: Option<Quote>,
    },
    Industries(Result<Vec<IndustrySnapshot>, String>),
    MoversList {
        symbols: Vec<String>,
        error: Option<String>,
    },
    MoverQuote {
        symbol: String,
        quote: Option<Quote>,
    },
}

#[derive(Debug)]
pub enum ScreenerPart {
    Universe { total: usize },
    Item {
        snapshot: SignalSnapshot,
        berkshire: BerkshireScore,
    },
    Done,
}

#[derive(Debug)]
pub enum AppEvent {
    Quote(Quote),
    QuoteError(String),
    Phase(&'static str),
    PreviewLoaded {
        symbol: String,
        rows: Vec<HistoryRow>,
    },
    DetailPart {
        req_id: u64,
        symbol: String,
        part: DetailPart,
    },
    FinancialsLoaded {
        symbol: String,
        period: String,
        result: Result<Vec<FinancialPeriod>, String>,
    },
    PortfolioQuote {
        symbol: String,
        result: Result<Quote, String>,
    },
    PortfolioHistoryLoaded {
        req_id: u64,
        days: i64,
        curve: Vec<(String, f64)>,
    },
    MarketPart {
        req_id: u64,
        part: MarketPart,
    },
    ScreenerPart {
        req_id: u64,
        part: ScreenerPart,
    },
    NewsPageLoaded {
        req_id: u64,
        result: Result<NewsPage, String>,
    },
    NewsDetailLoaded {
        req_id: u64,
        result: Result<MarketNewsItem, String>,
    },
}

pub struct App {
    pub config: Config,
    pub client: FireAntClient,
    pub news_client: NewsClient,
    pub tx: mpsc::UnboundedSender<AppEvent>,
    pub feed_symbols: Arc<RwLock<Vec<String>>>,
    pub should_quit: bool,

    pub stack: Vec<Screen>,
    pub modal: Option<Modal>,
    pub toast: Option<Toast>,

    // Shared board state
    pub quotes: HashMap<String, Quote>,
    pub failed: HashMap<String, bool>,
    pub phase: &'static str,
    pub last_update: Option<String>,
    pub last_session_date: Option<String>,
    pub net_error: bool,
    pub alerts: AlertEngine,

    // Watchlist state
    pub wl_selected: usize,
    pub wl_order: usize, // 0=watchlist, 1=gainers, 2=losers

    // Portfolio state
    pub holdings: Vec<Holding>,
    pub pf_selected: usize,
    pub pf_quotes: HashMap<String, Option<Quote>>,
    pub pf_loading: bool,
    pub pf_range_days: i64,
    pub pf_history: Vec<(String, f64)>,
    pub pf_history_loading: bool,

    // Preview sparkline cache
    pub preview_cache: HashMap<String, (Instant, Vec<HistoryRow>)>,
    pub preview_symbol: String,

    // Subscreen states
    pub detail: DetailState,
    pub financials: FinancialsState,
    pub market: MarketState,
    pub screener: ScreenerState,
    pub news: NewsState,

    // Monotonic request IDs to ignore stale async responses
    pub detail_req_id: u64,
    pub market_req_id: u64,
    pub screener_req_id: u64,
    pub pf_history_req_id: u64,
    pub news_req_id: u64,
    pub news_detail_req_id: u64,
}

impl App {
    pub fn new(
        config: Config,
        client: FireAntClient,
        tx: mpsc::UnboundedSender<AppEvent>,
        feed_symbols: Arc<RwLock<Vec<String>>>,
    ) -> Self {
        let alerts = AlertEngine::new(config.alerts.clone());
        let holdings = load_portfolio();
        let phase = market_phase();
        Self {
            config,
            client,
            news_client: NewsClient::new().expect("failed to build news client"),
            tx,
            feed_symbols,
            should_quit: false,
            stack: vec![Screen::Watchlist],
            modal: None,
            toast: None,
            quotes: HashMap::new(),
            failed: HashMap::new(),
            phase,
            last_update: None,
            last_session_date: None,
            net_error: false,
            alerts,
            wl_selected: 0,
            wl_order: 0,
            holdings,
            pf_selected: 0,
            pf_quotes: HashMap::new(),
            pf_loading: false,
            pf_range_days: 90,
            pf_history: Vec::new(),
            pf_history_loading: false,
            preview_cache: HashMap::new(),
            preview_symbol: String::new(),
            detail: DetailState::default(),
            financials: FinancialsState::default(),
            market: MarketState::default(),
            screener: ScreenerState {
                sort_by_berkshire: true,
                ..Default::default()
            },
            news: NewsState {
                page: 1,
                total_pages: 1,
                ..Default::default()
            },
            detail_req_id: 0,
            market_req_id: 0,
            screener_req_id: 0,
            pf_history_req_id: 0,
            news_req_id: 0,
            news_detail_req_id: 0,
        }
    }

    pub fn current_screen(&self) -> &Screen {
        self.stack.last().unwrap_or(&Screen::Watchlist)
    }

    pub fn lang(&self) -> &str {
        &self.config.language
    }

    pub fn notify(&mut self, text: impl Into<String>, is_error: bool) {
        self.toast = Some(Toast {
            text: text.into(),
            is_error,
            expires: Instant::now() + Duration::from_secs(5),
        });
    }

    pub fn tick(&mut self) {
        if let Some(t) = &self.toast {
            if Instant::now() >= t.expires {
                self.toast = None;
            }
        }
    }

    pub fn sorted_watchlist(&self) -> Vec<String> {
        let mut list = self.config.watchlist.clone();
        if self.wl_order == 0 {
            return list;
        }
        let pos: HashMap<String, usize> = list
            .iter()
            .enumerate()
            .map(|(i, s)| (s.clone(), i))
            .collect();
        list.sort_by(|a, b| {
            let qa = self.quotes.get(a);
            let qb = self.quotes.get(b);
            match (qa, qb) {
                (Some(qa), Some(qb)) => {
                    let cmp = if self.wl_order == 1 {
                        qb.pct.partial_cmp(&qa.pct)
                    } else {
                        qa.pct.partial_cmp(&qb.pct)
                    };
                    cmp.unwrap_or(std::cmp::Ordering::Equal)
                        .then_with(|| pos[a].cmp(&pos[b]))
                }
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => pos[a].cmp(&pos[b]),
            }
        });
        list
    }

    pub fn selected_watchlist_symbol(&self) -> Option<String> {
        let list = self.sorted_watchlist();
        list.get(self.wl_selected.min(list.len().saturating_sub(1)))
            .cloned()
    }

    pub fn filtered_screener(&self) -> Vec<&SignalSnapshot> {
        let mut out: Vec<&SignalSnapshot> = self
            .screener
            .snapshots
            .iter()
            .filter(|s| {
                let bk = self.screener.berkshire_scores.get(&s.symbol);
                let f = &self.screener.filters;
                let ok_bk = !f[0]
                    || bk.and_then(|b| b.score).map(|sc| sc >= 70).unwrap_or(false);
                let ok_moat = !f[1]
                    || bk
                        .and_then(|b| b.pillar_score(Pillar::Moat))
                        .map(|sc| sc >= 75)
                        .unwrap_or(false);
                let ok_safe = !f[2] || bk.map(|b| b.red_flags.is_empty()).unwrap_or(false);
                let ok_val = !f[3]
                    || bk
                        .and_then(|b| b.pillar_score(Pillar::Valuation))
                        .map(|sc| sc >= 65)
                        .unwrap_or(false);
                let ok_cap = !f[4]
                    || bk
                        .and_then(|b| b.pillar_score(Pillar::CapitalAllocation))
                        .map(|sc| sc >= 70)
                        .unwrap_or(false);
                let ok_ma50 = !f[5] || s.above_ma50 == Some(true);
                let ok_flow = !f[6] || s.foreign_streak >= 3;
                ok_bk && ok_moat && ok_safe && ok_val && ok_cap && ok_ma50 && ok_flow
            })
            .collect();
        if self.screener.sort_by_berkshire {
            out.sort_by(|a, b| {
                let sa = self
                    .screener
                    .berkshire_scores
                    .get(&a.symbol)
                    .and_then(|x| x.score);
                let sb = self
                    .screener
                    .berkshire_scores
                    .get(&b.symbol)
                    .and_then(|x| x.score);
                sb.cmp(&sa).then_with(|| a.symbol.cmp(&b.symbol))
            });
        }
        out
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_app() -> App {
        let cfg = Config {
            language: "vi".to_string(),
            watchlist: vec!["FPT".to_string()],
            poll_interval: 10.0,
            alerts: Vec::new(),
        };
        let client = FireAntClient::new().unwrap();
        let (tx, _rx) = mpsc::unbounded_channel();
        let feed_symbols = Arc::new(RwLock::new(cfg.watchlist.clone()));
        App::new(cfg, client, tx, feed_symbols)
    }

    #[test]
    fn test_detail_progressive_and_stale_req_id() {
        let mut app = test_app();
        app.detail = DetailState {
            symbol: "FPT".to_string(),
            loading: true,
            pending_parts: 2,
            ..Default::default()
        };
        app.detail_req_id = 5;

        // Stale request ignored
        app.handle_event(AppEvent::DetailPart {
            req_id: 4,
            symbol: "FPT".to_string(),
            part: DetailPart::Symbol(Ok(SymbolInfo {
                name: "OLD".to_string(),
                exchange: "HOSE".to_string(),
            })),
        });
        assert_eq!(app.detail.pending_parts, 2);
        assert!(app.detail.info.name.is_empty());

        // Matching part updates state
        app.handle_event(AppEvent::DetailPart {
            req_id: 5,
            symbol: "FPT".to_string(),
            part: DetailPart::Symbol(Ok(SymbolInfo {
                name: "FPT Corp".to_string(),
                exchange: "HOSE".to_string(),
            })),
        });
        assert_eq!(app.detail.info.name, "FPT Corp");
        assert_eq!(app.detail.pending_parts, 1);
        assert!(app.detail.loading);

        // Final part completes loading
        app.handle_event(AppEvent::DetailPart {
            req_id: 5,
            symbol: "FPT".to_string(),
            part: DetailPart::Posts(Ok(Vec::new())),
        });
        assert_eq!(app.detail.pending_parts, 0);
        assert!(!app.detail.loading);
    }

    #[test]
    fn test_screener_progressive_sorted_and_stale_ignored() {
        let mut app = test_app();
        app.screener.loading = true;
        app.screener_req_id = 2;

        let make_snap = |sym: &str| evaluate(sym, &HashMap::new(), &[]);

        // Stale item ignored
        app.handle_event(AppEvent::ScreenerPart {
            req_id: 1,
            part: ScreenerPart::Item {
                snapshot: make_snap("ZZZ"),
                berkshire: crate::berkshire::evaluate_berkshire(
                    &HashMap::new(),
                    &Fundamental::default(),
                    &[],
                    &[],
                ),
            },
        });
        assert!(app.screener.snapshots.is_empty());

        app.handle_event(AppEvent::ScreenerPart {
            req_id: 2,
            part: ScreenerPart::Item {
                snapshot: make_snap("VNM"),
                berkshire: crate::berkshire::evaluate_berkshire(
                    &HashMap::new(),
                    &Fundamental::default(),
                    &[],
                    &[],
                ),
            },
        });
        app.handle_event(AppEvent::ScreenerPart {
            req_id: 2,
            part: ScreenerPart::Item {
                snapshot: make_snap("ACB"),
                berkshire: crate::berkshire::evaluate_berkshire(
                    &HashMap::new(),
                    &Fundamental::default(),
                    &[],
                    &[],
                ),
            },
        });
        assert!(app.screener.loading);
        assert_eq!(
            app.screener
                .snapshots
                .iter()
                .map(|s| s.symbol.as_str())
                .collect::<Vec<_>>(),
            vec!["ACB", "VNM"]
        );

        app.handle_event(AppEvent::ScreenerPart {
            req_id: 2,
            part: ScreenerPart::Done,
        });
        assert!(!app.screener.loading);
    }

    #[test]
    fn test_market_and_portfolio_history_stale_ignored() {
        let mut app = test_app();
        app.market_req_id = 3;
        app.market.loading = true;
        app.market.pending_parts = 1;
        app.market.indices = vec![("VNINDEX".to_string(), None)];

        app.handle_event(AppEvent::MarketPart {
            req_id: 2,
            part: MarketPart::Index {
                symbol: "VNINDEX".to_string(),
                quote: None,
            },
        });
        assert_eq!(app.market.pending_parts, 1);

        app.handle_event(AppEvent::MarketPart {
            req_id: 3,
            part: MarketPart::MoversList {
                symbols: vec!["FPT".to_string()],
                error: None,
            },
        });
        assert_eq!(app.market.movers.len(), 1);
        assert_eq!(app.market.pending_parts, 1);
        assert!(app.market.loading);

        app.pf_history_req_id = 7;
        app.pf_range_days = 90;
        app.pf_history_loading = true;
        app.handle_event(AppEvent::PortfolioHistoryLoaded {
            req_id: 6,
            days: 90,
            curve: vec![("2026-12-25".to_string(), 100.0)],
        });
        assert!(app.pf_history.is_empty());
        assert!(app.pf_history_loading);
    }

    #[test]
    fn test_position_input_validation_focus_and_decimal() {
        use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
        let mut app = test_app();
        app.modal = Some(Modal::PositionInput {
            original_idx: None,
            symbol: "FPT".to_string(),
            qty: "1.5".to_string(),
            cost: String::new(),
            focus: 1,
            error: None,
        });
        // Reject second decimal dot in qty
        app.handle_key(KeyEvent::new(KeyCode::Char('.'), KeyModifiers::NONE));
        match app.modal.as_ref().unwrap() {
            Modal::PositionInput { qty, .. } => assert_eq!(qty, "1.5"),
            _ => panic!("expected PositionInput"),
        }
        // Enter with missing cost moves focus to cost field and preserves qty
        app.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        match app.modal.as_ref().unwrap() {
            Modal::PositionInput {
                symbol,
                qty,
                focus,
                error,
                ..
            } => {
                assert_eq!(symbol, "FPT");
                assert_eq!(qty, "1.5");
                assert_eq!(*focus, 2);
                assert!(error.is_some());
            }
            _ => panic!("expected PositionInput"),
        }
    }

    #[test]
    fn test_financials_q_quits_and_watchlist_sort_preserves_symbol() {
        use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
        let mut app = test_app();
        app.stack.push(Screen::Financials("FPT".to_string()));
        app.handle_key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE));
        assert!(app.should_quit);

        let mut app2 = test_app();
        app2.config.watchlist = vec!["AAA".to_string(), "FPT".to_string()];
        app2.quotes.insert(
            "AAA".to_string(),
            Quote {
                symbol: "AAA".to_string(),
                last: 10_000.0,
                change: 0.0,
                pct: 0.0,
                volume: 100.0,
                date: "2026-12-25".to_string(),
            },
        );
        app2.quotes.insert(
            "FPT".to_string(),
            Quote {
                symbol: "FPT".to_string(),
                last: 100_000.0,
                change: 5_000.0,
                pct: 5.26,
                volume: 1000.0,
                date: "2026-12-25".to_string(),
            },
        );
        app2.wl_selected = 1; // FPT in watchlist order
        assert_eq!(app2.selected_watchlist_symbol().as_deref(), Some("FPT"));
        app2.handle_key(KeyEvent::new(KeyCode::Char('g'), KeyModifiers::NONE));
        // Now sorted by gainers (FPT first), selection must follow FPT to index 0
        assert_eq!(app2.wl_selected, 0);
        assert_eq!(app2.selected_watchlist_symbol().as_deref(), Some("FPT"));
    }

    #[tokio::test]
    async fn test_screener_clear_filters_and_news_autofocus() {
        use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
        let mut app = test_app();
        app.stack.push(Screen::Screener);
        app.screener.filters = [true, false, true, false, false, false, false];
        app.handle_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::NONE));
        assert_eq!(app.screener.filters, [false; 7]);

        let mut app2 = test_app();
        app2.stack.push(Screen::News);
        app2.news.items.push(MarketNewsItem {
            news_id: "1".to_string(),
            title: "Headline".to_string(),
            date: "2026-12-25".to_string(),
            time: "09:00".to_string(),
            source: "VNE".to_string(),
            tag_codes: "FPT".to_string(),
            url: String::new(),
            abstract_text: String::new(),
            content: String::new(),
        });
        assert!(!app2.news.reading);
        app2.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert!(app2.news.reading);
    }
}
