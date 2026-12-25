use super::{App, Modal, Screen};
use crate::config::{save_portfolio, Holding};
use crate::i18n::tr;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

impl App {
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
                KeyCode::Char('i') | KeyCode::Char('I') => {
                    self.detail.profile_scroll = 0;
                    self.stack.push(Screen::Profile(sym));
                }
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
            Screen::Profile(sym) => match key.code {
                KeyCode::Esc => {
                    self.stack.pop();
                }
                KeyCode::Char('q') | KeyCode::Char('Q') => self.should_quit = true,
                KeyCode::Char('r') | KeyCode::Char('R') => {
                    self.spawn_detail_load(sym);
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    self.detail.profile_scroll = self.detail.profile_scroll.saturating_add(1);
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    self.detail.profile_scroll = self.detail.profile_scroll.saturating_sub(1);
                }
                _ => {}
            },
            Screen::Financials(sym) => match key.code {
                KeyCode::Esc => {
                    self.stack.pop();
                }
                KeyCode::Char('q') | KeyCode::Char('Q') => self.should_quit = true,
                KeyCode::Char('1') => {
                    self.spawn_financials_load(sym, "Q".to_string());
                }
                KeyCode::Char('2') | KeyCode::Char('y') | KeyCode::Char('Y') => {
                    self.spawn_financials_load(sym, "Y".to_string());
                }
                KeyCode::Char('t') | KeyCode::Char('T') => {
                    let next = if self.financials.period == "Q" { "Y" } else { "Q" };
                    self.spawn_financials_load(sym, next.to_string());
                }
                KeyCode::Char('r') | KeyCode::Char('R') => {
                    let period = self.financials.period.clone();
                    self.spawn_financials_load(sym, period);
                }
                KeyCode::Char('b') | KeyCode::Char('B') => {
                    self.financials.show_berkshire = !self.financials.show_berkshire;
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
                KeyCode::Char('n') | KeyCode::Char('N') => self.open_news(),
                _ => {}
            },
            Screen::News => self.handle_news_key(key),
            Screen::Screener => match key.code {
                KeyCode::Esc => {
                    self.stack.pop();
                }
                KeyCode::Char('q') | KeyCode::Char('Q') => self.should_quit = true,
                KeyCode::Char('r') | KeyCode::Char('R') => self.spawn_screener_load(),
                KeyCode::Char(c @ '1'..='7') => {
                    let prev_sym = self
                        .filtered_screener()
                        .get(self.screener.selected)
                        .map(|s| s.symbol.clone());
                    let idx = (c as usize) - ('1' as usize);
                    self.screener.filters[idx] = !self.screener.filters[idx];
                    let filtered = self.filtered_screener();
                    self.screener.selected = prev_sym
                        .and_then(|sym| filtered.iter().position(|s| s.symbol == sym))
                        .unwrap_or(0);
                }
                KeyCode::Char('c') | KeyCode::Char('C') | KeyCode::Char('0') => {
                    let prev_sym = self
                        .filtered_screener()
                        .get(self.screener.selected)
                        .map(|s| s.symbol.clone());
                    self.screener.filters = [false; 7];
                    let filtered = self.filtered_screener();
                    self.screener.selected = prev_sym
                        .and_then(|sym| filtered.iter().position(|s| s.symbol == sym))
                        .unwrap_or(0);
                }
                KeyCode::Char('g') | KeyCode::Char('G') => {
                    let prev_sym = self
                        .filtered_screener()
                        .get(self.screener.selected)
                        .map(|s| s.symbol.clone());
                    self.screener.sort_by_berkshire = !self.screener.sort_by_berkshire;
                    let filtered = self.filtered_screener();
                    self.screener.selected = prev_sym
                        .and_then(|sym| filtered.iter().position(|s| s.symbol == sym))
                        .unwrap_or(0);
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
                let prev_sym = self.selected_watchlist_symbol();
                self.wl_order = (self.wl_order + 1) % 3;
                if let Some(sym) = prev_sym {
                    let list = self.sorted_watchlist();
                    if let Some(idx) = list.iter().position(|s| s == &sym) {
                        self.wl_selected = idx;
                    }
                }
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
            KeyCode::Char('n') | KeyCode::Char('N') => self.open_news(),
            _ => {}
        }
    }

    fn handle_news_key(&mut self, key: KeyEvent) {
        let len = self.news.items.len();
        match key.code {
            KeyCode::Esc => {
                if self.news.reading {
                    self.news.reading = false;
                } else {
                    self.stack.pop();
                }
            }
            KeyCode::Char('q') | KeyCode::Char('Q') => self.should_quit = true,
            KeyCode::Tab => {
                self.news.reading = !self.news.reading;
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if self.news.reading {
                    self.news.article_scroll = self.news.article_scroll.saturating_add(2);
                } else if len > 0 {
                    self.news.selected = (self.news.selected + 1) % len;
                }
            }
            KeyCode::Up | KeyCode::Char('k') => {
                if self.news.reading {
                    self.news.article_scroll = self.news.article_scroll.saturating_sub(2);
                } else if len > 0 {
                    self.news.selected = if self.news.selected == 0 {
                        len - 1
                    } else {
                        self.news.selected - 1
                    };
                }
            }
            KeyCode::Enter => {
                if let Some(item) = self.news.items.get(self.news.selected) {
                    let id = item.news_id.clone();
                    self.news.article = Some(item.clone());
                    self.news.reading = true;
                    self.spawn_news_detail(id);
                }
            }
            KeyCode::Char('n') | KeyCode::Char(']') | KeyCode::Right => {
                if self.news.page < self.news.total_pages {
                    self.spawn_news_page(self.news.page + 1);
                }
            }
            KeyCode::Char('p') | KeyCode::Char('[') | KeyCode::Left => {
                if self.news.page > 1 {
                    self.spawn_news_page(self.news.page - 1);
                }
            }
            KeyCode::Char('r') | KeyCode::Char('R') => {
                self.spawn_news_page(self.news.page.max(1));
            }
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
                        self.modal = Some(Modal::WatchlistInput {
                            original,
                            input,
                            error: Some(e.to_string()),
                        });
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
                        1 if c.is_ascii_digit() || (c == '.' && !qty.contains('.')) => qty.push(c),
                        2 if c.is_ascii_digit() || (c == '.' && !cost.contains('.')) => cost.push(c),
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
                    if sym.is_empty() || !sym.chars().all(|c| c.is_ascii_alphanumeric()) {
                        focus = 0;
                        error = Some(tr(self.lang(), "invalid_symbol").to_string());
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
                    let qv = qty.trim().parse::<f64>().unwrap_or(0.0);
                    if qv <= 0.0 || !qv.is_finite() {
                        focus = 1;
                        error = Some(tr(self.lang(), "invalid_qty").to_string());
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
                    let cv = cost.trim().parse::<f64>().unwrap_or(0.0);
                    if cv <= 0.0 || !cv.is_finite() {
                        focus = 2;
                        error = Some(tr(self.lang(), "invalid_cost").to_string());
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
                    if !(qv * cv).is_finite() {
                        focus = 1;
                        error = Some(tr(self.lang(), "invalid_total").to_string());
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
                        focus = 0;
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
                        self.modal = Some(Modal::PositionInput {
                            original_idx,
                            symbol,
                            qty,
                            cost,
                            focus,
                            error: Some(e.to_string()),
                        });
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
