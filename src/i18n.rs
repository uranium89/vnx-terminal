pub fn tr(lang: &str, key: &str) -> &'static str {
    let en = lang == "en";
    match key {
        "app_title" => if en { "vnx-terminal — VN price board" } else { "vnx-terminal — Bảng giá VN" },
        "watch_order" => if en { "Watchlist order" } else { "Thứ tự gốc" },
        "gainers" => if en { "% high to low" } else { "% giảm dần" },
        "losers" => if en { "% low to high" } else { "% tăng dần" },
        "stale" => if en { "stale" } else { "giá cũ" },
        "watchlist_form" => if en { "Symbol | Enter save · Esc cancel" } else { "Mã cổ phiếu | Enter lưu · Esc huỷ" },
        "modal_input_keys" => if en { "Enter save · Esc cancel" } else { "Enter lưu · Esc huỷ" },
        "modal_position_keys" => if en { "Tab next · Enter save · Esc cancel" } else { "Tab chuyển · Enter lưu · Esc huỷ" },
        "modal_delete_keys" => if en { "Y confirm · N / Esc cancel" } else { "Y đồng ý · N / Esc huỷ" },
        "invalid_symbol" => if en { "Enter a valid alphanumeric symbol" } else { "Nhập mã hợp lệ (chữ/số)" },
        "duplicate_symbol" => if en { "Already in watchlist." } else { "Đã có mã này trong watchlist." },
        "watchlist_min_one" => if en { "Keep at least one symbol in watchlist." } else { "Cần giữ ít nhất 1 mã trong watchlist." },
        "position_form" => if en { "Add / Edit position" } else { "Thêm / Sửa vị thế" },
        "invalid_position" => if en { "Enter a symbol and two positive numbers" } else { "Nhập mã và hai số dương" },
        "invalid_qty" => if en { "Quantity must be a positive number" } else { "Số lượng phải là số dương" },
        "invalid_cost" => if en { "Average cost must be a positive number" } else { "Giá vốn phải là số dương" },
        "invalid_total" => if en { "Total value overflows — check qty and cost" } else { "Tổng giá trị vượt giới hạn — kiểm tra KL và giá vốn" },
        "active_pane" => if en { "ACTIVE" } else { "ĐANG CHỌN" },
        "duplicate_position" => if en { "Already held. Press E to edit." } else { "Đã có mã này. Nhấn E để sửa." },
        "position_keys" => if en { "A add · E edit · D delete · R refresh · T range · Enter detail · Esc back" } else { "A thêm · E sửa · D xoá · R cập nhật · T kỳ hạn · Enter chi tiết · Esc về" },
        "preview" => if en { "Close (₫)" } else { "Giá đóng cửa (₫)" },
        "pf_pnl_chart" => if en { "Portfolio P&L" } else { "Lãi/lỗ danh mục" },
        "pf_title" => if en { "Company profile & ownership" } else { "Hồ sơ doanh nghiệp & cổ đông" },
        "pf_overview" => if en { "Business overview" } else { "Tổng quan ngành nghề" },
        "pf_business_areas" => if en { "Business areas" } else { "Lĩnh vực kinh doanh" },
        "pf_general" => if en { "General info" } else { "Thông tin chung" },
        "pf_hq" => if en { "Headquarters" } else { "Trụ sở" },
        "pf_founded" => if en { "Founded" } else { "Thành lập" },
        "pf_listed" => if en { "Listed" } else { "Niêm yết" },
        "pf_employees" => if en { "Employees" } else { "Nhân sự" },
        "pf_charter_cap" => if en { "Charter capital" } else { "Vốn điều lệ" },
        "pf_ownership" => if en { "Ownership" } else { "Cơ cấu sở hữu" },
        "own_state" => if en { "State" } else { "Nhà nước" },
        "own_foreign" => if en { "Foreign" } else { "Nước ngoài" },
        "own_other" => if en { "Other" } else { "Khác" },
        "pf_holders" => if en { "Major shareholders" } else { "Cổ đông lớn" },
        "holder_name" => if en { "Shareholder" } else { "Cổ đông" },
        "holder_role" => if en { "Role / Type" } else { "Vai trò / Loại" },
        "holder_org" => if en { "Organization" } else { "Tổ chức" },
        "holder_founder" => if en { "Founder" } else { "Sáng lập" },
        "pf_keys" => if en { "j/k scroll · R refresh · Esc back · Q quit" } else { "j/k cuộn · R tải lại · Esc về · Q thoát" },
        "detail_keys" => if en { "F financials · I profile & holders · R refresh · Esc back" } else { "F BCTC · I hồ sơ & cổ đông · R tải lại · Esc về" },
        "report_keys" => if en { "1 quarterly · 2/Y annual · T toggle · B Berkshire · R refresh · Esc back · Q quit" } else { "1 quý · 2/Y năm · T đổi kỳ · B Berkshire · R tải lại · Esc về · Q thoát" },
        "no_data" => if en { "No data available" } else { "Không có dữ liệu" },
        "metric" => if en { "Metric" } else { "Chỉ tiêu" },
        "income" => if en { "INCOME STATEMENT" } else { "KẾT QUẢ KINH DOANH" },
        "balance" => if en { "BALANCE SHEET" } else { "CÂN ĐỐI KẾ TOÁN" },
        "cash_flow" => if en { "CASH FLOW" } else { "LƯU CHUYỂN TIỀN TỆ" },
        "NetSale" => if en { "Net sales" } else { "Doanh thu thuần" },
        "NetInterestIncome" => if en { "Net interest income" } else { "Thu nhập lãi thuần" },
        "GrossProfit" => if en { "Gross profit" } else { "Lợi nhuận gộp" },
        "ProfitBeforeTax" => if en { "Pre-tax profit" } else { "Lợi nhuận trước thuế" },
        "ProfitAfterTax" => if en { "Net profit" } else { "Lợi nhuận sau thuế" },
        "TotalAsset" => if en { "Total assets" } else { "Tổng tài sản" },
        "TotalDebt" => if en { "Liabilities" } else { "Nợ phải trả" },
        "TotalStockHolderEquity" => if en { "Shareholders' equity" } else { "Vốn chủ sở hữu" },
        "CashAndCashEquivalentAtTheBeginningOfPeriod" => if en { "Opening cash & equiv." } else { "Tiền & TĐT đầu kỳ" },
        "CashflowFromOperatingActivity" => if en { "Operating activities" } else { "Hoạt động kinh doanh" },
        "CashflowFromInvestingActivity" => if en { "Investing activities" } else { "Hoạt động đầu tư" },
        "CashflowFromFinancingActivity" => if en { "Financing activities" } else { "Hoạt động tài chính" },
        "CashAndCashEquivalentAtTheEndOfPeriod" => if en { "Closing cash & equiv." } else { "Tiền & TĐT cuối kỳ" },
        "col_symbol" => if en { "Symbol" } else { "Mã" },
        "col_last" => if en { "Last" } else { "Giá cuối" },
        "col_change" => if en { "±" } else { "+/-" },
        "col_pct" => "±%",
        "col_volume" => if en { "Volume" } else { "KL" },
        "offline" => if en { "FireAnt unreachable · retrying…" } else { "Mất kết nối FireAnt · đang thử lại…" },
        "hints" => if en { "Enter: detail · A/E/D: edit · G: sort · M: market · N: news · S: screener · P: portfolio · L: VI/EN · Q: quit" } else { "Enter: chi tiết · A/E/D: sửa · G: xếp · M: thị trường · N: tin tức · S: lọc · P: danh mục · L: VI/EN · Q: thoát" },
        "screener_title" => if en { "Berkshire Screener (watchlist + top movers)" } else { "Bộ lọc Berkshire (watchlist + top biến động)" },
        "screener_none" => if en { "No symbols match the filters" } else { "Không mã nào khớp bộ lọc" },
        "screener_clear" => if en { "Press C to clear filters" } else { "Nhấn C để xoá bộ lọc" },
        "screener_empty_loading" => if en { "Loading universe…" } else { "Đang tải danh sách mã…" },
        "screener_hint" => if en { "1-7: toggle filter · C: clear · G: sort · R: refresh · Enter: detail · Esc: back" } else { "1-7: lọc · C: xoá lọc · G: xếp · R: làm mới · Enter: chi tiết · Esc: về" },
        "filter_pe" => if en { "P/E < industry" } else { "P/E < ngành" },
        "filter_pb" => if en { "P/B < industry" } else { "P/B < ngành" },
        "filter_ma50" => if en { "Above MA50" } else { "Trên MA50" },
        "filter_streak" => if en { "Foreign buy ≥3" } else { "KN mua ≥3" },
        "filter_berkshire" => if en { "Berkshire ≥70" } else { "BK ≥70" },
        "filter_moat" => "Moat ≥75",
        "filter_no_flags" => if en { "0 Red flags" } else { "0 Cờ đỏ" },
        "filter_valuation" => if en { "Valuation ≥65" } else { "Định giá ≥65" },
        "filter_capital" => if en { "Div & Growth ≥70" } else { "Cổ tức & TT ≥70" },
        "col_type" => if en { "Type" } else { "Loại" },
        "col_val_short" => if en { "Val" } else { "ĐG" },
        "col_cap_short" => if en { "Cap" } else { "CT/TT" },
        "col_flags" => if en { "Flag" } else { "Cờ" },
        "sort_name" => if en { "Sort: A-Z" } else { "Xếp: A-Z" },
        "sort_bk" => if en { "Sort: BK ↓" } else { "Xếp: BK ↓" },
        "bk_title" => if en { "Berkshire Check" } else { "Đánh giá Berkshire" },
        "bk_type_nonfin" => if en { "Non-Fin" } else { "Phi TC" },
        "bk_type_bank" => if en { "Bank" } else { "Ngân hàng" },
        "bk_red_flags" => if en { "Red flags" } else { "Cờ đỏ" },
        "bk_pillar_moat" => if en { "Moat" } else { "Lợi thế cạnh tranh" },
        "bk_pillar_health" => if en { "Financial Health" } else { "Sức khoẻ tài chính" },
        "bk_pillar_cashflow" => if en { "Cash Flow / Liquidity" } else { "Dòng tiền / Thanh khoản" },
        "bk_pillar_valuation" => if en { "Valuation" } else { "Định giá & An toàn" },
        "bk_pillar_capital" => if en { "Capital Alloc." } else { "Phân bổ vốn" },
        "bk_roe" => "ROE",
        "bk_gross_margin" => if en { "Gross margin" } else { "Biên gộp" },
        "bk_net_margin" => if en { "Net margin" } else { "Biên ròng" },
        "bk_nii_margin" => if en { "Net margin / NII" } else { "LNST / Thu lãi thuần" },
        "bk_nim" => if en { "NIM (net int. margin)" } else { "NIM (biên lãi ròng)" },
        "bk_cir" => if en { "CIR (cost / income)" } else { "CIR (chi phí/TN)" },
        "bk_cof" => if en { "COF (cost of funds)" } else { "COF (chi phí vốn)" },
        "bk_car" => if en { "CAR (capital adequacy)" } else { "CAR (an toàn vốn)" },
        "bk_npl" => if en { "NPL (bad loan ratio)" } else { "NPL (tỷ lệ nợ xấu)" },
        "bk_llr" => if en { "LLR (NPL coverage)" } else { "LLR (bao phủ nợ xấu)" },
        "bk_ldr" => if en { "LDR (loan / deposit)" } else { "LDR (cho vay/huy động)" },
        "bk_lar" => if en { "LAR (loan / asset)" } else { "LAR (cho vay/tài sản)" },
        "bk_roa" => "ROA",
        "bk_de" => if en { "Debt / Equity" } else { "Nợ / VCSH" },
        "bk_eq_assets" => if en { "Equity / Assets" } else { "VCSH / Tài sản" },
        "bk_profit_consistency" => if en { "Profitable years" } else { "Năm có lãi" },
        "bk_ocf_ni" => if en { "OCF / Net profit" } else { "OCF / LNST" },
        "bk_fcf_positive" => if en { "Positive FCF yrs" } else { "Năm FCF dương" },
        "bk_earnings_yield" => if en { "Earnings yield (E/P)" } else { "Lợi suất TN (E/P)" },
        "bk_pe_vs_ind" => if en { "P/E vs industry" } else { "P/E so ngành" },
        "bk_pb_vs_ind" => if en { "P/B vs industry" } else { "P/B so ngành" },
        "bk_fcf_yield" => if en { "FCF yield" } else { "Lợi suất FCF" },
        "bk_div_years" => if en { "Cash dividend yrs" } else { "Năm cổ tức tiền" },
        "bk_profit_cagr" => if en { "Net profit CAGR" } else { "Tăng trưởng LNST" },
        "bk_equity_cagr" => if en { "Equity CAGR" } else { "Tăng trưởng VCSH" },
        "bk_rf_high_debt" => if en { "High debt/equity" } else { "Nợ/VCSH quá cao" },
        "bk_rf_thin_equity" => if en { "Thin equity/assets" } else { "Vốn mỏng (E/A)" },
        "bk_rf_losses" => if en { "Repeated losses" } else { "Thua lỗ nhiều năm" },
        "bk_rf_weak_ocf" => if en { "Weak operating cash flow" } else { "Dòng tiền KD yếu" },
        "bk_rf_shrinking_profit" => if en { "Shrinking profits" } else { "Lợi nhuận suy giảm" },
        "bk_rf_low_car" => if en { "Low CAR (<8%)" } else { "CAR thấp (<8%)" },
        "bk_rf_high_npl" => if en { "High NPL (>3%)" } else { "Nợ xấu cao (>3%)" },
        "bk_rf_low_llr" => if en { "Weak NPL coverage (<50%)" } else { "Bao phủ nợ xấu thấp" },
        "bk_rf_high_ldr" => if en { "Tight liquidity (LDR)" } else { "LDR căng (thanh khoản)" },
        "bk_col_pillar" => if en { "Pillar" } else { "Trụ cột" },
        "bk_col_criterion" => if en { "Criterion" } else { "Tiêu chí" },
        "bk_col_value" => if en { "Actual" } else { "Thực tế" },
        "bk_col_target" => if en { "Target" } else { "Ngưỡng" },
        "bk_col_status" => if en { "Status" } else { "Đánh giá" },
        "col_prop" => if en { "Prop (B₫)" } else { "Tự doanh (tỷ)" },
        "signal_valuation" => if en { "Valuation" } else { "Định giá" },
        "vs_industry" => if en { "vs industry" } else { "so với ngành" },
        "signal_trend" => if en { "Trend" } else { "Xu hướng" },
        "signal_flow" => if en { "Money flow" } else { "Dòng tiền" },
        "above_ma50" => if en { "above MA50" } else { "trên MA50" },
        "below_ma50" => if en { "below MA50" } else { "dưới MA50" },
        "detail_pe" => if en { "P/E (industry)" } else { "P/E (ngành)" },
        "detail_pb" => if en { "P/B (industry)" } else { "P/B (ngành)" },
        "detail_eps" => "EPS",
        "detail_cap" => if en { "Market cap" } else { "Vốn hóa" },
        "detail_yield" => if en { "Dividend yield" } else { "Tỷ suất cổ tức" },
        "detail_52w" => if en { "52-week range" } else { "Vùng 52 tuần" },
        "detail_vol_avg" => if en { "Avg volume 10d" } else { "KL TB 10 phiên" },
        "detail_roe" => if en { "ROE (industry)" } else { "ROE (ngành)" },
        "div_history" => if en { "Dividend history" } else { "Lịch sử cổ tức" },
        "chart_title" => if en { "1-year OHLC (₫) · MA20 (cyan) · MA50 (yellow)" } else { "Biểu đồ nến 1 năm (₫) · MA20 (xanh lơ) · MA50 (vàng)" },
        "chart_volume" => if en { "Volume" } else { "Khối lượng" },
        "loading" => if en { "Loading…" } else { "Đang tải…" },
        "na" => "n/a",
        "portfolio_title" => if en { "Portfolio" } else { "Danh mục đầu tư" },
        "col_qty" => if en { "Qty" } else { "KL" },
        "col_avg" => if en { "Avg cost" } else { "Giá vốn" },
        "col_value" => if en { "Value" } else { "Giá trị" },
        "col_pnl" => if en { "P&L" } else { "Lãi/lỗ" },
        "total" => if en { "Total" } else { "Tổng" },
        "portfolio_empty" => if en { "Portfolio empty — press A to add a holding" } else { "Danh mục trống — nhấn A để thêm mã" },
        "market_title" => if en { "Market overview" } else { "Tổng quan thị trường" },
        "sec_indices" => if en { "Indices" } else { "Chỉ số" },
        "sec_movers" => if en { "Top movers (10)" } else { "Cổ phiếu biến động mạnh (top 10)" },
        "sec_industries" => if en { "Top industry moves (5)" } else { "Ngành biến động mạnh (top 5)" },
        "col_industry" => if en { "Industry" } else { "Ngành" },
        "col_index" => if en { "Index" } else { "Chỉ số" },
        "refresh_hint" => if en { "R: refresh · Enter: mover detail · N: news · Esc: back" } else { "R: làm mới · Enter: chi tiết mã · N: tin tức · Esc: về" },
        "mkt_news_title" => if en { "Market News (VnEconomy / TCCT)" } else { "Tin tức thị trường (VnEconomy / TCCT)" },
        "mkt_news_page" => if en { "Page" } else { "Trang" },
        "mkt_news_list" => if en { "Headlines" } else { "Danh sách tin" },
        "mkt_news_article" => if en { "Article" } else { "Nội dung bài viết" },
        "mkt_news_pick" => if en { "Press Enter on a headline to read the full article." } else { "Nhấn Enter vào một bản tin để đọc nội dung chi tiết." },
        "mkt_news_hint" => if en { "Enter: read · Tab: switch pane · j/k: scroll · n/p: page · R: refresh · Esc: back" } else { "Enter: đọc · Tab: đổi khung · j/k: cuộn · n/p: trang · R: làm mới · Esc: về" },
        "news_title" => if en { "News & posts" } else { "Tin tức & bài viết" },
        "col_time" => if en { "Time" } else { "Thời gian" },
        "col_author" => if en { "Source" } else { "Nguồn" },
        "col_headline" => if en { "Headline" } else { "Tiêu đề" },
        "disclaimer" => if en { "For reference only — not investment advice." } else { "Chỉ mang tính tham khảo — không phải lời khuyên đầu tư." },
        "industry_word" => if en { "industry" } else { "ngành" },
        _ => "",
    }
}

