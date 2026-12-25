use crate::alerts::AlertEngine;
use crate::config::{load_portfolio, save_portfolio, Config, Holding};
use crate::feed::{market_phase, now_hhmmss_vn};
use crate::fireant::{
    Dividend, FinancialPeriod, FireAntClient, Fundamental, HistoryRow, Indicator, IndustrySnapshot,
    Post, Quote, SymbolInfo,
};
use crate::i18n::{fmt_alert_fired, tr};
use crate::signals::{evaluate, SignalSnapshot};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use futures::stream::{self, StreamExt};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Screen {
    Watchlist,
    Detail(String),
    Financials(String),
    Portfolio,
    Market,
    Screener,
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
    pub rows: Vec<HistoryRow>,
    pub posts: Vec<Post>,
    pub signal: Option<SignalSnapshot>,
    pub errors: Vec<String>,
    pub scroll: u16,
}

#[derive(Debug, Default)]
pub struct FinancialsState {
    pub symbol: String,
    pub period: String, // "Q" | "Y"
    pub loading: bool,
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
    pub total_universe: usize,
    pub filters: [bool; 4],
    pub selected: usize,
}

#[derive(Debug)]
pub enum DetailPart {
    Symbol(Result<SymbolInfo, String>),
    Fundamental(Result<Fundamental, String>),
    Indicators(Result<HashMap<String, Indicator>, String>),
    Dividends(Result<Vec<Dividend>, String>),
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
    Item(SignalSnapshot),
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
}

pub struct App {
    pub config: Config,
    pub client: FireAntClient,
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

