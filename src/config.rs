use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

pub const DEFAULT_POLL_INTERVAL: f64 = 10.0;

pub fn default_watchlist() -> Vec<String> {
    ["VIC", "VNM", "FPT", "VCB", "BID", "HPG", "MWG", "GAS", "SSI", "ACB"]
        .into_iter()
        .map(String::from)
        .collect()
}

pub fn config_dir() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| dirs::home_dir().map(|h| h.join(".config")))
        .unwrap_or_else(|| PathBuf::from(".config"));
    base.join("vnx")
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Alert {
    pub symbol: String,
    pub op: String, // ">=" | "<=" | ">" | "<"
    pub price: f64, // VND
}

impl Alert {
    pub fn holds(&self, last: f64) -> bool {
        match self.op.as_str() {
            ">=" => last >= self.price,
            "<=" => last <= self.price,
            ">" => last > self.price,
            "<" => last < self.price,
            _ => false,
        }
    }

    pub fn is_valid(&self) -> bool {
        !self.symbol.trim().is_empty()
            && matches!(self.op.as_str(), ">=" | "<=" | ">" | "<")
            && self.price > 0.0
            && self.price.is_finite()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Holding {
    pub symbol: String,
    pub qty: f64,
    pub avg_cost: f64, // VND
}

#[derive(Debug, Clone)]
pub struct Config {
    pub language: String, // "vi" | "en"
    pub watchlist: Vec<String>,
    pub poll_interval: f64,
    pub alerts: Vec<Alert>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            language: "vi".to_string(),
            watchlist: default_watchlist(),
            poll_interval: DEFAULT_POLL_INTERVAL,
            alerts: Vec::new(),
        }
    }
}

impl Config {
    pub fn save_to(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        #[derive(Serialize)]
        struct RawConfig<'a> {
            language: &'a str,
            watchlist: &'a [String],
            poll_interval: f64,
            alerts: &'a [Alert],
        }
        let payload = RawConfig {
            language: &self.language,
            watchlist: &self.watchlist,
            poll_interval: self.poll_interval,
            alerts: &self.alerts,
        };
        let yaml = serde_yaml::to_string(&payload)?;
        let tmp = path.with_extension("yaml.tmp");
        fs::write(&tmp, yaml)?;
        fs::rename(&tmp, path)?;
        Ok(())
    }

    pub fn save(&self) -> Result<()> {
        self.save_to(&config_dir().join("config.yaml"))
    }
}

pub fn load_config_from(path: &Path) -> Config {
    if !path.exists() {
        let cfg = Config::default();
        let _ = cfg.save_to(path);
        return cfg;
    }
    let text = fs::read_to_string(path).unwrap_or_default();
    let raw: serde_yaml::Value = serde_yaml::from_str(&text).unwrap_or(serde_yaml::Value::Null);
    let mut cfg = Config::default();

    if let Some(lang) = raw.get("language").and_then(|v| v.as_str()) {
        if lang == "vi" || lang == "en" {
            cfg.language = lang.to_string();
        }
    }
    if let Some(seq) = raw.get("watchlist").and_then(|v| v.as_sequence()) {
        let parsed: Vec<String> = seq
            .iter()
            .filter_map(|v| v.as_str())
            .map(|s| s.trim().to_uppercase())
            .filter(|s| !s.is_empty())
            .collect();
        if !parsed.is_empty() && parsed.len() == seq.len() {
            cfg.watchlist = parsed;
        }
    }
    if let Some(interval) = raw.get("poll_interval").and_then(|v| v.as_f64()) {
        if interval >= 2.0 && interval.is_finite() {
            cfg.poll_interval = interval;
        }
    }
    if let Some(alerts) = raw.get("alerts").and_then(|v| v.as_sequence()) {
        for item in alerts {
            let symbol = item
                .get("symbol")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_uppercase());
            let op = item.get("op").and_then(|v| v.as_str()).map(String::from);
            let price = item.get("price").and_then(|v| v.as_f64());
            if let (Some(symbol), Some(op), Some(price)) = (symbol, op, price) {
                let alert = Alert { symbol, op, price };
                if alert.is_valid() {
                    cfg.alerts.push(alert);
                }
            }
        }
    }
    cfg
}

pub fn load_config() -> Config {
    load_config_from(&config_dir().join("config.yaml"))
}

fn parse_holding(val: &serde_yaml::Value) -> Option<Holding> {
    let symbol = val.get("symbol")?.as_str()?.trim().to_uppercase();
    let qty = val.get("qty")?.as_f64()?;
    let avg_cost = val.get("avg_cost")?.as_f64()?;
    if !symbol.is_empty() && qty > 0.0 && avg_cost > 0.0 && (qty * avg_cost).is_finite() {
        Some(Holding {
            symbol,
            qty,
            avg_cost,
        })
    } else {
        None
    }
}