pub fn fmt_vnd(v: f64) -> String {
    fmt_num(v, 0)
}

pub fn fmt_signed_vnd(v: f64) -> String {
    if v > 0.0 {
        format!("+{}", fmt_num(v, 0))
    } else if v < 0.0 {
        format!("-{}", fmt_num(v.abs(), 0))
    } else {
        "0".to_string()
    }
}

pub fn fmt_num(v: f64, decimals: usize) -> String {
    let neg = v < 0.0;
    let abs = v.abs();
    let s = format!("{abs:.decimals$}");
    let (int_part, frac_part) = match s.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (s.as_str(), None),
    };
    let mut out = String::with_capacity(int_part.len() + int_part.len() / 3 + 8);
    if neg {
        out.push('-');
    }
    let bytes = int_part.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        if i > 0 && (bytes.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(b as char);
    }
    if let Some(f) = frac_part {
        out.push('.');
        out.push_str(f);
    }
    out
}

pub fn fmt_status(lang: &str, phase: &str, last_update: Option<&str>, last_date: Option<&str>) -> String {
    match (lang, phase) {
        ("en", "open") => format!("Market open · updated {}", last_update.unwrap_or("…")),
        (_, "open") => format!("Phiên đang mở · cập nhật {}", last_update.unwrap_or("…")),
        ("en", "lunch") => format!("Lunch break · data from session {}", last_date.unwrap_or("…")),
        (_, "lunch") => format!("Nghỉ trưa · dữ liệu phiên {}", last_date.unwrap_or("…")),
        ("en", _) => format!("Market closed · data from session {}", last_date.unwrap_or("…")),
        _ => format!("Thị trường đóng cửa · dữ liệu phiên {}", last_date.unwrap_or("…")),
    }
}

