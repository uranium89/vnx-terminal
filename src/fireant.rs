use crate::feed::market_phase;
use anyhow::{anyhow, Context, Result};
use chrono::{Duration, NaiveDate, Utc};
use chrono_tz::Asia::Ho_Chi_Minh;
use futures::stream::{self, StreamExt};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, OnceLock};
use std::time::{Duration as StdDuration, Instant};
use tokio::sync::{Mutex, RwLock, Semaphore};

pub const BASE_URL: &str = "https://restv2.fireant.vn";
const USER_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0 Safari/537.36";

const MAX_CONCURRENCY: usize = 5;
const RETRY_BACKOFF: StdDuration = StdDuration::from_millis(250);
const TTL_HISTORY_OPEN: StdDuration = StdDuration::from_secs(30);
const TTL_SYMBOL: StdDuration = StdDuration::from_secs(30 * 60);
const TTL_FUNDAMENTAL: StdDuration = StdDuration::from_secs(10 * 60);
const TTL_INDICATORS: StdDuration = StdDuration::from_secs(10 * 60);
const TTL_DIVIDENDS: StdDuration = StdDuration::from_secs(30 * 60);
const TTL_FINANCIALS: StdDuration = StdDuration::from_secs(30 * 60);
const TTL_PROFILE: StdDuration = StdDuration::from_secs(30 * 60);
const TTL_HOLDERS: StdDuration = StdDuration::from_secs(30 * 60);
const TTL_POSTS: StdDuration = StdDuration::from_secs(5 * 60);

fn debug_timing_enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| {
        std::env::var("VNX_DEBUG_TIMING")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false)
    })
}

