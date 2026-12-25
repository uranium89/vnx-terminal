use crate::config::Alert;
use crate::fireant::Quote;
use std::collections::HashSet;

pub struct AlertEngine {
    alerts: Vec<Alert>,
    fired: HashSet<(String, String, i64)>,
}

impl AlertEngine {
    pub fn new(alerts: Vec<Alert>) -> Self {
        Self {
            alerts,
            fired: HashSet::new(),
        }
    }

    pub fn evaluate(&mut self, quote: &Quote) -> Vec<Alert> {
        let mut triggered = Vec::new();
        for alert in &self.alerts {
            if alert.symbol != quote.symbol {
                continue;
            }
            let key = (
                alert.symbol.clone(),
                alert.op.clone(),
                (alert.price * 100.0).round() as i64,
            );
            if self.fired.contains(&key) {
                continue;
            }
            if alert.holds(quote.last) {
                self.fired.insert(key);
                triggered.push(alert.clone());
            }
        }
        triggered
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fires_once_per_session() {
        let mut eng = AlertEngine::new(vec![Alert {
            symbol: "FPT".into(),
            op: ">=".into(),
            price: 45_000.0,
        }]);
        let q = Quote {
            symbol: "FPT".into(),
            date: "2026-12-25".into(),
            last: 45_950.0,
            change: 450.0,
            pct: 0.99,
            volume: 1000.0,
        };
        assert_eq!(eng.evaluate(&q).len(), 1);
        assert_eq!(eng.evaluate(&q).len(), 0);
    }
}
