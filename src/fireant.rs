use anyhow::{anyhow, Context, Result};
use chrono::{Duration, NaiveDate, Utc};
use chrono_tz::Asia::Ho_Chi_Minh;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use tokio::sync::RwLock;

pub const BASE_URL: &str = "https://restv2.fireant.vn";
const USER_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0 Safari/537.36";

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
    pub values: HashMap<String, f64>,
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
        .replace("&nbsp;", " ");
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

#[derive(Clone)]
pub struct FireAntClient {
    http: reqwest::Client,
    base_url: String,
    token: Arc<RwLock<Option<String>>>,
}

impl FireAntClient {
    pub fn new() -> Result<Self> {
        let http = reqwest::Client::builder()
            .user_agent(USER_AGENT)
            .timeout(std::time::Duration::from_secs(12))
            .build()
            .context("failed to build HTTP client")?;
        Ok(Self {
            http,
            base_url: BASE_URL.to_string(),
            token: Arc::new(RwLock::new(None)),
        })
    }

    async fn login(&self) -> Result<String> {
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
        Ok(token)
    }

    async fn get_json(&self, path: &str, query: &[(&str, String)]) -> Result<Value> {
        let mut token = { self.token.read().await.clone() };
        if token.is_none() {
            token = Some(self.login().await?);
        }
        let url = format!("{}{path}", self.base_url);
        let resp = self
            .http
            .get(&url)
            .header("Accept", "application/json")
            .bearer_auth(token.as_deref().unwrap_or(""))
            .query(query)
            .send()
            .await?;

        let resp = if resp.status().as_u16() == 401 {
            let new_token = self.login().await?;
            self.http
                .get(&url)
                .header("Accept", "application/json")
                .bearer_auth(&new_token)
                .query(query)
                .send()
                .await?
        } else {
            resp
        };

        if !resp.status().is_success() {
            return Err(anyhow!("GET {path} -> HTTP {}", resp.status()));
        }
        Ok(resp.json().await?)
    }

    pub async fn get_symbol(&self, symbol: &str) -> Result<SymbolInfo> {
        let sym = symbol.to_uppercase();
        let val = self.get_json(&format!("/symbols/{sym}"), &[]).await?;
        Ok(SymbolInfo {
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
        })
    }

    pub async fn get_history_rows(&self, symbol: &str, days: i64) -> Result<Vec<HistoryRow>> {
        let sym = symbol.to_uppercase();
        let end = today_vn();
        let start = end - Duration::days(days);
        let window = Duration::days(27);
        let mut cursor_end = end;
        let mut merged: BTreeMap<String, HistoryRow> = BTreeMap::new();

        while cursor_end >= start {
            let cursor_start = (cursor_end - window).max(start);
            let params = [
                ("startDate", cursor_start.format("%Y-%m-%d").to_string()),
                ("endDate", cursor_end.format("%Y-%m-%d").to_string()),
            ];
            let data = self
                .get_json(&format!("/symbols/{sym}/historical-quotes"), &params)
                .await?;
            if let Some(arr) = data.as_array() {
                for row in arr {
                    if let Some(converted) = convert_quote_row(row) {
                        merged.insert(converted.date.clone(), converted);
                    }
                }
            }
            cursor_end = cursor_start - Duration::days(1);
            if cursor_end >= start {
                tokio::time::sleep(std::time::Duration::from_millis(40)).await;
            }
        }
        Ok(merged.into_values().collect())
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
        let val = self
            .get_json(&format!("/symbols/{sym}/fundamental"), &[])
            .await?;
        Ok(Fundamental {
            market_cap: num_field(&val, "marketCap"),
            eps: num_field(&val, "eps"),
            low_52w: num_field(&val, "low52Week").map(|v| v * 1000.0),
            high_52w: num_field(&val, "high52Week").map(|v| v * 1000.0),
            dividend_yield: num_field(&val, "dividendYield"),
            avg_volume_10d: num_field(&val, "avgVolume10d"),
        })
    }

    pub async fn get_indicators(&self, symbol: &str) -> Result<HashMap<String, Indicator>> {
        let sym = symbol.to_uppercase();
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
        Ok(out)
    }

    pub async fn get_dividends(&self, symbol: &str) -> Result<Vec<Dividend>> {
        let sym = symbol.to_uppercase();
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
        Ok(out)
    }

    pub async fn get_financials(&self, symbol: &str, period: &str) -> Result<Vec<FinancialPeriod>> {
        let sym = symbol.to_uppercase();
        let params = [("type", period.to_string()), ("count", "4".to_string())];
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
                if let Some(obj) = item.get("financialValues").and_then(|v| v.as_object()) {
                    for (k, v) in obj {
                        if let Some(f) = v.as_f64() {
                            values.insert(k.clone(), f);
                        }
                    }
                }
                out.push(FinancialPeriod {
                    year,
                    quarter,
                    values,
                });
            }
        }
        out.sort_by(|a, b| (b.year, b.quarter).cmp(&(a.year, a.quarter)));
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
}
