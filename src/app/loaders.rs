use super::{App, AppEvent, DetailPart, DetailState, FinancialsState, MarketPart, MarketState, Screen, ScreenerPart};
use crate::berkshire::evaluate_berkshire;
use crate::config::load_portfolio;
use crate::fireant::HistoryRow;
use crate::signals::evaluate;
use futures::stream::{self, StreamExt};
use std::collections::HashMap;
use std::time::Duration;

impl App {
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
            pending_parts: 9,
            ..Default::default()
        };
        self.stack.push(Screen::Detail(sym.clone()));
        self.spawn_detail_load(sym);
    }

    pub fn spawn_detail_load(&mut self, symbol: String) {
        self.detail_req_id = self.detail_req_id.wrapping_add(1);
        let req_id = self.detail_req_id;
        self.detail.loading = true;
        self.detail.pending_parts = 9;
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
                let res = c
                    .get_financials(&s, "Y")
                    .await
                    .map_err(|e| format!("financials: {e}"));
                let _ = tx.send(AppEvent::DetailPart {
                    req_id,
                    symbol: s,
                    part: DetailPart::FinancialsY(res),
                });
            });
        }
        {
            let (c, tx, s) = (client.clone(), tx.clone(), symbol.clone());
            tokio::spawn(async move {
                let res = c
                    .get_profile(&s)
                    .await
                    .map_err(|e| format!("profile: {e}"));
                let _ = tx.send(AppEvent::DetailPart {
                    req_id,
                    symbol: s,
                    part: DetailPart::Profile(res),
                });
            });
        }
        {
            let (c, tx, s) = (client.clone(), tx.clone(), symbol.clone());
            tokio::spawn(async move {
                let res = c
                    .get_holders(&s)
                    .await
                    .map_err(|e| format!("holders: {e}"));
                let _ = tx.send(AppEvent::DetailPart {
                    req_id,
                    symbol: s,
                    part: DetailPart::Holders(res),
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
            show_berkshire: false,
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
        self.screener.berkshire_scores.clear();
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
                        let (ind_res, rows_res, fund_res, fin_res, div_res) = tokio::join!(
                            c.get_indicators(&sym),
                            c.get_history_rows(&sym, 90),
                            c.get_fundamental(&sym),
                            c.get_financials(&sym, "Y"),
                            c.get_dividends(&sym),
                        );
                        let ind = ind_res.unwrap_or_default();
                        let rows = rows_res.unwrap_or_default();
                        let fund = fund_res.unwrap_or_default();
                        let fins = fin_res.unwrap_or_default();
                        let divs = div_res.unwrap_or_default();
                        if !ind.is_empty() || !rows.is_empty() || !fins.is_empty() {
                            let snapshot = evaluate(&sym, &ind, &rows);
                            let berkshire = evaluate_berkshire(&ind, &fund, &fins, &divs);
                            Some((snapshot, berkshire))
                        } else {
                            None
                        }
                    }
                })
                .buffer_unordered(5);
            while let Some(item) = futs.next().await {
                if let Some((snapshot, berkshire)) = item {
                    let _ = tx.send(AppEvent::ScreenerPart {
                        req_id,
                        part: ScreenerPart::Item {
                            snapshot,
                            berkshire,
                        },
                    });
                }
            }
            let _ = tx.send(AppEvent::ScreenerPart {
                req_id,
                part: ScreenerPart::Done,
            });
        });
    }

    pub fn open_news(&mut self) {
        self.stack.push(Screen::News);
        if self.news.items.is_empty() {
            self.spawn_news_page(self.news.page.max(1));
        }
    }

    pub fn spawn_news_page(&mut self, page: usize) {
        self.news_req_id = self.news_req_id.wrapping_add(1);
        let req_id = self.news_req_id;
        self.news.loading = true;
        self.news.error = None;
        self.news.page = page.max(1);
        let client = self.news_client.clone();
        let tx = self.tx.clone();
        tokio::spawn(async move {
            let result = client
                .fetch_page(page.max(1), crate::news::NEWS_PAGE_SIZE)
                .await
                .map_err(|e| e.to_string());
            let _ = tx.send(AppEvent::NewsPageLoaded { req_id, result });
        });
    }

    pub fn spawn_news_detail(&mut self, news_id: String) {
        self.news_detail_req_id = self.news_detail_req_id.wrapping_add(1);
        let req_id = self.news_detail_req_id;
        self.news.detail_loading = true;
        self.news.article_scroll = 0;
        self.news.reading = true;
        let client = self.news_client.clone();
        let tx = self.tx.clone();
        tokio::spawn(async move {
            let result = client.fetch_detail(&news_id).await.map_err(|e| e.to_string());
            let _ = tx.send(AppEvent::NewsDetailLoaded { req_id, result });
        });
    }

    pub(super) fn spawn_single_quote(&self, symbol: String) {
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

}