pub fn fmt_confirm_delete(lang: &str, symbol: &str) -> String {
    if lang == "en" {
        format!("Remove {symbol}?")
    } else {
        format!("Xoá {symbol}?")
    }
}

pub fn fmt_confirm_position_delete(lang: &str, symbol: &str, qty: f64, avg_cost: f64) -> String {
    let total = qty * avg_cost;
    if lang == "en" {
        format!(
            "Remove {symbol}? ({} sh @ {} ₫ = {} ₫)",
            fmt_vnd(qty),
            fmt_vnd(avg_cost),
            fmt_vnd(total)
        )
    } else {
        format!(
            "Xoá {symbol}? ({} cp @ {} ₫ = {} ₫)",
            fmt_vnd(qty),
            fmt_vnd(avg_cost),
            fmt_vnd(total)
        )
    }
}

pub fn fmt_div_row(lang: &str, year: i64, cash: Option<f64>, stock: Option<f64>) -> String {
    let cash_s = cash
        .map(|v| format!("{} ₫", fmt_vnd(v)))
        .unwrap_or_else(|| tr(lang, "na").to_string());
    let stock_s = stock
        .map(|v| {
            if (v - v.round()).abs() < 1e-6 {
                format!("{:.0}%", v)
            } else {
                format!("{v:.1}%")
            }
        })
        .unwrap_or_else(|| tr(lang, "na").to_string());
    if lang == "en" {
        format!("  {year}  cash {cash_s} · stock {stock_s}")
    } else {
        format!("  {year}  tiền {cash_s} · CP {stock_s}")
    }
}