    // Monotonic request IDs to ignore stale async responses
    pub detail_req_id: u64,
    pub market_req_id: u64,
    pub screener_req_id: u64,
    pub pf_history_req_id: u64,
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
            screener: ScreenerState::default(),
            detail_req_id: 0,
            market_req_id: 0,
            screener_req_id: 0,
            pf_history_req_id: 0,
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
        self.screener
            .snapshots
            .iter()
            .filter(|s| {
                self.screener
                    .filters
                    .iter()
                    .enumerate()
                    .all(|(i, &on)| !on || crate::signals::matches_filter(s, i))
            })
            .collect()
    }

    pub fn ensure_preview(&mut self, symbol: &str) {
        if symbol.is_empty() {
            return;
        }
        self.preview_symbol = symbol.to_string();
        if let Some((ts, rows)) = self.preview_cache.get(symbol) {
            if !rows.is_empty() && ts.elapsed() < Duration::from_secs(60) {
                return;
            }
        }
        let client = self.client.clone();
        let tx = self.tx.clone();
        let sym = symbol.to_string();
        tokio::spawn(async move {
            let rows = client.get_history_rows(&sym, 45).await.unwrap_or_default();
            let _ = tx.send(AppEvent::PreviewLoaded { symbol: sym, rows });
        });
    }

    pub fn open_detail(&mut self, symbol: String) {
        let sym = symbol.to_uppercase();
        self.detail = DetailState {
            symbol: sym.clone(),
            loading: true,
            pending_parts: 6,
            ..Default::default()
        };
        self.stack.push(Screen::Detail(sym.clone()));
        self.spawn_detail_load(sym);
    }

    pub fn spawn_detail_load(&mut self, symbol: String) {
        self.detail_req_id = self.detail_req_id.wrapping_add(1);
        let req_id = self.detail_req_id;
        self.detail.loading = true;
        self.detail.pending_parts = 6;
        self.detail.errors.clear();

        let client = self.client.clone();
        let tx = self.tx.clone();
        {
            let (c, tx, s) = (client.clone(), tx.clone(), symbol.clone());
            tokio::spawn(async move {
                let res = c.get_symbol(&s).await.map_err(|e| format!("symbol: {e}"));
                let _ = tx.send(AppEvent::DetailPart {
                    req_id,
                    symbol: s,
                    part: DetailPart::Symbol(res),
                });
            });
        }
        {
            let (c, tx, s) = (client.clone(), tx.clone(), symbol.clone());
            tokio::spawn(async move {
                let res = c
                    .get_fundamental(&s)
                    .await
                    .map_err(|e| format!("fundamental: {e}"));
                let _ = tx.send(AppEvent::DetailPart {
                    req_id,
                    symbol: s,
                    part: DetailPart::Fundamental(res),
                });
            });
        }
        {
            let (c, tx, s) = (client.clone(), tx.clone(), symbol.clone());
            tokio::spawn(async move {
                let res = c
                    .get_indicators(&s)
                    .await
                    .map_err(|e| format!("indicators: {e}"));
                let _ = tx.send(AppEvent::DetailPart {
                    req_id,
                    symbol: s,
                    part: DetailPart::Indicators(res),
                });
            });
        }
        {
            let (c, tx, s) = (client.clone(), tx.clone(), symbol.clone());
            tokio::spawn(async move {
                let res = c
                    .get_dividends(&s)
                    .await
                    .map_err(|e| format!("dividends: {e}"));
                let _ = tx.send(AppEvent::DetailPart {
                    req_id,
                    symbol: s,
                    part: DetailPart::Dividends(res),
                });
            });
        }
        {
            let (c, tx, s) = (client.clone(), tx.clone(), symbol.clone());
            tokio::spawn(async move {
                let res = c.get_posts(&s, 20).await.map_err(|e| format!("news: {e}"));
                let _ = tx.send(AppEvent::DetailPart {
                    req_id,
                    symbol: s,
                    part: DetailPart::Posts(res),
                });
            });
        }
        {
            let (c, tx, s) = (client, tx, symbol);
            tokio::spawn(async move {
                let res = c
                    .get_history_rows(&s, 365)
                    .await
                    .map_err(|e| format!("history: {e}"));
                let _ = tx.send(AppEvent::DetailPart {
                    req_id,
                    symbol: s,
                    part: DetailPart::History(res),
                });
            });
        }
    }

    pub fn open_financials(&mut self, symbol: String) {
        self.financials = FinancialsState {
            symbol: symbol.clone(),
            period: "Q".to_string(),
            loading: true,
            cache: HashMap::new(),
            error: None,
        };
        self.stack.push(Screen::Financials(symbol.clone()));
        self.spawn_financials_load(symbol, "Q".to_string());
    }

    pub fn spawn_financials_load(&mut self, symbol: String, period: String) {
        if self.financials.cache.contains_key(&period) {
            self.financials.period = period;
            self.financials.loading = false;
            self.financials.error = None;
            return;
        }
        self.financials.period = period.clone();
        self.financials.loading = true;
        self.financials.error = None;
        let client = self.client.clone();
        let tx = self.tx.clone();
        tokio::spawn(async move {
            let result = client
                .get_financials(&symbol, &period)
                .await
                .map_err(|e| e.to_string());
            let _ = tx.send(AppEvent::FinancialsLoaded {
                symbol,
                period,
                result,
            });
        });
    }

    pub fn open_portfolio(&mut self) {
        self.holdings = load_portfolio();
        self.pf_selected = self.pf_selected.min(self.holdings.len().saturating_sub(1));
        self.stack.push(Screen::Portfolio);
        self.spawn_portfolio_load();
        if let Some(h) = self.holdings.get(self.pf_selected) {
            let sym = h.symbol.clone();
            self.ensure_preview(&sym);
        }
    }

    pub fn spawn_portfolio_load(&mut self) {
        self.pf_loading = true;
        self.pf_quotes.clear();
        let client = self.client.clone();
        let tx = self.tx.clone();
        let symbols: Vec<String> = self.holdings.iter().map(|h| h.symbol.clone()).collect();
        if symbols.is_empty() {
            self.pf_loading = false;
            self.pf_history.clear();
            self.pf_history_loading = false;
            return;
        }
        for sym in symbols {
            let client = client.clone();
            let tx = tx.clone();
            tokio::spawn(async move {
                let result = client.get_last_quote(&sym).await.map_err(|e| e.to_string());
                let _ = tx.send(AppEvent::PortfolioQuote {
                    symbol: sym,
                    result,
                });
            });
        }
        self.spawn_portfolio_history();
    }

    pub fn spawn_portfolio_history(&mut self) {
        if self.holdings.is_empty() {
            self.pf_history.clear();
            self.pf_history_loading = false;
            return;
        }
        self.pf_history_req_id = self.pf_history_req_id.wrapping_add(1);
        let req_id = self.pf_history_req_id;
        self.pf_history_loading = true;
        let client = self.client.clone();
        let tx = self.tx.clone();
        let holdings = self.holdings.clone();
        let days = self.pf_range_days;
        tokio::spawn(async move {
            let results: Vec<(String, Vec<HistoryRow>)> = stream::iter(holdings.iter().cloned())
                .map(|h| {
                    let c = client.clone();
                    async move {
                        let rows = c.get_history_rows(&h.symbol, days).await.ok()?;
                        if rows.is_empty() {
                            None
                        } else {
                            Some((h.symbol, rows))
                        }
                    }
                })
                .buffer_unordered(5)
                .filter_map(|x| async move { x })
                .collect()
                .await;
            let histories: HashMap<String, Vec<HistoryRow>> = results.into_iter().collect();
            let curve = crate::ui::charts::compute_pnl_curve(&holdings, &histories);
            let _ = tx.send(AppEvent::PortfolioHistoryLoaded {
                req_id,
                days,
                curve,
            });
        });
    }

    pub fn open_market(&mut self) {
        self.market = MarketState {
            loading: true,
            ..Default::default()
        };
        self.stack.push(Screen::Market);
        self.spawn_market_load();
    }

    pub fn spawn_market_load(&mut self) {
        self.market_req_id = self.market_req_id.wrapping_add(1);
        let req_id = self.market_req_id;
        self.market.loading = true;
        self.market.pending_parts = 5; // 3 indices + industries + movers list
        self.market.indices = ["VNINDEX", "VN30", "HNXINDEX"]
            .into_iter()
            .map(|s| (s.to_string(), None))
            .collect();
        self.market.movers.clear();
        self.market.errors.clear();
        self.market.selected_mover = 0;

        let client = self.client.clone();
        let tx = self.tx.clone();
        for sym in ["VNINDEX", "VN30", "HNXINDEX"] {
            let (c, tx) = (client.clone(), tx.clone());
            let sym_owned = sym.to_string();
            tokio::spawn(async move {
                let q = c.get_last_quote(&sym_owned).await.ok();
                let _ = tx.send(AppEvent::MarketPart {
                    req_id,
                    part: MarketPart::Index {
                        symbol: sym_owned,
                        quote: q,
                    },
                });
            });
        }
        {
            let (c, tx) = (client.clone(), tx.clone());
            tokio::spawn(async move {
                let res = c
                    .get_icb_industries()
                    .await
                    .map(|mut inds| {
                        inds.sort_by(|a, b| {
                            b.change_pct
                                .abs()
                                .partial_cmp(&a.change_pct.abs())
                                .unwrap_or(std::cmp::Ordering::Equal)
                        });
                        inds.truncate(5);
                        inds
                    })
                    .map_err(|e| format!("industries: {e}"));
                let _ = tx.send(AppEvent::MarketPart {
                    req_id,
                    part: MarketPart::Industries(res),
                });
            });
        }
        {
            tokio::spawn(async move {
                match client.get_movers().await {
                    Ok(syms) => {
                        let top: Vec<String> = syms.into_iter().take(10).collect();
                        let _ = tx.send(AppEvent::MarketPart {
                            req_id,
                            part: MarketPart::MoversList {
                                symbols: top.clone(),
                                error: None,
                            },
                        });
                        let mut futs = stream::iter(top)
                            .map(|sym| {
                                let c = client.clone();
                                async move {
                                    let q = c.get_last_quote(&sym).await.ok();
                                    (sym, q)
                                }
                            })
                            .buffer_unordered(5);
                        while let Some((sym, quote)) = futs.next().await {
                            let _ = tx.send(AppEvent::MarketPart {
                                req_id,
                                part: MarketPart::MoverQuote { symbol: sym, quote },
                            });
                        }
                    }
                    Err(e) => {
                        let _ = tx.send(AppEvent::MarketPart {
                            req_id,
                            part: MarketPart::MoversList {
                                symbols: Vec::new(),
                                error: Some(format!("movers: {e}")),
                            },
                        });
                    }
                }
            });
        }
    }

    pub fn open_screener(&mut self) {
        self.screener.loading = true;
        self.stack.push(Screen::Screener);
        self.spawn_screener_load();
    }

    pub fn spawn_screener_load(&mut self) {
        self.screener_req_id = self.screener_req_id.wrapping_add(1);
        let req_id = self.screener_req_id;
        self.screener.loading = true;
        self.screener.snapshots.clear();
        self.screener.total_universe = 0;
        self.screener.selected = 0;
        let client = self.client.clone();
        let tx = self.tx.clone();
        let wl = self.config.watchlist.clone();
        tokio::spawn(async move {
            let mut universe: Vec<String> = Vec::new();
            for s in wl {
                if !universe.contains(&s) {
                    universe.push(s);
                }
            }
            if let Ok(movers) = client.get_movers().await {
                for s in movers {
                    if !universe.contains(&s) {
                        universe.push(s);
                    }
                }
            }
            universe.truncate(20);
            let _ = tx.send(AppEvent::ScreenerPart {
                req_id,
                part: ScreenerPart::Universe {
                    total: universe.len(),
                },
            });
            let mut futs = stream::iter(universe)
                .map(|sym| {
                    let c = client.clone();
                    async move {
                        let (ind_res, rows_res) =
                            tokio::join!(c.get_indicators(&sym), c.get_history_rows(&sym, 90));
                        let ind = ind_res.unwrap_or_default();
                        let rows = rows_res.unwrap_or_default();
                        if !ind.is_empty() || !rows.is_empty() {
                            Some(evaluate(&sym, &ind, &rows))
                        } else {
                            None
                        }
                    }
                })
                .buffer_unordered(5);
            while let Some(item) = futs.next().await {
                if let Some(snap) = item {
                    let _ = tx.send(AppEvent::ScreenerPart {
                        req_id,
                        part: ScreenerPart::Item(snap),
                    });
                }
            }
            let _ = tx.send(AppEvent::ScreenerPart {
                req_id,
                part: ScreenerPart::Done,
            });
        });
    }

    fn spawn_single_quote(&self, symbol: String) {
        let client = self.client.clone();
        let tx = self.tx.clone();
        tokio::spawn(async move {
            match client.get_last_quote(&symbol).await {
                Ok(q) => {
                    let _ = tx.send(AppEvent::Quote(q));
                }
                Err(_) => {
                    let _ = tx.send(AppEvent::QuoteError(symbol));
                }
            }
        });
    }

    pub fn handle_event(&mut self, ev: AppEvent) {
        match ev {
            AppEvent::Quote(q) => {
                self.net_error = false;
                self.failed.insert(q.symbol.clone(), false);
                self.last_session_date = Some(q.date.clone());
                self.last_update = Some(now_hhmmss_vn());
                for alert in self.alerts.evaluate(&q) {
                    let msg = fmt_alert_fired(
                        self.lang(),
                        &alert.symbol,
                        &alert.op,
                        alert.price,
                        q.last,
                    );
                    self.notify(msg, false);
                }
                self.quotes.insert(q.symbol.clone(), q);
            }
            AppEvent::QuoteError(sym) => {
                self.failed.insert(sym, true);
                if self
                    .config
                    .watchlist
                    .iter()
                    .all(|s| self.failed.get(s).copied().unwrap_or(false))
                {
                    self.net_error = true;
                }
            }
            AppEvent::Phase(phase) => {
                self.phase = phase;
            }
            AppEvent::PreviewLoaded { symbol, rows } => {
                self.preview_cache.insert(symbol, (Instant::now(), rows));
            }
            AppEvent::DetailPart {
                req_id,
                symbol,
                part,
            } => {
                if req_id != self.detail_req_id || self.detail.symbol != symbol {
                    return;
                }
                match part {
                    DetailPart::Symbol(Ok(v)) => self.detail.info = v,
                    DetailPart::Symbol(Err(e)) => self.detail.errors.push(e),
                    DetailPart::Fundamental(Ok(v)) => self.detail.fund = v,
                    DetailPart::Fundamental(Err(e)) => self.detail.errors.push(e),
                    DetailPart::Indicators(Ok(v)) => {
                        self.detail.indicators = v;
                        if !self.detail.rows.is_empty() || !self.detail.indicators.is_empty() {
                            self.detail.signal = Some(evaluate(
                                &self.detail.symbol,
                                &self.detail.indicators,
                                &self.detail.rows,
                            ));
                        }
                    }
                    DetailPart::Indicators(Err(e)) => self.detail.errors.push(e),
                    DetailPart::Dividends(Ok(v)) => self.detail.dividends = v,
                    DetailPart::Dividends(Err(e)) => self.detail.errors.push(e),
                    DetailPart::Posts(Ok(v)) => self.detail.posts = v,
                    DetailPart::Posts(Err(e)) => self.detail.errors.push(e),
                    DetailPart::History(Ok(v)) => {
                        self.detail.rows = v;
                        if !self.detail.rows.is_empty() || !self.detail.indicators.is_empty() {
                            self.detail.signal = Some(evaluate(
                                &self.detail.symbol,
                                &self.detail.indicators,
                                &self.detail.rows,
                            ));
                        }
                    }
                    DetailPart::History(Err(e)) => self.detail.errors.push(e),
                }
                self.detail.pending_parts = self.detail.pending_parts.saturating_sub(1);
                self.detail.loading = self.detail.pending_parts > 0;
            }
            AppEvent::FinancialsLoaded {
                symbol,
                period,
                result,
            } => {
                if self.financials.symbol == symbol {
                    self.financials.loading = false;
                    match result {
                        Ok(rows) => {
                            self.financials.cache.insert(period, rows);
                        }
                        Err(e) => {
                            self.financials.error = Some(e);
                        }
                    }
                }
            }
            AppEvent::PortfolioQuote { symbol, result } => {
                self.pf_quotes.insert(symbol, result.ok());
                if self.pf_quotes.len() >= self.holdings.len() {
                    self.pf_loading = false;
                }
            }
            AppEvent::PortfolioHistoryLoaded {
                req_id,
                days,
                curve,
            } => {
                if req_id == self.pf_history_req_id && days == self.pf_range_days {
                    self.pf_history = curve;
                    self.pf_history_loading = false;
                }
            }
            AppEvent::MarketPart { req_id, part } => {
                if req_id != self.market_req_id {
                    return;
                }
                match part {
                    MarketPart::Index { symbol, quote } => {
                        if let Some((_, slot)) =
                            self.market.indices.iter_mut().find(|(s, _)| s == &symbol)
                        {
                            *slot = quote;
                        }
                        self.market.pending_parts = self.market.pending_parts.saturating_sub(1);
                    }
                    MarketPart::Industries(Ok(inds)) => {
                        self.market.industries = inds;
                        self.market.pending_parts = self.market.pending_parts.saturating_sub(1);
                    }
                    MarketPart::Industries(Err(e)) => {
                        self.market.errors.push(e);
                        self.market.pending_parts = self.market.pending_parts.saturating_sub(1);
                    }
                    MarketPart::MoversList { symbols, error } => {
                        if let Some(e) = error {
                            self.market.errors.push(e);
                        }
                        self.market.pending_parts = self
                            .market
                            .pending_parts
                            .saturating_sub(1)
                            .saturating_add(symbols.len());
                        self.market.movers = symbols.into_iter().map(|s| (s, None)).collect();
                    }
                    MarketPart::MoverQuote { symbol, quote } => {
                        if let Some((_, slot)) =
                            self.market.movers.iter_mut().find(|(s, _)| s == &symbol)
                        {
                            *slot = quote;
                        }
                        self.market.pending_parts = self.market.pending_parts.saturating_sub(1);
                    }
                }
                self.market.loading = self.market.pending_parts > 0;
            }
            AppEvent::ScreenerPart { req_id, part } => {
                if req_id != self.screener_req_id {
                    return;
                }
                match part {
                    ScreenerPart::Universe { total } => {
                        self.screener.total_universe = total;
                    }
                    ScreenerPart::Item(snap) => {
                        if let Some(existing) = self
                            .screener
                            .snapshots
                            .iter_mut()
                            .find(|s| s.symbol == snap.symbol)
                        {
                            *existing = snap;
                        } else {
                            self.screener.snapshots.push(snap);
                            self.screener
                                .snapshots
                                .sort_by(|a, b| a.symbol.cmp(&b.symbol));
                        }
                    }
                    ScreenerPart::Done => {
                        self.screener.loading = false;
                    }
                }
            }
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.should_quit = true;
            return;
        }
        if self.modal.is_some() {
            self.handle_modal_key(key);
            return;
        }

        // Global language toggle
        if let KeyCode::Char('l') | KeyCode::Char('L') = key.code {
            self.config.language = if self.config.language == "vi" {
                "en".to_string()
            } else {
                "vi".to_string()
            };
            let _ = self.config.save();
            return;
        }

        match self.current_screen().clone() {
            Screen::Watchlist => self.handle_watchlist_key(key),
            Screen::Detail(sym) => match key.code {
                KeyCode::Esc => {
                    self.stack.pop();
                }
                KeyCode::Char('q') | KeyCode::Char('Q') => self.should_quit = true,
                KeyCode::Char('f') | KeyCode::Char('F') => self.open_financials(sym),
                KeyCode::Char('r') | KeyCode::Char('R') => {
                    self.detail.loading = true;
                    self.spawn_detail_load(sym);
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    self.detail.scroll = self.detail.scroll.saturating_add(1);
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    self.detail.scroll = self.detail.scroll.saturating_sub(1);
                }
                _ => {}
            },
            Screen::Financials(sym) => match key.code {
                KeyCode::Esc => {
                    self.stack.pop();
                }
                KeyCode::Char('q') | KeyCode::Char('Q') => {
                    self.spawn_financials_load(sym, "Q".to_string());
                }
                KeyCode::Char('y') | KeyCode::Char('Y') => {
                    self.spawn_financials_load(sym, "Y".to_string());
                }
                _ => {}
            },
            Screen::Portfolio => self.handle_portfolio_key(key),
            Screen::Market => match key.code {
                KeyCode::Esc => {
                    self.stack.pop();
                }
                KeyCode::Char('q') | KeyCode::Char('Q') => self.should_quit = true,
                KeyCode::Char('r') | KeyCode::Char('R') => self.spawn_market_load(),
                KeyCode::Down | KeyCode::Char('j') => {
                    if !self.market.movers.is_empty() {
                        self.market.selected_mover =
                            (self.market.selected_mover + 1) % self.market.movers.len();
                    }
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    if !self.market.movers.is_empty() {
                        self.market.selected_mover = if self.market.selected_mover == 0 {
                            self.market.movers.len() - 1
                        } else {
                            self.market.selected_mover - 1
                        };
                    }
                }
                KeyCode::Enter => {
                    if let Some((sym, _)) = self.market.movers.get(self.market.selected_mover) {
                        self.open_detail(sym.clone());
                    }
                }
                _ => {}
            },
            Screen::Screener => match key.code {
                KeyCode::Esc => {
                    self.stack.pop();
                }
                KeyCode::Char('q') | KeyCode::Char('Q') => self.should_quit = true,
                KeyCode::Char('r') | KeyCode::Char('R') => self.spawn_screener_load(),
                KeyCode::Char(c @ '1'..='4') => {
                    let idx = (c as usize) - ('1' as usize);
                    self.screener.filters[idx] = !self.screener.filters[idx];
                    self.screener.selected = 0;
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    let len = self.filtered_screener().len();
                    if len > 0 {
                        self.screener.selected = (self.screener.selected + 1) % len;
                    }
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    let len = self.filtered_screener().len();
                    if len > 0 {
                        self.screener.selected = if self.screener.selected == 0 {
                            len - 1
                        } else {
                            self.screener.selected - 1
                        };
                    }
                }
                KeyCode::Enter => {
                    let sym = self
                        .filtered_screener()
                        .get(self.screener.selected)
                        .map(|s| s.symbol.clone());
                    if let Some(s) = sym {
                        self.open_detail(s);
                    }
                }
                _ => {}
            },
        }
    }

    fn handle_watchlist_key(&mut self, key: KeyEvent) {
        let len = self.config.watchlist.len();
        match key.code {
            KeyCode::Char('q') | KeyCode::Char('Q') => self.should_quit = true,
            KeyCode::Down | KeyCode::Char('j') => {
                if len > 0 {
                    self.wl_selected = (self.wl_selected + 1) % len;
                    if let Some(sym) = self.selected_watchlist_symbol() {
                        self.ensure_preview(&sym);
                    }
                }
            }
            KeyCode::Up | KeyCode::Char('k') => {
                if len > 0 {
                    self.wl_selected = if self.wl_selected == 0 {
                        len - 1
                    } else {
                        self.wl_selected - 1
                    };
                    if let Some(sym) = self.selected_watchlist_symbol() {
                        self.ensure_preview(&sym);
                    }
                }
            }
            KeyCode::Char('g') | KeyCode::Char('G') => {
                self.wl_order = (self.wl_order + 1) % 3;
            }
            KeyCode::Char('a') | KeyCode::Char('A') => {
                self.modal = Some(Modal::WatchlistInput {
                    original: None,
                    input: String::new(),
                    error: None,
                });
            }
            KeyCode::Char('e') | KeyCode::Char('E') => {
                if let Some(sym) = self.selected_watchlist_symbol() {
                    self.modal = Some(Modal::WatchlistInput {
                        original: Some(sym.clone()),
                        input: sym,
                        error: None,
                    });
                }
            }
            KeyCode::Char('d') | KeyCode::Char('D') => {
                if self.config.watchlist.len() <= 1 {
                    self.notify(tr(self.lang(), "watchlist_min_one"), true);
                } else if let Some(sym) = self.selected_watchlist_symbol() {
                    self.modal = Some(Modal::WatchlistDelete { symbol: sym });
                }
            }
            KeyCode::Enter => {
                if let Some(sym) = self.selected_watchlist_symbol() {
                    self.open_detail(sym);
                }
            }
            KeyCode::Char('m') | KeyCode::Char('M') => self.open_market(),
            KeyCode::Char('p') | KeyCode::Char('P') => self.open_portfolio(),
            KeyCode::Char('s') | KeyCode::Char('S') => self.open_screener(),
            _ => {}
        }
    }

    fn handle_portfolio_key(&mut self, key: KeyEvent) {
        let len = self.holdings.len();
        match key.code {
            KeyCode::Esc => {
                self.stack.pop();
            }
            KeyCode::Char('q') | KeyCode::Char('Q') => self.should_quit = true,
            KeyCode::Down | KeyCode::Char('j') => {
                if len > 0 {
                    self.pf_selected = (self.pf_selected + 1) % len;
                    let sym = self.holdings[self.pf_selected].symbol.clone();
                    self.ensure_preview(&sym);
                }
            }
            KeyCode::Up | KeyCode::Char('k') => {
                if len > 0 {
                    self.pf_selected = if self.pf_selected == 0 {
                        len - 1
                    } else {
                        self.pf_selected - 1
                    };
                    let sym = self.holdings[self.pf_selected].symbol.clone();
                    self.ensure_preview(&sym);
                }
            }
            KeyCode::Char('a') | KeyCode::Char('A') => {
                self.modal = Some(Modal::PositionInput {
                    original_idx: None,
                    symbol: String::new(),
                    qty: String::new(),
                    cost: String::new(),
                    focus: 0,
                    error: None,
                });
            }
            KeyCode::Char('e') | KeyCode::Char('E') => {
                if let Some(h) = self.holdings.get(self.pf_selected) {
                    self.modal = Some(Modal::PositionInput {
                        original_idx: Some(self.pf_selected),
                        symbol: h.symbol.clone(),
                        qty: format!("{}", h.qty),
                        cost: format!("{}", h.avg_cost),
                        focus: 1,
                        error: None,
                    });
                }
            }
            KeyCode::Char('d') | KeyCode::Char('D') => {
                if let Some(h) = self.holdings.get(self.pf_selected) {
                    self.modal = Some(Modal::PositionDelete {
                        index: self.pf_selected,
                        symbol: h.symbol.clone(),
                    });
                }
            }
            KeyCode::Char('r') | KeyCode::Char('R') => self.spawn_portfolio_load(),
            KeyCode::Char('t') | KeyCode::Char('T') => {
                self.pf_range_days = match self.pf_range_days {
                    90 => 180,
                    180 => 365,
                    _ => 90,
                };
                self.spawn_portfolio_history();
            }
            KeyCode::Enter => {
                if let Some(h) = self.holdings.get(self.pf_selected) {
                    self.open_detail(h.symbol.clone());
                }
            }
            _ => {}
        }
    }

    fn handle_modal_key(&mut self, key: KeyEvent) {
        let Some(modal) = self.modal.take() else {
            return;
        };
        match modal {
            Modal::WatchlistDelete { symbol } => match key.code {
                KeyCode::Esc | KeyCode::Char('n') | KeyCode::Char('N') => {}
                KeyCode::Char('y') | KeyCode::Char('Y') => {
                    if self.config.watchlist.len() <= 1 {
                        self.notify(tr(self.lang(), "watchlist_min_one"), true);
                        return;
                    }
                    let old = self.config.watchlist.clone();
                    self.config.watchlist.retain(|s| s != &symbol);
                    if let Err(e) = self.config.save() {
                        self.config.watchlist = old;
                        self.notify(e.to_string(), true);
                        return;
                    }
                    self.failed.remove(&symbol);
                    if let Ok(mut fs) = self.feed_symbols.write() {
                        *fs = self.config.watchlist.clone();
                    }
                    self.wl_selected = self
                        .wl_selected
                        .min(self.config.watchlist.len().saturating_sub(1));
                    if let Some(sym) = self.selected_watchlist_symbol() {
                        self.ensure_preview(&sym);
                    }
                }
                _ => self.modal = Some(Modal::WatchlistDelete { symbol }),
            },
            Modal::WatchlistInput {
                original,
                mut input,
                mut error,
            } => match key.code {
                KeyCode::Esc => {}
                KeyCode::Backspace => {
                    input.pop();
                    error = None;
                    self.modal = Some(Modal::WatchlistInput {
                        original,
                        input,
                        error,
                    });
                }
                KeyCode::Char(c) if c.is_ascii_alphanumeric() => {
                    if input.len() < 12 {
                        input.push(c.to_ascii_uppercase());
                    }
                    error = None;
                    self.modal = Some(Modal::WatchlistInput {
                        original,
                        input,
                        error,
                    });
                }
                KeyCode::Enter => {
                    let sym = input.trim().to_uppercase();
                    if sym.is_empty() || !sym.chars().all(|c| c.is_ascii_alphanumeric()) {
                        error = Some(tr(self.lang(), "invalid_symbol").to_string());
                        self.modal = Some(Modal::WatchlistInput {
                            original,
                            input,
                            error,
                        });
                        return;
                    }
                    let is_dup = match &original {
                        Some(orig) => sym != *orig && self.config.watchlist.contains(&sym),
                        None => self.config.watchlist.contains(&sym),
                    };
                    if is_dup {
                        error = Some(tr(self.lang(), "duplicate_symbol").to_string());
                        self.modal = Some(Modal::WatchlistInput {
                            original,
                            input,
                            error,
                        });
                        return;
                    }
                    let old = self.config.watchlist.clone();
                    if let Some(orig) = &original {
                        if let Some(pos) = self.config.watchlist.iter().position(|s| s == orig) {
                            self.config.watchlist[pos] = sym.clone();
                        }
                    } else {
                        self.config.watchlist.push(sym.clone());
                    }
                    if let Err(e) = self.config.save() {
                        self.config.watchlist = old;
                        self.notify(e.to_string(), true);
                        return;
                    }
                    if let Ok(mut fs) = self.feed_symbols.write() {
                        *fs = self.config.watchlist.clone();
                    }
                    if !self.quotes.contains_key(&sym) {
                        self.spawn_single_quote(sym.clone());
                    }
                    self.ensure_preview(&sym);
                }
                _ => {
                    self.modal = Some(Modal::WatchlistInput {
                        original,
                        input,
                        error,
                    });
                }
            },
            Modal::PositionDelete { index, symbol } => match key.code {
                KeyCode::Esc | KeyCode::Char('n') | KeyCode::Char('N') => {}
                KeyCode::Char('y') | KeyCode::Char('Y') => {
                    let mut updated = self.holdings.clone();
                    if index < updated.len() {
                        updated.remove(index);
                    }
                    if let Err(e) = save_portfolio(&updated) {
                        self.notify(e.to_string(), true);
                        return;
                    }
                    self.holdings = updated;
                    self.pf_selected = self
                        .pf_selected
                        .min(self.holdings.len().saturating_sub(1));
                    self.spawn_portfolio_load();
                }
                _ => {
                    self.modal = Some(Modal::PositionDelete { index, symbol });
                }
            },
            Modal::PositionInput {
                original_idx,
                mut symbol,
                mut qty,
                mut cost,
                mut focus,
                mut error,
            } => match key.code {
                KeyCode::Esc => {}
                KeyCode::Tab => {
                    let start = if original_idx.is_some() { 1 } else { 0 };
                    focus = if focus >= 2 { start } else { focus + 1 };
                    self.modal = Some(Modal::PositionInput {
                        original_idx,
                        symbol,
                        qty,
                        cost,
                        focus,
                        error,
                    });
                }
                KeyCode::BackTab => {
                    let start = if original_idx.is_some() { 1 } else { 0 };
                    focus = if focus <= start { 2 } else { focus - 1 };
                    self.modal = Some(Modal::PositionInput {
                        original_idx,
                        symbol,
                        qty,
                        cost,
                        focus,
                        error,
                    });
                }
                KeyCode::Backspace => {
                    match focus {
                        0 if original_idx.is_none() => {
                            symbol.pop();
                        }
                        1 => {
                            qty.pop();
                        }
                        2 => {
                            cost.pop();
                        }
                        _ => {}
                    }
                    error = None;
                    self.modal = Some(Modal::PositionInput {
                        original_idx,
                        symbol,
                        qty,
                        cost,
                        focus,
                        error,
                    });
                }
                KeyCode::Char(c) => {
                    match focus {
                        0 if original_idx.is_none() && c.is_ascii_alphanumeric() => {
                            if symbol.len() < 12 {
                                symbol.push(c.to_ascii_uppercase());
                            }
                        }
                        1 if c.is_ascii_digit() || c == '.' => qty.push(c),
                        2 if c.is_ascii_digit() || c == '.' => cost.push(c),
                        _ => {}
                    }
                    error = None;
                    self.modal = Some(Modal::PositionInput {
                        original_idx,
                        symbol,
                        qty,
                        cost,
                        focus,
                        error,
                    });
                }
                KeyCode::Enter => {
                    let sym = symbol.trim().to_uppercase();
                    let qv = qty.trim().parse::<f64>().unwrap_or(0.0);
                    let cv = cost.trim().parse::<f64>().unwrap_or(0.0);
                    if sym.is_empty()
                        || !sym.chars().all(|c| c.is_ascii_alphanumeric())
                        || qv <= 0.0
                        || cv <= 0.0
                        || !(qv * cv).is_finite()
                    {
                        error = Some(tr(self.lang(), "invalid_position").to_string());
                        self.modal = Some(Modal::PositionInput {
                            original_idx,
                            symbol,
                            qty,
                            cost,
                            focus,
                            error,
                        });
                        return;
                    }
                    if original_idx.is_none() && self.holdings.iter().any(|h| h.symbol == sym) {
                        error = Some(tr(self.lang(), "duplicate_position").to_string());
                        self.modal = Some(Modal::PositionInput {
                            original_idx,
                            symbol,
                            qty,
                            cost,
                            focus,
                            error,
                        });
                        return;
                    }
                    let mut updated = self.holdings.clone();
                    let item = Holding {
                        symbol: sym.clone(),
                        qty: qv,
                        avg_cost: cv,
                    };
                    if let Some(idx) = original_idx {
                        if idx < updated.len() {
                            updated[idx] = item;
                        }
                    } else {
                        updated.push(item);
                    }
                    if let Err(e) = save_portfolio(&updated) {
                        self.notify(e.to_string(), true);
                        return;
                    }
                    self.holdings = updated;
                    self.spawn_portfolio_load();
                    self.ensure_preview(&sym);
                }
                _ => {
                    self.modal = Some(Modal::PositionInput {
                        original_idx,
                        symbol,
                        qty,
                        cost,
                        focus,
                        error,
                    });
                }
            },
        }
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
            part: ScreenerPart::Item(make_snap("ZZZ")),
        });
        assert!(app.screener.snapshots.is_empty());

        app.handle_event(AppEvent::ScreenerPart {
            req_id: 2,
            part: ScreenerPart::Item(make_snap("VNM")),
        });
        app.handle_event(AppEvent::ScreenerPart {
            req_id: 2,
            part: ScreenerPart::Item(make_snap("ACB")),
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
}
