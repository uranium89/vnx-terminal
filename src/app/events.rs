use super::{App, AppEvent, DetailPart, MarketPart, ScreenerPart};
use crate::berkshire::evaluate_berkshire;
use crate::feed::now_hhmmss_vn;
use crate::i18n::fmt_alert_fired;
use crate::signals::evaluate;
use std::time::Instant;

impl App {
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
                    DetailPart::Fundamental(Ok(v)) => {
                        self.detail.fund = v;
                        if !self.detail.financials_y.is_empty() || !self.detail.indicators.is_empty()
                        {
                            self.detail.berkshire = Some(evaluate_berkshire(
                                &self.detail.indicators,
                                &self.detail.fund,
                                &self.detail.financials_y,
                                &self.detail.dividends,
                            ));
                        }
                    }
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
                        if !self.detail.financials_y.is_empty() || !self.detail.indicators.is_empty()
                        {
                            self.detail.berkshire = Some(evaluate_berkshire(
                                &self.detail.indicators,
                                &self.detail.fund,
                                &self.detail.financials_y,
                                &self.detail.dividends,
                            ));
                        }
                    }
                    DetailPart::Indicators(Err(e)) => self.detail.errors.push(e),
                    DetailPart::Dividends(Ok(v)) => {
                        self.detail.dividends = v;
                        if !self.detail.financials_y.is_empty() || !self.detail.indicators.is_empty()
                        {
                            self.detail.berkshire = Some(evaluate_berkshire(
                                &self.detail.indicators,
                                &self.detail.fund,
                                &self.detail.financials_y,
                                &self.detail.dividends,
                            ));
                        }
                    }
                    DetailPart::Dividends(Err(e)) => self.detail.errors.push(e),
                    DetailPart::FinancialsY(Ok(v)) => {
                        self.detail.financials_y = v;
                        self.detail.berkshire = Some(evaluate_berkshire(
                            &self.detail.indicators,
                            &self.detail.fund,
                            &self.detail.financials_y,
                            &self.detail.dividends,
                        ));
                    }
                    DetailPart::FinancialsY(Err(e)) => self.detail.errors.push(e),
                    DetailPart::Profile(Ok(v)) => self.detail.profile = Some(v),
                    DetailPart::Profile(Err(e)) => self.detail.errors.push(e),
                    DetailPart::Holders(Ok(v)) => self.detail.holders = v,
                    DetailPart::Holders(Err(e)) => self.detail.errors.push(e),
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
                    ScreenerPart::Item {
                        snapshot,
                        berkshire,
                    } => {
                        let sym = snapshot.symbol.clone();
                        self.screener.berkshire_scores.insert(sym.clone(), berkshire);
                        if let Some(existing) = self
                            .screener
                            .snapshots
                            .iter_mut()
                            .find(|s| s.symbol == sym)
                        {
                            *existing = snapshot;
                        } else {
                            self.screener.snapshots.push(snapshot);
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
            AppEvent::NewsPageLoaded { req_id, result } => {
                if req_id != self.news_req_id {
                    return;
                }
                self.news.loading = false;
                match result {
                    Ok(p) => {
                        self.news.page = p.page;
                        self.news.total_pages = p.total_pages;
                        self.news.items = p.items;
                        self.news.selected = 0;
                        self.news.reading = false;
                        self.news.error = None;
                    }
                    Err(e) => {
                        self.news.error = Some(e);
                    }
                }
            }
            AppEvent::NewsDetailLoaded { req_id, result } => {
                if req_id != self.news_detail_req_id {
                    return;
                }
                self.news.detail_loading = false;
                match result {
                    Ok(item) => {
                        self.news.article = Some(item);
                        self.news.article_scroll = 0;
                        self.news.error = None;
                    }
                    Err(e) => {
                        self.news.error = Some(e);
                    }
                }
            }
        }
    }

}