pub fn load_portfolio_from(path: &Path) -> Vec<Holding> {
    if !path.exists() {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(path, "holdings: []\n");
        return Vec::new();
    }
    let text = fs::read_to_string(path).unwrap_or_default();
    let raw: serde_yaml::Value = serde_yaml::from_str(&text).unwrap_or(serde_yaml::Value::Null);
    raw.get("holdings")
        .and_then(|v| v.as_sequence())
        .map(|seq| seq.iter().filter_map(parse_holding).collect())
        .unwrap_or_default()
}

pub fn load_portfolio() -> Vec<Holding> {
    load_portfolio_from(&config_dir().join("portfolio.yaml"))
}

/// Save holdings while preserving extra YAML keys on existing entries and malformed rows.
pub fn save_portfolio_to(path: &Path, holdings: &[Holding]) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut raw: serde_yaml::Mapping = if path.exists() {
        let text = fs::read_to_string(path)?;
        serde_yaml::from_str::<serde_yaml::Mapping>(&text).unwrap_or_default()
    } else {
        serde_yaml::Mapping::new()
    };

    let mut pending: HashMap<String, &Holding> = holdings
        .iter()
        .map(|h| (h.symbol.clone(), h))
        .collect();
    let mut rows: Vec<serde_yaml::Value> = Vec::new();

    if let Some(existing_seq) = raw
        .get(&serde_yaml::Value::String("holdings".into()))
        .and_then(|v| v.as_sequence())
    {
        for item in existing_seq {
            match parse_holding(item) {
                None => rows.push(item.clone()),
                Some(existing) => {
                    if let Some(updated) = pending.remove(&existing.symbol) {
                        if &existing == updated {
                            rows.push(item.clone());
                        } else if let Some(mut map) = item.as_mapping().cloned() {
                            map.insert(
                                serde_yaml::Value::String("symbol".into()),
                                serde_yaml::Value::String(updated.symbol.clone()),
                            );
                            map.insert(
                                serde_yaml::Value::String("qty".into()),
                                serde_yaml::Value::Number(serde_yaml::Number::from(updated.qty)),
                            );
                            map.insert(
                                serde_yaml::Value::String("avg_cost".into()),
                                serde_yaml::Value::Number(serde_yaml::Number::from(updated.avg_cost)),
                            );
                            rows.push(serde_yaml::Value::Mapping(map));
                        } else {
                            rows.push(serde_yaml::to_value(updated)?);
                        }
                    }
                }
            }
        }
    }

    // Append newly added holdings in caller order
    for h in holdings {
        if pending.contains_key(&h.symbol) {
            rows.push(serde_yaml::to_value(h)?);
            pending.remove(&h.symbol);
        }
    }

    raw.insert(
        serde_yaml::Value::String("holdings".into()),
        serde_yaml::Value::Sequence(rows),
    );
    let tmp = path.with_extension("yaml.tmp");
    fs::write(&tmp, serde_yaml::to_string(&raw)?)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

pub fn save_portfolio(holdings: &[Holding]) -> Result<()> {
    save_portfolio_to(&config_dir().join("portfolio.yaml"), holdings)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_alert_holds() {
        assert!(Alert { symbol: "FPT".into(), op: ">=".into(), price: 100.0 }.holds(100.0));
        assert!(!Alert { symbol: "FPT".into(), op: ">".into(), price: 100.0 }.holds(100.0));
        assert!(Alert { symbol: "FPT".into(), op: "<=".into(), price: 100.0 }.holds(99.0));
        assert!(Alert { symbol: "FPT".into(), op: "<".into(), price: 100.0 }.holds(99.0));
    }

    #[test]
    fn test_portfolio_roundtrip_preserves_extra_keys() {
        let dir = std::env::temp_dir().join(format!("vnx_test_{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let path = dir.join("portfolio.yaml");
        fs::write(
            &path,
            "holdings:\n  - symbol: AAA\n    qty: 1\n    avg_cost: 5000\n    note: keep\n  - bad: row\n",
        )
        .unwrap();
        save_portfolio_to(
            &path,
            &[Holding {
                symbol: "AAA".into(),
                qty: 10.0,
                avg_cost: 5500.0,
            }],
        )
        .unwrap();
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains("note: keep"));
        assert!(text.contains("bad: row"));
        let loaded = load_portfolio_from(&path);
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].qty, 10.0);
        let _ = fs::remove_dir_all(&dir);
    }
}