pub fn fmt_alert_fired(lang: &str, symbol: &str, op: &str, price: f64, last: f64) -> String {
    if lang == "en" {
        format!("Price alert: {symbol} {op} {} — last {}₫", fmt_vnd(price), fmt_vnd(last))
    } else {
        format!("Cảnh báo giá: {symbol} {op} {} — giá hiện tại {}₫", fmt_vnd(price), fmt_vnd(last))
    }
}

pub fn fmt_streak(lang: &str, streak: i32) -> String {
    if streak > 0 {
        if lang == "en" {
            format!("net buy {streak} sessions")
        } else {
            format!("mua ròng {streak} phiên")
        }
    } else if streak < 0 {
        let n = -streak;
        if lang == "en" {
            format!("net sell {n} sessions")
        } else {
            format!("bán ròng {n} phiên")
        }
    } else {
        tr(lang, "na").to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fmt_num() {
        assert_eq!(fmt_vnd(45950.0), "45,950");
        assert_eq!(fmt_vnd(1_263_700.0), "1,263,700");
        assert_eq!(fmt_signed_vnd(395_000.0), "+395,000");
        assert_eq!(fmt_signed_vnd(-1200.0), "-1,200");
        assert_eq!(fmt_num(1567.26, 2), "1,567.26");
    }
}
