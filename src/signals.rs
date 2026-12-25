use crate::fireant::{HistoryRow, Indicator};
use std::collections::HashMap;

pub fn sma(values: &[f64], n: usize) -> Option<f64> {
    if values.len() < n || n == 0 {
        return None;
    }
    let slice = &values[values.len() - n..];
    Some(slice.iter().sum::<f64>() / n as f64)
}

/// Rolling SMA series aligned with input `values` (None for first n-1 elements).
pub fn sma_series(values: &[f64], n: usize) -> Vec<Option<f64>> {
    if n == 0 {
        return vec![None; values.len()];
    }
    let mut out = Vec::with_capacity(values.len());
    let mut sum = 0.0;
    for (i, &v) in values.iter().enumerate() {
        sum += v;
        if i >= n {
            sum -= values[i - n];
        }
        if i + 1 >= n {
            out.push(Some(sum / n as f64));
        } else {
            out.push(None);
        }
    }
    out
}

pub fn foreign_net_streak(rows: &[HistoryRow]) -> i32 {
    let mut streak = 0;
    for row in rows.iter().rev() {
        let net = row.foreign_buy_value - row.foreign_sell_value;
        if net > 0.0 {
            if streak < 0 {
                break;
            }
            streak += 1;
        } else if net < 0.0 {
            if streak > 0 {
                break;
            }
            streak -= 1;
        } else {
            break;
        }
    }
    streak
}

pub fn dist_from_52w_high(rows: &[HistoryRow]) -> Option<f64> {
    let high = rows.iter().map(|r| r.high).fold(0.0_f64, f64::max);
    let last = rows.last()?.close;
    if high <= 0.0 {
        return None;
    }
    Some((last / high - 1.0) * 100.0)
}

fn relative(ind: Option<&Indicator>) -> Option<f64> {
    let ind = ind?;
    let v = ind.value?;
    let iv = ind.industry_value?;
    if iv == 0.0 {
        return None;
    }
    Some(v / iv)
}

#[derive(Debug, Clone)]
pub struct SignalSnapshot {
    pub symbol: String,
    pub pe_ratio: Option<f64>,
    pub pb_ratio: Option<f64>,
    pub above_ma50: Option<bool>,
    pub dist_52w_pct: Option<f64>,
    pub foreign_streak: i32,
    pub prop_net: Option<f64>,
}

pub fn evaluate(
    symbol: &str,
    indicators: &HashMap<String, Indicator>,
    rows: &[HistoryRow],
) -> SignalSnapshot {
    let closes: Vec<f64> = rows.iter().map(|r| r.close).collect();
    let last = closes.last().copied();
    let ma50 = sma(&closes, 50);
    let above_ma50 = match (last, ma50) {
        (Some(l), Some(m)) => Some(l > m),
        _ => None,
    };
    let prop_net = rows.iter().rev().find_map(|r| r.prop_net);
    SignalSnapshot {
        symbol: symbol.to_string(),
        pe_ratio: relative(indicators.get("P/E")),
        pb_ratio: relative(indicators.get("P/B")),
        above_ma50,
        dist_52w_pct: dist_from_52w_high(rows),
        foreign_streak: foreign_net_streak(rows),
        prop_net,
    }
}

pub const FILTER_KEYS: [&str; 4] = ["filter_pe", "filter_pb", "filter_ma50", "filter_streak"];

pub fn matches_filter(snap: &SignalSnapshot, idx: usize) -> bool {
    match idx {
        0 => snap.pe_ratio.map(|r| r < 1.0).unwrap_or(false),
        1 => snap.pb_ratio.map(|r| r < 1.0).unwrap_or(false),
        2 => snap.above_ma50 == Some(true),
        3 => snap.foreign_streak >= 3,
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(close: f64, high: f64, buy: f64, sell: f64) -> HistoryRow {
        HistoryRow {
            symbol: "FPT".into(),
            date: "2026-12-25".into(),
            open: close,
            high,
            low: close,
            close,
            basic: close,
            volume: 100.0,
            foreign_buy_value: buy,
            foreign_sell_value: sell,
            prop_net: None,
        }
    }

    #[test]
    fn test_sma_and_streak() {
        assert_eq!(sma(&[1.0, 2.0, 3.0], 2), Some(2.5));
        assert_eq!(sma(&[1.0], 2), None);
        let rows = vec![
            row(10.0, 12.0, 0.0, 5.0),
            row(11.0, 12.0, 10.0, 0.0),
            row(12.0, 12.0, 5.0, 1.0),
        ];
        assert_eq!(foreign_net_streak(&rows), 2);
        assert_eq!(dist_from_52w_high(&rows), Some(0.0));
    }
}
