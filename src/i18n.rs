pub fn tr(lang: &str, key: &str) -> &'static str {
    let en = lang == "en";
    match key {
        "app_title" => if en { "vnx-terminal — VN price board" } else { "vnx-terminal — Bảng giá VN" },
        "watch_order" => if en { "Watchlist order" } else { "Thứ tự gốc" },
        "gainers" => if en { "% high to low" } else { "% giảm dần" },
        "losers" => if en { "% low to high" } else { "% tăng dần" },
        "stale" => if en { "stale" } else { "giá cũ" },
        "watchlist_form" => if en { "Symbol | Enter save · Esc cancel" } else { "Mã cổ phiếu | Enter lưu · Esc huỷ" },
        "invalid_symbol" => if en { "Enter a valid alphanumeric symbol" } else { "Nhập mã hợp lệ (chữ/số)" },
        "duplicate_symbol" => if en { "Already in watchlist." } else { "Đã có mã này trong watchlist." },
        "watchlist_min_one" => if en { "Keep at least one symbol in watchlist." } else { "Cần giữ ít nhất 1 mã trong watchlist." },
        "position_form" => if en { "Symbol · Qty · Cost (₫/sh) | Tab next · Enter save" } else { "Mã · Số lượng · Giá vốn (₫/cp) | Tab chuyển · Enter lưu" },
        "invalid_position" => if en { "Enter a symbol and two positive numbers" } else { "Nhập mã và hai số dương" },
        "duplicate_position" => if en { "Already held. Press E to edit." } else { "Đã có mã này. Nhấn E để sửa." },
        "position_keys" => if en { "A add · E edit · D delete · R refresh · T range · Enter detail · Esc back" } else { "A thêm · E sửa · D xoá · R cập nhật · T kỳ hạn · Enter chi tiết · Esc về" },
        "preview" => if en { "Close (₫)" } else { "Giá đóng cửa (₫)" },
        "pf_pnl_chart" => if en { "Portfolio P&L" } else { "Lãi/lỗ danh mục" },
        "detail_keys" => if en { "F financials · R refresh · Esc back" } else { "F báo cáo tài chính · R tải lại · Esc về" },
        "report_keys" => if en { "Financials · VND bn | Q quarterly · Y annual · Esc back" } else { "BCTC · tỷ ₫ | Q quý · Y năm · Esc về" },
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
        "hints" => if en { "Enter: detail · A/E/D: edit · G: sort · M: market · S: screener · P: portfolio · L: VI/EN · Q: quit" } else { "Enter: chi tiết · A/E/D: sửa · G: xếp · M: thị trường · S: lọc · P: danh mục · L: VI/EN · Q: thoát" },
        "screener_title" => if en { "Screener (watchlist + top movers)" } else { "Bộ lọc cổ phiếu (watchlist + top biến động)" },
        "screener_none" => if en { "No symbols match the filters" } else { "Không mã nào khớp bộ lọc" },
        "screener_hint" => if en { "1-4: toggle filter · R: refresh · Enter: detail · Esc: back" } else { "1-4: bật/tắt lọc · R: làm mới · Enter: chi tiết · Esc: về" },
        "filter_pe" => if en { "P/E < industry" } else { "P/E < ngành" },
        "filter_pb" => if en { "P/B < industry" } else { "P/B < ngành" },
        "filter_ma50" => if en { "Above MA50" } else { "Trên MA50" },
        "filter_streak" => if en { "Foreign buy ≥3" } else { "KN mua ròng ≥3 phiên" },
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
        "refresh_hint" => if en { "R: refresh · Enter: detail · Esc: back" } else { "R: làm mới · Enter: chi tiết · Esc: về" },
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
        format!("Remove {symbol}?  Y yes · Esc cancel")
    } else {
        format!("Xoá {symbol}?  Y đồng ý · Esc huỷ")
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
