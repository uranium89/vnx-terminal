use crate::fireant::{Dividend, FinancialPeriod, Fundamental, Indicator};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompanyType {
    NonFinancial,
    Bank,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pillar {
    Moat,
    Health,
    CashFlow,
    Valuation,
    CapitalAllocation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Grade {
    Pass,
    Warn,
    Fail,
    NA,
}

impl Grade {
    pub fn points(self) -> Option<u32> {
        match self {
            Grade::Pass => Some(2),
            Grade::Warn => Some(1),
            Grade::Fail => Some(0),
            Grade::NA => None,
        }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            Grade::Pass => "✓",
            Grade::Warn => "!",
            Grade::Fail => "✗",
            Grade::NA => "—",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Criterion {
    pub pillar: Pillar,
    pub key: &'static str,
    pub grade: Grade,
    pub value_text: String,
    pub threshold_text: &'static str,
}

#[derive(Debug, Clone)]
pub struct BerkshireScore {
    pub company_type: CompanyType,
    pub score: Option<u8>, // 0..=100 normalized over available criteria
    pub passed: usize,
    pub total_available: usize,
    pub criteria: Vec<Criterion>,
    pub red_flags: Vec<(&'static str, String)>,
}

impl BerkshireScore {
    /// Normalized 0..=100 score for a single Berkshire pillar across available criteria.
    pub fn pillar_score(&self, pillar: Pillar) -> Option<u8> {
        let mut earned = 0u32;
        let mut max_pts = 0u32;
        for c in &self.criteria {
            if c.pillar == pillar {
                if let Some(pts) = c.grade.points() {
                    earned += pts;
                    max_pts += 2;
                }
            }
        }
        if max_pts > 0 {
            Some(((earned as f64 / max_pts as f64) * 100.0).round() as u8)
        } else {
            None
        }
    }
}

/// Detect whether annual financial statements belong to a bank / financial institution.
/// Uses FireAnt's authoritative `financialValues.CompanyType` ("Bank", "Securities", "Insurance")
/// first, then falls back to bank-specific keys (`DepositOfCustomer`, `CustomerLoan`, `NIM`,
/// `NPLToLoan`, `LDR`, `CAR`, `ProfitAfterIncomeTaxOfBank`, or `NetInterestIncome`).
/// Note: FireAnt synthesizes `NetSale` (> NII) and `GrossProfit` even for banks like ACB/VCB.
pub fn detect_company_type(periods: &[FinancialPeriod]) -> CompanyType {
    const BANK_KEYS: &[&str] = &[
        "DepositOfCustomer",
        "CustomerLoan",
        "NIM",
        "NPLToLoan",
        "LDR",
        "CAR",
        "ProfitAfterIncomeTaxOfBank",
    ];
    for p in periods {
        if let Some(ct) = p.company_type.as_deref() {
            let lower = ct.to_ascii_lowercase();
            if matches!(lower.as_str(), "bank" | "securities" | "insurance") {
                return CompanyType::Bank;
            }
            if lower == "general" {
                return CompanyType::NonFinancial;
            }
        }
    }
    if periods
        .iter()
        .any(|p| BANK_KEYS.iter().any(|k| p.values.contains_key(*k)))
    {
        return CompanyType::Bank;
    }
    if periods
        .iter()
        .any(|p| p.values.get("NetInterestIncome").copied().unwrap_or(0.0).abs() > 0.0)
    {
        return CompanyType::Bank;
    }
    CompanyType::NonFinancial
}

fn cagr(oldest: f64, newest: f64, years: usize) -> Option<f64> {
    if years == 0 || oldest <= 0.0 || newest <= 0.0 {
        return None;
    }
    Some((newest / oldest).powf(1.0 / years as f64) - 1.0)
}

fn avg(vals: &[f64]) -> Option<f64> {
    if vals.is_empty() {
        None
    } else {
        Some(vals.iter().sum::<f64>() / vals.len() as f64)
    }
}

fn ratios(periods: &[FinancialPeriod], num_key: &str, den_key: &str) -> Vec<f64> {
    periods
        .iter()
        .filter_map(|p| {
            let n = *p.values.get(num_key)?;
            let d = *p.values.get(den_key)?;
            if d > 0.0 {
                Some(n / d)
            } else {
                None
            }
        })
        .collect()
}

fn sorted_annual_asc(periods: &[FinancialPeriod]) -> Vec<&FinancialPeriod> {
    let mut annual: Vec<&FinancialPeriod> = periods.iter().filter(|p| p.quarter == 0).collect();
    if annual.is_empty() {
        annual = periods.iter().collect();
    }
    annual.sort_by_key(|p| (p.year, p.quarter));
    annual
}

/// Evaluate a company using a 5-pillar Berkshire Hathaway inspired scorecard.
pub fn evaluate_berkshire(
    indicators: &HashMap<String, Indicator>,
    fund: &Fundamental,
    financials: &[FinancialPeriod],
    dividends: &[Dividend],
) -> BerkshireScore {
    let company_type = detect_company_type(financials);
    let annual_asc = sorted_annual_asc(financials);
    let mut criteria = Vec::new();
    let mut red_flags: Vec<(&'static str, String)> = Vec::new();

    // Helper: average indicator ROE vs computed ROE across annual periods
    let computed_roes = ratios(financials, "ProfitAfterTax", "TotalStockHolderEquity");
    let roe = if !computed_roes.is_empty() {
        avg(&computed_roes)
    } else {
        indicators
            .get("ROE")
            .and_then(|i| i.value)
            .map(|v| if v.abs() > 1.5 { v / 100.0 } else { v })
    };

    // --- Pillar 1: Moat ---
    match roe {
        Some(v) => {
            let grade = if v >= 0.15 {
                Grade::Pass
            } else if v >= 0.10 {
                Grade::Warn
            } else {
                Grade::Fail
            };
            criteria.push(Criterion {
                pillar: Pillar::Moat,
                key: "bk_roe",
                grade,
                value_text: format!("{:.1}%", v * 100.0),
                threshold_text: "≥ 15%",
            });
        }
        None => criteria.push(Criterion {
            pillar: Pillar::Moat,
            key: "bk_roe",
            grade: Grade::NA,
            value_text: "N/A".to_string(),
            threshold_text: "≥ 15%",
        }),
    }

    let push_metric_hi = |criteria: &mut Vec<Criterion>,
                          pillar: Pillar,
                          key: &'static str,
                          val: Option<f64>,
                          pass: f64,
                          warn: f64,
                          thr: &'static str| {
        criteria.push(match val {
            Some(v) => Criterion {
                pillar,
                key,
                grade: if v >= pass {
                    Grade::Pass
                } else if v >= warn {
                    Grade::Warn
                } else {
                    Grade::Fail
                },
                value_text: format!("{:.2}%", v * 100.0),
                threshold_text: thr,
            },
            None => Criterion {
                pillar,
                key,
                grade: Grade::NA,
                value_text: "N/A".to_string(),
                threshold_text: thr,
            },
        });
    };

    let push_metric_lo = |criteria: &mut Vec<Criterion>,
                          pillar: Pillar,
                          key: &'static str,
                          val: Option<f64>,
                          pass: f64,
                          warn: f64,
                          thr: &'static str| {
        criteria.push(match val {
            Some(v) => Criterion {
                pillar,
                key,
                grade: if v <= pass {
                    Grade::Pass
                } else if v <= warn {
                    Grade::Warn
                } else {
                    Grade::Fail
                },
                value_text: format!("{:.2}%", v * 100.0),
                threshold_text: thr,
            },
            None => Criterion {
                pillar,
                key,
                grade: Grade::NA,
                value_text: "N/A".to_string(),
                threshold_text: thr,
            },
        });
    };

    let latest = annual_asc.last().copied();
    let latest_val = |k: &str| latest.and_then(|p| p.values.get(k).copied());

    match company_type {
        CompanyType::NonFinancial => {
            let gm = avg(&ratios(financials, "GrossProfit", "NetSale"));
            criteria.push(match gm {
                Some(v) => Criterion {
                    pillar: Pillar::Moat,
                    key: "bk_gross_margin",
                    grade: if v >= 0.30 {
                        Grade::Pass
                    } else if v >= 0.20 {
                        Grade::Warn
                    } else {
                        Grade::Fail
                    },
                    value_text: format!("{:.1}%", v * 100.0),
                    threshold_text: "≥ 30%",
                },
                None => Criterion {
                    pillar: Pillar::Moat,
                    key: "bk_gross_margin",
                    grade: Grade::NA,
                    value_text: "N/A".to_string(),
                    threshold_text: "≥ 30%",
                },
            });

            let nm = avg(&ratios(financials, "ProfitAfterTax", "NetSale"));
            criteria.push(match nm {
                Some(v) => Criterion {
                    pillar: Pillar::Moat,
                    key: "bk_net_margin",
                    grade: if v >= 0.15 {
                        Grade::Pass
                    } else if v >= 0.08 {
                        Grade::Warn
                    } else {
                        Grade::Fail
                    },
                    value_text: format!("{:.1}%", v * 100.0),
                    threshold_text: "≥ 15%",
                },
                None => Criterion {
                    pillar: Pillar::Moat,
                    key: "bk_net_margin",
                    grade: Grade::NA,
                    value_text: "N/A".to_string(),
                    threshold_text: "≥ 15%",
                },
            });
        }
        CompanyType::Bank => {
            // NIM (biên lãi ròng), CIR (chi phí / thu nhập), COF (chi phí vốn)
            push_metric_hi(
                &mut criteria,
                Pillar::Moat,
                "bk_nim",
                latest_val("NIM"),
                0.035,
                0.025,
                "≥ 3.5%",
            );
            push_metric_lo(
                &mut criteria,
                Pillar::Moat,
                "bk_cir",
                latest_val("CIR"),
                0.35,
                0.45,
                "≤ 35%",
            );
            push_metric_lo(
                &mut criteria,
                Pillar::Moat,
                "bk_cof",
                latest_val("COF"),
                0.035,
                0.05,
                "≤ 3.5%",
            );
        }
    }

    let roa = avg(&ratios(financials, "ProfitAfterTax", "TotalAsset"));
    let (roa_pass, roa_warn, roa_thr) = match company_type {
        CompanyType::NonFinancial => (0.08, 0.04, "≥ 8%"),
        CompanyType::Bank => (0.015, 0.008, "≥ 1.5%"),
    };
    criteria.push(match roa {
        Some(v) => Criterion {
            pillar: Pillar::Moat,
            key: "bk_roa",
            grade: if v >= roa_pass {
                Grade::Pass
            } else if v >= roa_warn {
                Grade::Warn
            } else {
                Grade::Fail
            },
            value_text: format!("{:.2}%", v * 100.0),
            threshold_text: roa_thr,
        },
        None => Criterion {
            pillar: Pillar::Moat,
            key: "bk_roa",
            grade: Grade::NA,
            value_text: "N/A".to_string(),
            threshold_text: roa_thr,
        },
    });

    // --- Pillar 2: Financial Health / Asset Quality ---
    match company_type {
        CompanyType::NonFinancial => {
            let de = latest.and_then(|p| {
                let d = *p.values.get("TotalDebt")?;
                let e = *p.values.get("TotalStockHolderEquity")?;
                if e > 0.0 {
                    Some(d / e)
                } else {
                    None
                }
            });
            criteria.push(match de {
                Some(v) => {
                    if v > 1.5 {
                        red_flags.push(("bk_rf_high_debt", format!("{v:.2}×")));
                    }
                    Criterion {
                        pillar: Pillar::Health,
                        key: "bk_de",
                        grade: if v <= 0.5 {
                            Grade::Pass
                        } else if v <= 1.0 {
                            Grade::Warn
                        } else {
                            Grade::Fail
                        },
                        value_text: format!("{v:.2}×"),
                        threshold_text: "≤ 0.5×",
                    }
                }
                None => Criterion {
                    pillar: Pillar::Health,
                    key: "bk_de",
                    grade: Grade::NA,
                    value_text: "N/A".to_string(),
                    threshold_text: "≤ 0.5×",
                },
            });
        }
        CompanyType::Bank => {
            let ea = latest_val("EquityToAsset").or_else(|| {
                let e = latest_val("TotalStockHolderEquity")?;
                let a = latest_val("TotalAsset")?;
                if a > 0.0 { Some(e / a) } else { None }
            });
            if let Some(v) = ea {
                if v < 0.05 {
                    red_flags.push(("bk_rf_thin_equity", format!("{:.1}%", v * 100.0)));
                }
            }
            push_metric_hi(
                &mut criteria,
                Pillar::Health,
                "bk_eq_assets",
                ea,
                0.10,
                0.07,
                "≥ 10%",
            );

            let car = latest_val("CAR");
            if let Some(v) = car {
                if v < 0.08 {
                    red_flags.push(("bk_rf_low_car", format!("{:.2}%", v * 100.0)));
                }
            }
            push_metric_hi(
                &mut criteria,
                Pillar::Health,
                "bk_car",
                car,
                0.11,
                0.085,
                "≥ 11%",
            );

            let npl = latest_val("NPLToLoan");
            if let Some(v) = npl {
                if v > 0.03 {
                    red_flags.push(("bk_rf_high_npl", format!("{:.2}%", v * 100.0)));
                }
            }
            push_metric_lo(
                &mut criteria,
                Pillar::Health,
                "bk_npl",
                npl,
                0.015,
                0.025,
                "≤ 1.5%",
            );

            let llr = latest_val("LoanlossReservesToNPL");
            if let Some(v) = llr {
                if v < 0.50 {
                    red_flags.push(("bk_rf_low_llr", format!("{:.0}%", v * 100.0)));
                }
            }
            push_metric_hi(
                &mut criteria,
                Pillar::Health,
                "bk_llr",
                llr,
                1.00,
                0.70,
                "≥ 100%",
            );
        }
    }

    let profits: Vec<f64> = annual_asc
        .iter()
        .filter_map(|p| p.values.get("ProfitAfterTax").copied())
        .collect();
    if !profits.is_empty() {
        let losses = profits.iter().filter(|&&v| v <= 0.0).count();
        if losses >= 2 {
            red_flags.push(("bk_rf_losses", format!("{losses}/{}", profits.len())));
        }
        criteria.push(Criterion {
            pillar: Pillar::Health,
            key: "bk_profit_consistency",
            grade: if losses == 0 {
                Grade::Pass
            } else if losses == 1 {
                Grade::Warn
            } else {
                Grade::Fail
            },
            value_text: format!("{}/{}", profits.len() - losses, profits.len()),
            threshold_text: "100%",
        });
    } else {
        criteria.push(Criterion {
            pillar: Pillar::Health,
            key: "bk_profit_consistency",
            grade: Grade::NA,
            value_text: "N/A".to_string(),
            threshold_text: "100%",
        });
    }

    // --- Pillar 3: Cash Flow & Owner Earnings (Non-Fin) / Liquidity (Bank) ---
    let mut latest_fcf: Option<f64> = None;
    if company_type == CompanyType::Bank {
        let ldr = latest_val("LDR").or_else(|| {
            let l = latest_val("CustomerLoan")?;
            let d = latest_val("DepositOfCustomer")?;
            if d > 0.0 { Some(l / d) } else { None }
        });
        if let Some(v) = ldr {
            if v > 1.35 {
                red_flags.push(("bk_rf_high_ldr", format!("{:.1}%", v * 100.0)));
            }
        }
        push_metric_lo(
            &mut criteria,
            Pillar::CashFlow,
            "bk_ldr",
            ldr,
            1.05,
            1.20,
            "≤ 105%",
        );

        let lar = latest_val("LAR").or_else(|| {
            let l = latest_val("CustomerLoan")?;
            let a = latest_val("TotalAsset")?;
            if a > 0.0 { Some(l / a) } else { None }
        });
        push_metric_lo(
            &mut criteria,
            Pillar::CashFlow,
            "bk_lar",
            lar,
            0.70,
            0.78,
            "≤ 70%",
        );
    } else {
        let ocf_ni: Vec<f64> = annual_asc
            .iter()
            .filter_map(|p| {
                let ocf = *p.values.get("CashflowFromOperatingActivity")?;
                let ni = *p.values.get("ProfitAfterTax")?;
                if ni > 0.0 {
                    Some(ocf / ni)
                } else {
                    None
                }
            })
            .collect();
        let neg_ocf_years = annual_asc
            .iter()
            .filter_map(|p| p.values.get("CashflowFromOperatingActivity"))
            .filter(|&&v| v < 0.0)
            .count();

        criteria.push(match avg(&ocf_ni) {
            Some(v) => {
                if neg_ocf_years >= 2 || v < 0.3 {
                    red_flags.push(("bk_rf_weak_ocf", format!("{v:.2}×")));
                }
                Criterion {
                    pillar: Pillar::CashFlow,
                    key: "bk_ocf_ni",
                    grade: if v >= 0.8 {
                        Grade::Pass
                    } else if v >= 0.5 {
                        Grade::Warn
                    } else {
                        Grade::Fail
                    },
                    value_text: format!("{v:.2}×"),
                    threshold_text: "≥ 0.8×",
                }
            }
            None => Criterion {
                pillar: Pillar::CashFlow,
                key: "bk_ocf_ni",
                grade: Grade::NA,
                value_text: "N/A".to_string(),
                threshold_text: "≥ 0.8×",
            },
        });

        let fcfs: Vec<f64> = annual_asc
            .iter()
            .filter_map(|p| {
                let ocf = *p.values.get("CashflowFromOperatingActivity")?;
                let cfi = *p.values.get("CashflowFromInvestingActivity")?;
                Some(ocf + cfi)
            })
            .collect();
        latest_fcf = fcfs.last().copied();
        if !fcfs.is_empty() {
            let pos = fcfs.iter().filter(|&&v| v > 0.0).count();
            let ratio = pos as f64 / fcfs.len() as f64;
            criteria.push(Criterion {
                pillar: Pillar::CashFlow,
                key: "bk_fcf_positive",
                grade: if ratio >= 0.75 {
                    Grade::Pass
                } else if ratio >= 0.5 {
                    Grade::Warn
                } else {
                    Grade::Fail
                },
                value_text: format!("{pos}/{}", fcfs.len()),
                threshold_text: "≥ 75%",
            });
        } else {
            criteria.push(Criterion {
                pillar: Pillar::CashFlow,
                key: "bk_fcf_positive",
                grade: Grade::NA,
                value_text: "N/A".to_string(),
                threshold_text: "≥ 75%",
            });
        }
    }

    // --- Pillar 4: Valuation & Margin of Safety ---
    let pe = indicators.get("P/E").and_then(|i| i.value);
    let pe_ind = indicators.get("P/E").and_then(|i| i.industry_value);
    let pb = indicators.get("P/B").and_then(|i| i.value);
    let pb_ind = indicators.get("P/B").and_then(|i| i.industry_value);

    let ey = pe.filter(|&v| v > 0.0).map(|v| 1.0 / v);
    criteria.push(match ey {
        Some(v) => Criterion {
            pillar: Pillar::Valuation,
            key: "bk_earnings_yield",
            grade: if v >= 0.08 {
                Grade::Pass
            } else if v >= 0.06 {
                Grade::Warn
            } else {
                Grade::Fail
            },
            value_text: format!("{:.1}%", v * 100.0),
            threshold_text: "≥ 8%",
        },
        None => Criterion {
            pillar: Pillar::Valuation,
            key: "bk_earnings_yield",
            grade: Grade::NA,
            value_text: "N/A".to_string(),
            threshold_text: "≥ 8%",
        },
    });

    let pe_rel = match (pe, pe_ind) {
        (Some(v), Some(iv)) if v > 0.0 && iv > 0.0 => Some(v / iv),
        _ => None,
    };
    criteria.push(match pe_rel {
        Some(v) => Criterion {
            pillar: Pillar::Valuation,
            key: "bk_pe_vs_ind",
            grade: if v <= 0.9 {
                Grade::Pass
            } else if v <= 1.15 {
                Grade::Warn
            } else {
                Grade::Fail
            },
            value_text: format!("{v:.2}×"),
            threshold_text: "≤ 0.9×",
        },
        None => Criterion {
            pillar: Pillar::Valuation,
            key: "bk_pe_vs_ind",
            grade: Grade::NA,
            value_text: "N/A".to_string(),
            threshold_text: "≤ 0.9×",
        },
    });

    let pb_rel = match (pb, pb_ind) {
        (Some(v), Some(iv)) if v > 0.0 && iv > 0.0 => Some(v / iv),
        _ => None,
    };
    criteria.push(match pb_rel {
        Some(v) => Criterion {
            pillar: Pillar::Valuation,
            key: "bk_pb_vs_ind",
            grade: if v <= 0.9 {
                Grade::Pass
            } else if v <= 1.15 {
                Grade::Warn
            } else {
                Grade::Fail
            },
            value_text: format!("{v:.2}×"),
            threshold_text: "≤ 0.9×",
        },
        None => Criterion {
            pillar: Pillar::Valuation,
            key: "bk_pb_vs_ind",
            grade: Grade::NA,
            value_text: "N/A".to_string(),
            threshold_text: "≤ 0.9×",
        },
    });

    if company_type == CompanyType::NonFinancial {
        let fcf_yield = match (latest_fcf, fund.market_cap) {
            (Some(fcf), Some(cap)) if cap > 0.0 => Some(fcf / cap),
            _ => None,
        };
        criteria.push(match fcf_yield {
            Some(v) => Criterion {
                pillar: Pillar::Valuation,
                key: "bk_fcf_yield",
                grade: if v >= 0.06 {
                    Grade::Pass
                } else if v >= 0.03 {
                    Grade::Warn
                } else {
                    Grade::Fail
                },
                value_text: format!("{:.1}%", v * 100.0),
                threshold_text: "≥ 6%",
            },
            None => Criterion {
                pillar: Pillar::Valuation,
                key: "bk_fcf_yield",
                grade: Grade::NA,
                value_text: "N/A".to_string(),
                threshold_text: "≥ 6%",
            },
        });
    }

    // --- Pillar 5: Capital Allocation & Dividends ---
    let cash_div_years = dividends
        .iter()
        .filter(|d| d.cash_dividend.unwrap_or(0.0) > 0.0)
        .count();
    criteria.push(Criterion {
        pillar: Pillar::CapitalAllocation,
        key: "bk_div_years",
        grade: if cash_div_years >= 3 {
            Grade::Pass
        } else if cash_div_years >= 1 {
            Grade::Warn
        } else {
            Grade::Fail
        },
        value_text: format!("{cash_div_years}y"),
        threshold_text: "≥ 3y",
    });

    let profit_cagr = if annual_asc.len() >= 2 {
        let first = annual_asc.first().and_then(|p| p.values.get("ProfitAfterTax").copied());
        let last = annual_asc.last().and_then(|p| p.values.get("ProfitAfterTax").copied());
        let yrs = annual_asc.len() - 1;
        match (first, last) {
            (Some(f), Some(l)) => cagr(f, l, yrs),
            _ => None,
        }
    } else {
        None
    };
    criteria.push(match profit_cagr {
        Some(v) => {
            if v < -0.10 {
                red_flags.push(("bk_rf_shrinking_profit", format!("{:+.1}%/y", v * 100.0)));
            }
            Criterion {
                pillar: Pillar::CapitalAllocation,
                key: "bk_profit_cagr",
                grade: if v >= 0.10 {
                    Grade::Pass
                } else if v >= 0.0 {
                    Grade::Warn
                } else {
                    Grade::Fail
                },
                value_text: format!("{:+.1}%/y", v * 100.0),
                threshold_text: "≥ 10%",
            }
        }
        None => Criterion {
            pillar: Pillar::CapitalAllocation,
            key: "bk_profit_cagr",
            grade: Grade::NA,
            value_text: "N/A".to_string(),
            threshold_text: "≥ 10%",
        },
    });

    let eq_cagr = if annual_asc.len() >= 2 {
        let first = annual_asc
            .first()
            .and_then(|p| p.values.get("TotalStockHolderEquity").copied());
        let last = annual_asc
            .last()
            .and_then(|p| p.values.get("TotalStockHolderEquity").copied());
        let yrs = annual_asc.len() - 1;
        match (first, last) {
            (Some(f), Some(l)) => cagr(f, l, yrs),
            _ => None,
        }
    } else {
        None
    };
    criteria.push(match eq_cagr {
        Some(v) => Criterion {
            pillar: Pillar::CapitalAllocation,
            key: "bk_equity_cagr",
            grade: if v >= 0.10 {
                Grade::Pass
            } else if v >= 0.0 {
                Grade::Warn
            } else {
                Grade::Fail
            },
            value_text: format!("{:+.1}%/y", v * 100.0),
            threshold_text: "≥ 10%",
        },
        None => Criterion {
            pillar: Pillar::CapitalAllocation,
            key: "bk_equity_cagr",
            grade: Grade::NA,
            value_text: "N/A".to_string(),
            threshold_text: "≥ 10%",
        },
    });

    let mut earned = 0u32;
    let mut max_pts = 0u32;
    let mut passed = 0usize;
    let mut total_available = 0usize;
    for c in &criteria {
        if let Some(pts) = c.grade.points() {
            earned += pts;
            max_pts += 2;
            total_available += 1;
            if c.grade == Grade::Pass {
                passed += 1;
            }
        }
    }
    let score = if max_pts > 0 {
        Some(((earned as f64 / max_pts as f64) * 100.0).round() as u8)
    } else {
        None
    };

    BerkshireScore {
        company_type,
        score,
        passed,
        total_available,
        criteria,
        red_flags,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn period(year: i64, pairs: &[(&str, f64)]) -> FinancialPeriod {
        FinancialPeriod {
            year,
            quarter: 0,
            company_type: None,
            values: pairs.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
        }
    }

    #[test]
    fn test_non_financial_strong_moat_scores_high() {
        let financials = vec![
            period(
                2022,
                &[
                    ("NetSale", 100.0),
                    ("GrossProfit", 40.0),
                    ("ProfitAfterTax", 20.0),
                    ("TotalAsset", 150.0),
                    ("TotalDebt", 20.0),
                    ("TotalStockHolderEquity", 100.0),
                    ("CashflowFromOperatingActivity", 22.0),
                    ("CashflowFromInvestingActivity", -6.0),
                ],
            ),
            period(
                2023,
                &[
                    ("NetSale", 120.0),
                    ("GrossProfit", 48.0),
                    ("ProfitAfterTax", 25.0),
                    ("TotalAsset", 170.0),
                    ("TotalDebt", 20.0),
                    ("TotalStockHolderEquity", 120.0),
                    ("CashflowFromOperatingActivity", 26.0),
                    ("CashflowFromInvestingActivity", -7.0),
                ],
            ),
            period(
                2024,
                &[
                    ("NetSale", 140.0),
                    ("GrossProfit", 56.0),
                    ("ProfitAfterTax", 30.0),
                    ("TotalAsset", 190.0),
                    ("TotalDebt", 18.0),
                    ("TotalStockHolderEquity", 145.0),
                    ("CashflowFromOperatingActivity", 32.0),
                    ("CashflowFromInvestingActivity", -8.0),
                ],
            ),
        ];
        let mut inds = HashMap::new();
        inds.insert(
            "P/E".to_string(),
            Indicator {
                value: Some(10.0),
                industry_value: Some(14.0),
            },
        );
        inds.insert(
            "P/B".to_string(),
            Indicator {
                value: Some(1.6),
                industry_value: Some(2.0),
            },
        );
        let fund = Fundamental {
            market_cap: Some(300.0),
            ..Default::default()
        };
        let divs = vec![
            Dividend {
                year: 2024,
                cash_dividend: Some(1500.0),
                stock_dividend: None,
            },
            Dividend {
                year: 2023,
                cash_dividend: Some(1500.0),
                stock_dividend: None,
            },
            Dividend {
                year: 2022,
                cash_dividend: Some(1000.0),
                stock_dividend: None,
            },
        ];

        let bk = evaluate_berkshire(&inds, &fund, &financials, &divs);
        assert_eq!(bk.company_type, CompanyType::NonFinancial);
        assert!(bk.score.unwrap() >= 90, "score was {:?}", bk.score);
        assert!(bk.pillar_score(Pillar::Moat).unwrap() >= 90);
        assert!(bk.pillar_score(Pillar::Health).unwrap() >= 90);
        assert!(bk.pillar_score(Pillar::Valuation).unwrap() >= 90);
        assert!(bk.pillar_score(Pillar::CapitalAllocation).unwrap() >= 90);
        assert!(bk.red_flags.is_empty());
    }

    #[test]
    fn test_bank_detection_and_scoring() {
        let financials = vec![
            period(
                2023,
                &[
                    ("NetInterestIncome", 50.0),
                    ("ProfitAfterTax", 22.0),
                    ("TotalAsset", 1000.0),
                    ("TotalStockHolderEquity", 110.0),
                ],
            ),
            period(
                2024,
                &[
                    ("NetInterestIncome", 60.0),
                    ("ProfitAfterTax", 26.0),
                    ("TotalAsset", 1150.0),
                    ("TotalStockHolderEquity", 130.0),
                ],
            ),
        ];
        let bk = evaluate_berkshire(&HashMap::new(), &Fundamental::default(), &financials, &[]);
        assert_eq!(bk.company_type, CompanyType::Bank);
        // Should not include non-financial D/E or FCF criteria
        assert!(bk.criteria.iter().all(|c| c.key != "bk_de" && c.key != "bk_ocf_ni"));
        assert!(bk.criteria.iter().any(|c| c.key == "bk_eq_assets"));
        assert!(bk.score.unwrap() >= 60);
    }

    #[test]
    fn test_bank_with_synthesized_netsale_greater_than_nii() {
        // Real VCB/ACB FireAnt payload: NetSale is ~2x NII and GrossProfit > NII
        let mut p = period(
            2025,
            &[
                ("NetInterestIncome", 58_771.0),
                ("NetSale", 117_071.0),
                ("GrossProfit", 62_241.0),
                ("ProfitAfterTax", 33_000.0),
                ("TotalAsset", 2_442_279.0),
                ("TotalDebt", 2_217_720.0),
                ("TotalStockHolderEquity", 224_558.0),
                ("DepositOfCustomer", 1_500_000.0),
                ("CustomerLoan", 1_400_000.0),
            ],
        );
        p.company_type = Some("Bank".to_string());
        let bk = evaluate_berkshire(&HashMap::new(), &Fundamental::default(), &[p], &[]);
        assert_eq!(bk.company_type, CompanyType::Bank);
        assert!(bk.red_flags.iter().all(|(k, _)| *k != "bk_rf_high_debt"));
        assert!(bk.criteria.iter().all(|c| c.key != "bk_de"));
    }

    #[test]
    fn test_bank_with_zero_sales_keys_not_flagged_high_debt() {
        // FireAnt can emit NetSale: 0 / GrossProfit: 0 alongside NetInterestIncome for banks
        let financials = vec![period(
            2024,
            &[
                ("NetInterestIncome", 60.0),
                ("NetSale", 0.0),
                ("GrossProfit", 0.0),
                ("ProfitAfterTax", 26.0),
                ("TotalAsset", 1085.0),
                ("TotalDebt", 985.0),
                ("TotalStockHolderEquity", 100.0),
            ],
        )];
        let bk = evaluate_berkshire(&HashMap::new(), &Fundamental::default(), &financials, &[]);
        assert_eq!(bk.company_type, CompanyType::Bank);
        assert!(bk.red_flags.iter().all(|(k, _)| *k != "bk_rf_high_debt"));
        assert!(bk.criteria.iter().all(|c| c.key != "bk_de"));
    }

    #[test]
    fn test_bank_specific_metrics_and_risk_red_flags() {
        let mut risky = period(
            2025,
            &[
                ("NIM", 0.022),
                ("CIR", 0.48),
                ("COF", 0.055),
                ("CAR", 0.075),
                ("NPLToLoan", 0.036),
                ("LoanlossReservesToNPL", 0.42),
                ("LDR", 1.40),
                ("LAR", 0.80),
                ("EquityToAsset", 0.048),
                ("ProfitAfterTax", 5.0),
                ("TotalAsset", 1000.0),
                ("TotalStockHolderEquity", 48.0),
            ],
        );
        risky.company_type = Some("Bank".to_string());
        let bk = evaluate_berkshire(&HashMap::new(), &Fundamental::default(), &[risky], &[]);
        assert_eq!(bk.company_type, CompanyType::Bank);
        assert!(bk.criteria.iter().any(|c| c.key == "bk_nim"));
        assert!(bk.criteria.iter().any(|c| c.key == "bk_npl"));
        assert!(bk.criteria.iter().any(|c| c.key == "bk_llr"));
        assert!(bk.criteria.iter().any(|c| c.key == "bk_car"));
        assert!(bk.criteria.iter().any(|c| c.key == "bk_ldr"));
        let rf_keys: Vec<&str> = bk.red_flags.iter().map(|(k, _)| *k).collect();
        assert!(rf_keys.contains(&"bk_rf_low_car"));
        assert!(rf_keys.contains(&"bk_rf_high_npl"));
        assert!(rf_keys.contains(&"bk_rf_low_llr"));
        assert!(rf_keys.contains(&"bk_rf_high_ldr"));
    }

    #[test]
    fn test_red_flags_and_missing_data_normalized() {
        let financials = vec![period(
            2024,
            &[
                ("NetSale", 100.0),
                ("ProfitAfterTax", 10.0),
                ("TotalDebt", 200.0),
                ("TotalStockHolderEquity", 100.0),
                ("CashflowFromOperatingActivity", -5.0),
            ],
        )];
        let bk = evaluate_berkshire(&HashMap::new(), &Fundamental::default(), &financials, &[]);
        assert!(bk.total_available < bk.criteria.len());
        assert!(bk.red_flags.iter().any(|(k, _)| *k == "bk_rf_high_debt"));
        assert!(bk.score.is_some());
    }
}