fn log_timing(label: &str, started: Instant, cache_hit: bool) {
    if debug_timing_enabled() {
        let kind = if cache_hit { "cache" } else { "net" };
        eprintln!(
            "[vnx:timing] {kind} {label} {}ms",
            started.elapsed().as_millis()
        );
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Quote {
    pub symbol: String,
    pub date: String,
    pub last: f64,   // VND
    pub change: f64, // VND vs reference
    pub pct: f64,    // percent vs reference
    pub volume: f64, // shares
}

#[derive(Debug, Clone)]
pub struct HistoryRow {
    pub symbol: String,
    pub date: String,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub basic: f64,
    pub volume: f64,
    pub foreign_buy_value: f64,
    pub foreign_sell_value: f64,
    pub prop_net: Option<f64>,
}

impl HistoryRow {
    pub fn to_quote(&self) -> Quote {
        let change = self.close - self.basic;
        let pct = if self.basic != 0.0 {
            change / self.basic * 100.0
        } else {
            0.0
        };
        Quote {
            symbol: self.symbol.clone(),
            date: self.date.clone(),
            last: self.close,
            change,
            pct,
            volume: self.volume,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct SymbolInfo {
    pub name: String,
    pub exchange: String,
}

#[derive(Debug, Clone, Default)]
pub struct Fundamental {
    pub market_cap: Option<f64>,
    pub eps: Option<f64>,
    pub low_52w: Option<f64>,  // VND
    pub high_52w: Option<f64>, // VND
    pub dividend_yield: Option<f64>,
    pub avg_volume_10d: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct Indicator {
    pub value: Option<f64>,
    pub industry_value: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dividend {
    pub year: i64,
    pub cash_dividend: Option<f64>,
    pub stock_dividend: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct IndustrySnapshot {
    pub name: String,
    pub index: f64,
    pub change_pct: f64,
}

#[derive(Debug, Clone)]
pub struct Post {
    pub author: String,
    pub title: String,
    pub date: String,
}

#[derive(Debug, Clone)]
pub struct FinancialPeriod {
    pub year: i64,
    pub quarter: i64,
    pub company_type: Option<String>,
    pub values: HashMap<String, f64>,
}

#[derive(Debug, Clone, Default)]
pub struct CompanyProfile {
    pub company_name: String,
    pub headquarters: String,
    pub website: String,
    pub overview: String,
    pub business_areas: String,
    pub employees: Option<i64>,
    pub establishment_date: Option<String>,
    pub listing_date: Option<String>,
    pub charter_capital: Option<f64>,
    pub state_ownership: Option<f64>,   // fraction 0..1
    pub foreign_ownership: Option<f64>, // fraction 0..1
    pub other_ownership: Option<f64>,   // fraction 0..1
}

#[derive(Debug, Clone)]
pub struct MajorHolder {
    pub name: String,
    pub position: Option<String>,
    pub shares: f64,
    pub ownership: f64, // fraction 0..1
    pub is_organization: bool,
    pub is_foreigner: bool,
    pub is_founder: bool,
}

pub fn today_vn() -> NaiveDate {
    Utc::now().with_timezone(&Ho_Chi_Minh).date_naive()
}

pub fn unescape_html(input: &str) -> String {
    let mut s = input
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&nbsp;", " ")
        .replace("&ndash;", "–")
        .replace("&mdash;", "—")
        .replace("&hellip;", "…")
        .replace("&ldquo;", "“")
        .replace("&rdquo;", "”")
        .replace("&lsquo;", "‘")
        .replace("&rsquo;", "’")
        // Common Vietnamese Latin-1 / Latin-Extended HTML named entities
        .replace("&aacute;", "á")
        .replace("&agrave;", "à")
        .replace("&atilde;", "ã")
        .replace("&acirc;", "â")
        .replace("&Aacute;", "Á")
        .replace("&Agrave;", "À")
        .replace("&Acirc;", "Â")
        .replace("&eacute;", "é")
        .replace("&egrave;", "è")
        .replace("&ecirc;", "ê")
        .replace("&Eacute;", "É")
        .replace("&Ecirc;", "Ê")
        .replace("&iacute;", "í")
        .replace("&igrave;", "ì")
        .replace("&Iacute;", "Í")
        .replace("&oacute;", "ó")
        .replace("&ograve;", "ò")
        .replace("&otilde;", "õ")
        .replace("&ocirc;", "ô")
        .replace("&Oacute;", "Ó")
        .replace("&Ocirc;", "Ô")
        .replace("&uacute;", "ú")
        .replace("&ugrave;", "ù")
        .replace("&Uacute;", "Ú")
        .replace("&yacute;", "ý");
    // Handle numeric decimal entities like &#8217; or &#x27;
    while let Some(start) = s.find("&#") {
        let rest = &s[start + 2..];
        let Some(end_rel) = rest.find(';') else {
            break;
        };
        let code = &rest[..end_rel];
        let parsed = if let Some(hex) = code.strip_prefix('x').or_else(|| code.strip_prefix('X')) {
            u32::from_str_radix(hex, 16).ok()
        } else {
            code.parse::<u32>().ok()
        };
        if let Some(ch) = parsed.and_then(char::from_u32) {
            s.replace_range(start..start + 2 + end_rel + 1, &ch.to_string());
        } else {
            break;
        }
    }
    s
}

/// Convert simple FireAnt HTML snippets (like `businessAreas`) into readable plain text.
pub fn strip_html(input: &str) -> String {
    let normalized = input
        .replace("\r\n", "\n")
        .replace("<li>", "\n• ")
        .replace("<LI>", "\n• ")
        .replace("<br>", "\n")
        .replace("<br/>", "\n")
        .replace("<br />", "\n")
        .replace("</p>", "\n");
    let mut out = String::with_capacity(normalized.len());
    let mut in_tag = false;
    for ch in normalized.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    let decoded = unescape_html(&out);
    decoded
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

fn num_field(v: &Value, key: &str) -> Option<f64> {
    v.get(key).and_then(|x| x.as_f64())
}

fn convert_quote_row(row: &Value) -> Option<HistoryRow> {
    let symbol = row.get("symbol")?.as_str()?.to_string();
    let date_raw = row.get("date").and_then(|v| v.as_str()).unwrap_or("");
    let date = date_raw.chars().take(10).collect::<String>();
    if date.is_empty() {
        return None;
    }
    let unit = num_field(row, "unit").filter(|&u| u != 0.0).unwrap_or(1000.0);
    Some(HistoryRow {
        symbol,
        date,
        open: num_field(row, "priceOpen").unwrap_or(0.0) * unit,
        high: num_field(row, "priceHigh").unwrap_or(0.0) * unit,
        low: num_field(row, "priceLow").unwrap_or(0.0) * unit,
        close: num_field(row, "priceClose").unwrap_or(0.0) * unit,
        basic: num_field(row, "priceBasic").unwrap_or(0.0) * unit,
        volume: num_field(row, "totalVolume").unwrap_or(0.0),
        foreign_buy_value: num_field(row, "buyForeignValue").unwrap_or(0.0),
        foreign_sell_value: num_field(row, "sellForeignValue").unwrap_or(0.0),
        prop_net: num_field(row, "propTradingNetValue"),
    })
}

struct CacheEntry<T> {
    value: T,
    fetched_at: Instant,
}

impl<T: Clone> CacheEntry<T> {
    fn get_if_fresh(&self, ttl: StdDuration, now: Instant) -> Option<T> {
        if now.saturating_duration_since(self.fetched_at) < ttl {
            Some(self.value.clone())
        } else {
            None
        }
    }
}

struct HistoryEntry {
    rows: BTreeMap<String, HistoryRow>,
    covered_start: NaiveDate,
    fetched_at: Instant,
    fetched_day: NaiveDate,
}

fn is_history_fresh(
    fetched_at: Instant,
    fetched_day: NaiveDate,
    phase: &str,
    today: NaiveDate,
    now: Instant,
) -> bool {
    if fetched_day != today {
        return false;
    }
    if phase == "open" {
        now.saturating_duration_since(fetched_at) < TTL_HISTORY_OPEN
    } else {
        true
    }
}

fn build_date_windows(start: NaiveDate, end: NaiveDate, window_days: i64) -> Vec<(NaiveDate, NaiveDate)> {
    let mut windows = Vec::new();
    let mut cursor_end = end;
    while cursor_end >= start {
        let cursor_start = (cursor_end - Duration::days(window_days)).max(start);
        windows.push((cursor_start, cursor_end));
        cursor_end = cursor_start - Duration::days(1);
    }
    windows
}

#[derive(Default)]
struct ClientCache {
    symbols: HashMap<String, CacheEntry<SymbolInfo>>,
    history: HashMap<String, HistoryEntry>,
    fundamentals: HashMap<String, CacheEntry<Fundamental>>,
    indicators: HashMap<String, CacheEntry<HashMap<String, Indicator>>>,
    dividends: HashMap<String, CacheEntry<Vec<Dividend>>>,
    posts: HashMap<(String, usize), CacheEntry<Vec<Post>>>,
    financials: HashMap<(String, String), CacheEntry<Vec<FinancialPeriod>>>,
    profiles: HashMap<String, CacheEntry<CompanyProfile>>,
    holders: HashMap<String, CacheEntry<Vec<MajorHolder>>>,
}

impl ClientCache {
    fn history_slice(&self, sym: &str, start: NaiveDate) -> Option<Vec<HistoryRow>> {
        let entry = self.history.get(sym)?;
        if entry.covered_start > start {
            return None;
        }
        let start_str = start.format("%Y-%m-%d").to_string();
        Some(
            entry
                .rows
                .range(start_str..)
                .map(|(_, r)| r.clone())
                .collect(),
        )
    }

    fn plan_history_fetch(
        &self,
        sym: &str,
        start: NaiveDate,
        end: NaiveDate,
        phase: &str,
        now: Instant,
    ) -> Option<Vec<(NaiveDate, NaiveDate)>> {
        let Some(entry) = self.history.get(sym) else {
            return Some(build_date_windows(start, end, 27));
        };
        let fresh = is_history_fresh(entry.fetched_at, entry.fetched_day, phase, end, now);
        if entry.covered_start <= start && fresh {
            return None;
        }
        let mut windows = Vec::new();
        if entry.fetched_day == end && fresh && start < entry.covered_start {
            // Only backfill the older missing range
            let backfill_end = entry.covered_start - Duration::days(1);
            windows.extend(build_date_windows(start, backfill_end, 27));
        } else if entry.fetched_day == end && entry.covered_start <= start {
            // Range already cached from today, only refresh recent days
            let tail_start = (end - Duration::days(7)).max(start);
            windows.extend(build_date_windows(tail_start, end, 27));
        } else {
            windows.extend(build_date_windows(start, end, 27));
        }
        Some(windows)
    }

    fn merge_history(
        &mut self,
        sym: String,
        requested_start: NaiveDate,
        today: NaiveDate,
        rows: Vec<HistoryRow>,
        now: Instant,
    ) {
        let entry = self.history.entry(sym).or_insert_with(|| HistoryEntry {
            rows: BTreeMap::new(),
            covered_start: requested_start,
            fetched_at: now,
            fetched_day: today,
        });
        for row in rows {
            entry.rows.insert(row.date.clone(), row);
        }
        if requested_start < entry.covered_start {
            entry.covered_start = requested_start;
        }
        entry.fetched_at = now;
        entry.fetched_day = today;
    }
}

#[derive(Clone)]
pub struct FireAntClient {
    http: reqwest::Client,
    base_url: String,
    token: Arc<RwLock<Option<String>>>,
    login_lock: Arc<Mutex<()>>,
    semaphore: Arc<Semaphore>,
    cache: Arc<RwLock<ClientCache>>,
}

impl FireAntClient {
    pub fn new() -> Result<Self> {
        let http = reqwest::Client::builder()
            .user_agent(USER_AGENT)
            .timeout(StdDuration::from_secs(12))
            .build()
            .context("failed to build HTTP client")?;
        Ok(Self {
            http,
            base_url: BASE_URL.to_string(),
            token: Arc::new(RwLock::new(None)),
            login_lock: Arc::new(Mutex::new(())),
            semaphore: Arc::new(Semaphore::new(MAX_CONCURRENCY)),
            cache: Arc::new(RwLock::new(ClientCache::default())),
        })
    }

    async fn login(&self) -> Result<String> {
        let started = Instant::now();
        let url = format!("{}/authentication/anonymous-login", self.base_url);
        let resp = self
            .http
            .post(&url)
            .header("Accept", "application/json")
            .json(&serde_json::json!({}))
            .send()
            .await
            .context("anonymous login request failed")?;
        if !resp.status().is_success() {
            return Err(anyhow!("anonymous login HTTP {}", resp.status()));
        }
        let body: Value = resp.json().await?;
        let token = body
            .get("accessToken")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow!("missing accessToken"))?
            .to_string();
        *self.token.write().await = Some(token.clone());
        log_timing("POST /authentication/anonymous-login", started, false);
        Ok(token)
    }

    async fn ensure_token(&self, failed_token: Option<&str>) -> Result<String> {
        if let Some(current) = self.token.read().await.clone() {
            if failed_token != Some(current.as_str()) {
                return Ok(current);
            }
        }
        let _guard = self.login_lock.lock().await;
        if let Some(current) = self.token.read().await.clone() {
            if failed_token != Some(current.as_str()) {
                return Ok(current);
            }
        }
        self.login().await
    }

    async fn send_authed(
        &self,
        url: &str,
        token: &str,
        query: &[(&str, String)],
    ) -> Result<reqwest::Response> {
        let _permit = self
            .semaphore
            .acquire()
            .await
            .map_err(|_| anyhow!("semaphore closed"))?;
        let resp = self
            .http
            .get(url)
            .header("Accept", "application/json")
            .bearer_auth(token)
            .query(query)
            .send()
            .await?;
        Ok(resp)
    }

    async fn get_json(&self, path: &str, query: &[(&str, String)]) -> Result<Value> {
        let started = Instant::now();
        let url = format!("{}{path}", self.base_url);
        let mut token = self.ensure_token(None).await?;
        let mut retried_auth = false;
        let mut retried_transient = false;

        loop {
            let resp = self.send_authed(&url, &token, query).await?;
            let status = resp.status().as_u16();
            if status == 401 && !retried_auth {
                retried_auth = true;
                token = self.ensure_token(Some(&token)).await?;
                continue;
            }
            if (status == 429 || status >= 500) && !retried_transient {
                retried_transient = true;
                tokio::time::sleep(RETRY_BACKOFF).await;
                continue;
            }
            if !resp.status().is_success() {
                return Err(anyhow!("GET {path} -> HTTP {}", resp.status()));
            }
            let val = resp.json().await?;
            log_timing(&format!("GET {path}"), started, false);
            return Ok(val);
        }
    }

    pub async fn get_symbol(&self, symbol: &str) -> Result<SymbolInfo> {
        let sym = symbol.to_uppercase();
        let started = Instant::now();
        if let Some(hit) = self
            .cache
            .read()
            .await
            .symbols
            .get(&sym)
            .and_then(|e| e.get_if_fresh(TTL_SYMBOL, Instant::now()))
        {
            log_timing(&format!("symbol:{sym}"), started, true);
            return Ok(hit);
        }
        let val = self.get_json(&format!("/symbols/{sym}"), &[]).await?;
        let info = SymbolInfo {
            name: val
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or(&sym)
                .to_string(),
            exchange: val
                .get("exchange")
                .and_then(|v| v.as_str())
                .unwrap_or("?")
                .to_string(),
        };
        self.cache.write().await.symbols.insert(
            sym,
            CacheEntry {
                value: info.clone(),
                fetched_at: Instant::now(),
            },
        );
        Ok(info)
    }

    pub async fn get_history_rows(&self, symbol: &str, days: i64) -> Result<Vec<HistoryRow>> {
        let sym = symbol.to_uppercase();
        let started = Instant::now();
        let end = today_vn();
        let start = end - Duration::days(days);
        let phase = market_phase();
        let now = Instant::now();

        let windows = {
            let cache = self.cache.read().await;
            match cache.plan_history_fetch(&sym, start, end, phase, now) {
                None => {
                    if let Some(rows) = cache.history_slice(&sym, start) {
                        log_timing(&format!("history:{sym}:{days}d"), started, true);
                        return Ok(rows);
                    }
                    build_date_windows(start, end, 27)
                }
                Some(w) => w,
            }
        };

        let results: Vec<Result<Vec<HistoryRow>>> = stream::iter(windows)
            .map(|(w_start, w_end)| {
                let client = self.clone();
                let sym = sym.clone();
                async move {
                    let params = [
                        ("startDate", w_start.format("%Y-%m-%d").to_string()),
                        ("endDate", w_end.format("%Y-%m-%d").to_string()),
                    ];
                    let data = client
                        .get_json(&format!("/symbols/{sym}/historical-quotes"), &params)
                        .await?;
                    let mut rows = Vec::new();
                    if let Some(arr) = data.as_array() {
                        for row in arr {
                            if let Some(converted) = convert_quote_row(row) {
                                rows.push(converted);
                            }
                        }
                    }
                    Ok(rows)
                }
            })
            .buffer_unordered(MAX_CONCURRENCY)
            .collect()
            .await;

        let mut fetched = Vec::new();
        for res in results {
            fetched.extend(res?);
        }

        let mut cache = self.cache.write().await;
        cache.merge_history(sym.clone(), start, end, fetched, Instant::now());
        let rows = cache.history_slice(&sym, start).unwrap_or_default();
        log_timing(&format!("history:{sym}:{days}d"), started, false);
        Ok(rows)
    }

    pub async fn get_last_quote(&self, symbol: &str) -> Result<Quote> {
        let rows = self.get_history_rows(symbol, 7).await?;
        let last = rows
            .last()
            .ok_or_else(|| anyhow!("no quote rows for {symbol}"))?;
        Ok(last.to_quote())
    }

    pub async fn get_fundamental(&self, symbol: &str) -> Result<Fundamental> {
        let sym = symbol.to_uppercase();
        let started = Instant::now();
        if let Some(hit) = self
            .cache
            .read()
            .await
            .fundamentals
            .get(&sym)
            .and_then(|e| e.get_if_fresh(TTL_FUNDAMENTAL, Instant::now()))
        {
            log_timing(&format!("fundamental:{sym}"), started, true);
            return Ok(hit);
        }
        let val = self
            .get_json(&format!("/symbols/{sym}/fundamental"), &[])
            .await?;
        let fund = Fundamental {
            market_cap: num_field(&val, "marketCap"),
            eps: num_field(&val, "eps"),
            low_52w: num_field(&val, "low52Week").map(|v| v * 1000.0),
            high_52w: num_field(&val, "high52Week").map(|v| v * 1000.0),
            dividend_yield: num_field(&val, "dividendYield"),
            avg_volume_10d: num_field(&val, "avgVolume10d"),
        };
        self.cache.write().await.fundamentals.insert(
            sym,
            CacheEntry {
                value: fund.clone(),
                fetched_at: Instant::now(),
            },
        );
        Ok(fund)
    }

    pub async fn get_indicators(&self, symbol: &str) -> Result<HashMap<String, Indicator>> {
        let sym = symbol.to_uppercase();
        let started = Instant::now();
        if let Some(hit) = self
            .cache
            .read()
            .await
            .indicators
            .get(&sym)
            .and_then(|e| e.get_if_fresh(TTL_INDICATORS, Instant::now()))
        {
            log_timing(&format!("indicators:{sym}"), started, true);
            return Ok(hit);
        }
        let val = self
            .get_json(&format!("/symbols/{sym}/financial-indicators"), &[])
            .await?;
        let mut out = HashMap::new();
        if let Some(arr) = val.as_array() {
            for item in arr {
                if let Some(sn) = item.get("shortName").and_then(|v| v.as_str()) {
                    out.insert(
                        sn.to_string(),
                        Indicator {
                            value: num_field(item, "value"),
                            industry_value: num_field(item, "industryValue"),
                        },
                    );
                }
            }
        }
        self.cache.write().await.indicators.insert(
            sym,
            CacheEntry {
                value: out.clone(),
                fetched_at: Instant::now(),
            },
        );
        Ok(out)
    }

    pub async fn get_dividends(&self, symbol: &str) -> Result<Vec<Dividend>> {
        let sym = symbol.to_uppercase();
        let started = Instant::now();
        if let Some(hit) = self
            .cache
            .read()
            .await
            .dividends
            .get(&sym)
            .and_then(|e| e.get_if_fresh(TTL_DIVIDENDS, Instant::now()))
        {
            log_timing(&format!("dividends:{sym}"), started, true);
            return Ok(hit);
        }
        let val = self
            .get_json(&format!("/symbols/{sym}/dividends"), &[])
            .await?;
        let mut out = Vec::new();
        if let Some(arr) = val.as_array() {
            for item in arr {
                if let Some(year) = item.get("year").and_then(|v| v.as_i64()) {
                    out.push(Dividend {
                        year,
                        cash_dividend: num_field(item, "cashDividend"),
                        stock_dividend: num_field(item, "stockDividend"),
                    });
                }
            }
        }
        out.sort_by(|a, b| b.year.cmp(&a.year));
        self.cache.write().await.dividends.insert(
            sym,
            CacheEntry {
                value: out.clone(),
                fetched_at: Instant::now(),
            },
        );
        Ok(out)
    }

    pub async fn get_movers(&self) -> Result<Vec<String>> {
        let val = self.get_json("/symbols/movers", &[]).await?;
        let out = val
            .as_array()
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_uppercase()))
                    .collect()
            })
            .unwrap_or_default();
        Ok(out)
    }

    pub async fn get_icb_industries(&self) -> Result<Vec<IndustrySnapshot>> {
        let val = self.get_json("/icb/latest-index", &[]).await?;
        let mut out = Vec::new();
        if let Some(arr) = val.as_array() {
            for item in arr {
                let vals = item.get("indexValues").unwrap_or(&Value::Null);
                let (Some(close), Some(prev)) =
                    (num_field(vals, "IndexClose"), num_field(vals, "IndexPrev"))
                else {
                    continue;
                };
                if prev == 0.0 {
                    continue;
                }
                let name = unescape_html(
                    vals.get("ICBName").and_then(|v| v.as_str()).unwrap_or(""),
                );
                out.push(IndustrySnapshot {
                    name,
                    index: close,
                    change_pct: (close - prev) / prev * 100.0,
                });
            }
        }
        Ok(out)
    }

    pub async fn get_posts(&self, symbol: &str, limit: usize) -> Result<Vec<Post>> {
        let sym = symbol.to_uppercase();
        let key = (sym.clone(), limit);
        let started = Instant::now();
        if let Some(hit) = self
            .cache
            .read()
            .await
            .posts
            .get(&key)
            .and_then(|e| e.get_if_fresh(TTL_POSTS, Instant::now()))
        {
            log_timing(&format!("posts:{sym}:{limit}"), started, true);
            return Ok(hit);
        }
        let val = self
            .get_json(&format!("/symbols/{sym}/posts"), &[])
            .await?;
        let mut out = Vec::new();
        if let Some(arr) = val.as_array() {
            for item in arr {
                let title = item
                    .get("title")
                    .or_else(|| item.get("linkTitle"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let content = item
                    .get("content")
                    .or_else(|| item.get("originalContent"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let chosen = if !title.is_empty() { title } else { content };
                let author = item
                    .get("user")
                    .and_then(|u| u.get("name"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("FireAnt");
                let date_raw = item.get("date").and_then(|v| v.as_str()).unwrap_or("");
                let date = date_raw
                    .chars()
                    .take(16)
                    .collect::<String>()
                    .replace('T', " ");
                out.push(Post {
                    author: unescape_html(author),
                    title: unescape_html(chosen),
                    date,
                });
                if out.len() >= limit {
                    break;
                }
            }
        }
        self.cache.write().await.posts.insert(
            key,
            CacheEntry {
                value: out.clone(),
                fetched_at: Instant::now(),
            },
        );
        Ok(out)
    }

    pub async fn get_financials(&self, symbol: &str, period: &str) -> Result<Vec<FinancialPeriod>> {
        let sym = symbol.to_uppercase();
        let key = (sym.clone(), period.to_string());
        let started = Instant::now();
        if let Some(hit) = self
            .cache
            .read()
            .await
            .financials
            .get(&key)
            .and_then(|e| e.get_if_fresh(TTL_FINANCIALS, Instant::now()))
        {
            log_timing(&format!("financials:{sym}:{period}"), started, true);
            return Ok(hit);
        }
        let params = [("type", period.to_string()), ("count", "5".to_string())];
        let val = self
            .get_json(&format!("/symbols/{sym}/financial-data"), &params)
            .await?;
        let mut out = Vec::new();
        if let Some(arr) = val.as_array() {
            for item in arr {
                let Some(year) = item.get("year").and_then(|v| v.as_i64()) else {
                    continue;
                };
                let quarter = item.get("quarter").and_then(|v| v.as_i64()).unwrap_or(0);
                let mut values = HashMap::new();
                let mut company_type = None;
                if let Some(obj) = item.get("financialValues").and_then(|v| v.as_object()) {
                    company_type = obj
                        .get("CompanyType")
                        .and_then(|v| v.as_str())
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty());
                    for (k, v) in obj {
                        if let Some(f) = v.as_f64() {
                            values.insert(k.clone(), f);
                        }
                    }
                }
                out.push(FinancialPeriod {
                    year,
                    quarter,
                    company_type,
                    values,
                });
            }
        }
        out.sort_by(|a, b| (b.year, b.quarter).cmp(&(a.year, a.quarter)));
        self.cache.write().await.financials.insert(
            key,
            CacheEntry {
                value: out.clone(),
                fetched_at: Instant::now(),
            },
        );
        Ok(out)
    }

    pub async fn get_profile(&self, symbol: &str) -> Result<CompanyProfile> {
        let sym = symbol.to_uppercase();
        let started = Instant::now();
        if let Some(hit) = self
            .cache
            .read()
            .await
            .profiles
            .get(&sym)
            .and_then(|e| e.get_if_fresh(TTL_PROFILE, Instant::now()))
        {
            log_timing(&format!("profile:{sym}"), started, true);
            return Ok(hit);
        }
        let val = self
            .get_json(&format!("/symbols/{sym}/profile"), &[])
            .await?;
        let str_field = |k: &str| {
            val.get(k)
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_string())
                .unwrap_or_default()
        };
        let date_field = |k: &str| {
            val.get(k)
                .and_then(|v| v.as_str())
                .filter(|s| s.len() >= 10)
                .map(|s| s[..10].to_string())
        };
        let profile = CompanyProfile {
            company_name: str_field("companyName"),
            headquarters: str_field("headQuarters"),
            website: str_field("webAddress"),
            overview: strip_html(&str_field("overview")),
            business_areas: strip_html(&str_field("businessAreas")),
            employees: val.get("employees").and_then(|v| v.as_i64()),
            establishment_date: date_field("establishmentDate"),
            listing_date: date_field("dateOfListing"),
            charter_capital: num_field(&val, "charterCapital"),
            state_ownership: num_field(&val, "stateOwnership"),
            foreign_ownership: num_field(&val, "foreignOwnership"),
            other_ownership: num_field(&val, "otherOwnership"),
        };
        self.cache.write().await.profiles.insert(
            sym,
            CacheEntry {
                value: profile.clone(),
                fetched_at: Instant::now(),
            },
        );
        Ok(profile)
    }

    pub async fn get_holders(&self, symbol: &str) -> Result<Vec<MajorHolder>> {
        let sym = symbol.to_uppercase();
        let started = Instant::now();
        if let Some(hit) = self
            .cache
            .read()
            .await
            .holders
            .get(&sym)
            .and_then(|e| e.get_if_fresh(TTL_HOLDERS, Instant::now()))
        {
            log_timing(&format!("holders:{sym}"), started, true);
            return Ok(hit);
        }
        let val = self
            .get_json(&format!("/symbols/{sym}/holders"), &[])
            .await?;
        let mut out = Vec::new();
        if let Some(arr) = val.as_array() {
            for item in arr {
                let Some(name) = item.get("name").and_then(|v| v.as_str()) else {
                    continue;
                };
                out.push(MajorHolder {
                    name: unescape_html(name.trim()),
                    position: item
                        .get("position")
                        .and_then(|v| v.as_str())
                        .map(|s| unescape_html(s.trim()))
                        .filter(|s| !s.is_empty()),
                    shares: num_field(item, "shares").unwrap_or(0.0),
                    ownership: num_field(item, "ownership").unwrap_or(0.0),
                    is_organization: item
                        .get("isOrganization")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false),
                    is_foreigner: item
                        .get("isForeigner")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false),
                    is_founder: item
                        .get("isFounder")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false),
                });
            }
        }
        out.sort_by(|a, b| {
            b.ownership
                .partial_cmp(&a.ownership)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        self.cache.write().await.holders.insert(
            sym,
            CacheEntry {
                value: out.clone(),
                fetched_at: Instant::now(),
            },
        );
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_convert_quote_units() {
        let raw = serde_json::json!({
            "symbol": "FPT",
            "date": "2026-12-25T00:00:00",
            "unit": 1000,
            "priceOpen": 45.0,
            "priceHigh": 46.5,
            "priceLow": 44.8,
            "priceClose": 45.95,
            "priceBasic": 45.5,
            "totalVolume": 1263700,
            "buyForeignValue": 2000000,
            "sellForeignValue": 1000000,
            "propTradingNetValue": 5000000000.0
        });
        let row = convert_quote_row(&raw).unwrap();
        assert_eq!(row.date, "2026-12-25");
        assert_eq!(row.close, 45_950.0);
        assert_eq!(row.basic, 45_500.0);
        let q = row.to_quote();
        assert!((q.change - 450.0).abs() < 1e-6);
        assert_eq!(q.volume, 1_263_700.0);
    }

    #[test]
    fn test_unescape_html() {
        assert_eq!(unescape_html("A &amp; B &#39;C&#39;"), "A & B 'C'");
        assert_eq!(unescape_html("&#x27;hi&#x27;"), "'hi'");
    }

    #[test]
    fn test_strip_html_vietnamese() {
        let raw = "<ul><li>C&ocirc;ng nghệ &ndash; AI</li><li>Viễn th&ocirc;ng&hellip;</li></ul>";
        assert_eq!(strip_html(raw), "• Công nghệ – AI\n• Viễn thông…");
    }

    fn sample_row(symbol: &str, date: &str, close: f64) -> HistoryRow {
        HistoryRow {
            symbol: symbol.to_string(),
            date: date.to_string(),
            open: close,
            high: close,
            low: close,
            close,
            basic: close,
            volume: 100.0,
            foreign_buy_value: 0.0,
            foreign_sell_value: 0.0,
            prop_net: None,
        }
    }

    #[test]
    fn test_build_date_windows_contiguous() {
        let start = NaiveDate::from_ymd_opt(2026, 11, 1).unwrap();
        let end = NaiveDate::from_ymd_opt(2026, 12, 25).unwrap();
        let windows = build_date_windows(start, end, 27);
        assert_eq!(windows.len(), 2);
        assert_eq!(windows[0].1, end);
        assert_eq!(windows[1].0, start);
        // Adjacent without gap or overlap
        assert_eq!(windows[1].1 + Duration::days(1), windows[0].0);
    }

    #[test]
    fn test_is_history_fresh_by_phase() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 25).unwrap();
        let yesterday = today - Duration::days(1);
        let now = Instant::now();
        let recent = now.checked_sub(StdDuration::from_secs(10)).unwrap_or(now);
        let old = now.checked_sub(StdDuration::from_secs(60)).unwrap_or(now);

        assert!(is_history_fresh(recent, today, "open", today, now));
        assert!(!is_history_fresh(old, today, "open", today, now));
        assert!(is_history_fresh(old, today, "closed", today, now));
        assert!(is_history_fresh(old, today, "lunch", today, now));
        assert!(!is_history_fresh(recent, yesterday, "closed", today, now));
    }

    #[test]
    fn test_client_cache_history_reuse_and_backfill() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 25).unwrap();
        let start_45 = today - Duration::days(45);
        let start_90 = today - Duration::days(90);
        let start_30 = today - Duration::days(30);
        let now = Instant::now();

        let mut cache = ClientCache::default();
        // Cold miss -> full windows
        let w = cache
            .plan_history_fetch("FPT", start_45, today, "closed", now)
            .expect("cold cache should fetch");
        assert_eq!(w.first().unwrap().1, today);
        assert_eq!(w.last().unwrap().0, start_45);

        cache.merge_history(
            "FPT".to_string(),
            start_45,
            today,
            vec![
                sample_row("FPT", "2026-11-20", 100_000.0),
                sample_row("FPT", "2026-12-25", 105_000.0),
            ],
            now,
        );

        // Smaller range hits cache
        assert!(cache
            .plan_history_fetch("FPT", start_30, today, "closed", now)
            .is_none());
        let slice = cache.history_slice("FPT", start_30).unwrap();
        assert_eq!(slice.len(), 1);
        assert_eq!(slice[0].date, "2026-12-25");

        // Larger range only backfills older missing dates
        let backfill = cache
            .plan_history_fetch("FPT", start_90, today, "closed", now)
            .expect("backfill needed");
        assert_eq!(backfill.first().unwrap().1, start_45 - Duration::days(1));
        assert_eq!(backfill.last().unwrap().0, start_90);

        // Stale during open market only refreshes last 7 days
        let stale_at = now + StdDuration::from_secs(60);
        let tail = cache
            .plan_history_fetch("FPT", start_45, today, "open", stale_at)
            .expect("open phase stale should refresh tail");
        assert_eq!(tail.len(), 1);
        assert_eq!(tail[0], (today - Duration::days(7), today));
    }

    #[test]
    fn test_cache_entry_ttl() {
        let now = Instant::now();
        let entry = CacheEntry {
            value: 42,
            fetched_at: now,
        };
        assert_eq!(
            entry.get_if_fresh(StdDuration::from_secs(10), now + StdDuration::from_secs(5)),
            Some(42)
        );
        assert_eq!(
            entry.get_if_fresh(StdDuration::from_secs(10), now + StdDuration::from_secs(10)),
            None
        );
    }
}
