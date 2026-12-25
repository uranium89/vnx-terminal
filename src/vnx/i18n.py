"""Bilingual string tables (vi default, en toggle)."""

from __future__ import annotations

STRINGS: dict[str, dict[str, str]] = {
    "vi": {
        "app_title": "vnx-terminal — Bảng giá VN",
        "col_symbol": "Mã",
        "col_last": "Giá cuối",
        "col_change": "+/-",
        "col_pct": "±%",
        "col_volume": "KL",
        "status_open": "Phiên đang mở · cập nhật {time}",
        "status_lunch": "Nghỉ trưa · dữ liệu phiên {date}",
        "status_closed": "Thị trường đóng cửa · dữ liệu phiên {date}",
        "offline": "Mất kết nối FireAnt · đang thử lại…",
        "hints": "Enter: chi tiết · M: thị trường · S: lọc · P: danh mục · L: ngôn ngữ · Q: thoát",
        "screener_title": "Bộ lọc cổ phiếu (watchlist + top biến động)",
        "screener_none": "Không mã nào khớp bộ lọc",
        "filter_pe": "P/E < ngành",
        "filter_pb": "P/B < ngành",
        "filter_ma50": "Trên MA50",
        "filter_streak": "KN mua ròng ≥3 phiên",
        "col_prop": "Tự doanh (tỷ)",
        "signal_valuation": "Định giá",
        "vs_industry": "so với ngành",
        "signal_trend": "Xu hướng",
        "signal_flow": "Dòng tiền",
        "above_ma50": "trên MA50",
        "below_ma50": "dưới MA50",
        "buy_streak": "mua ròng {n} phiên",
        "sell_streak": "bán ròng {n} phiên",
        "detail_pe": "P/E (ngành)",
        "detail_pb": "P/B (ngành)",
        "detail_eps": "EPS",
        "detail_cap": "Vốn hóa",
        "detail_div": "Cổ tức tiền {year}",
        "detail_yield": "Tỷ suất cổ tức",
        "detail_52w": "Vùng 52 tuần",
        "detail_vol_avg": "KL bình quân 10 ngày",
        "detail_roe": "ROE (ngành)",
        "chart_title": "Giá đóng cửa 1 năm (₫)",
        "chart_volume": "Khối lượng",
        "loading": "Đang tải…",
        "err_part": "Không tải được: {what}",
        "na": "n/a",
        "portfolio_title": "Danh mục đầu tư",
        "col_qty": "KL",
        "col_avg": "Giá vốn",
        "col_value": "Giá trị",
        "col_pnl": "Lãi/lỗ",
        "total": "Tổng",
        "portfolio_empty": "Danh mục trống — sửa ~/.config/vnx/portfolio.yaml (hướng dẫn trong file)",
        "market_title": "Tổng quan thị trường",
        "sec_indices": "Chỉ số",
        "sec_movers": "Cổ phiếu biến động mạnh (top 10)",
        "sec_industries": "Ngành biến động mạnh (top 5)",
        "col_industry": "Ngành",
        "col_index": "Chỉ số",
        "refresh_hint": "R: làm mới · Esc: quay lại",
        "alert_fired": "Cảnh báo giá: {symbol} {op} {price} — giá hiện tại {last}₫",
        "news_title": "Tin tức & bài viết",
        "col_time": "Thời gian",
        "col_author": "Nguồn",
        "col_headline": "Tiêu đề",
        "disclaimer": "Chỉ mang tính tham khảo — không phải lời khuyên đầu tư.",
    },
    "en": {
        "app_title": "vnx-terminal — VN price board",
        "col_symbol": "Symbol",
        "col_last": "Last",
        "col_change": "±",
        "col_pct": "±%",
        "col_volume": "Volume",
        "status_open": "Market open · updated {time}",
        "status_lunch": "Lunch break · data from session {date}",
        "status_closed": "Market closed · data from session {date}",
        "offline": "FireAnt unreachable · retrying…",
        "hints": "Enter: detail · M: market · S: screener · P: portfolio · L: language · Q: quit",
        "screener_title": "Screener (watchlist + top movers)",
        "screener_none": "No symbols match the filters",
        "filter_pe": "P/E < industry",
        "filter_pb": "P/B < industry",
        "filter_ma50": "Above MA50",
        "filter_streak": "Foreign buy ≥3",
        "col_prop": "Prop (B₫)",
        "signal_valuation": "Valuation",
        "vs_industry": "vs industry",
        "signal_trend": "Trend",
        "signal_flow": "Money flow",
        "above_ma50": "above MA50",
        "below_ma50": "below MA50",
        "buy_streak": "net buy {n} sessions",
        "sell_streak": "net sell {n} sessions",
        "detail_pe": "P/E (industry)",
        "detail_pb": "P/B (industry)",
        "detail_eps": "EPS",
        "detail_cap": "Market cap",
        "detail_div": "Cash dividend {year}",
        "detail_yield": "Dividend yield",
        "detail_52w": "52-week range",
        "detail_vol_avg": "Avg volume 10d",
        "detail_roe": "ROE (industry)",
        "chart_title": "1-year close (₫)",
        "chart_volume": "Volume",
        "loading": "Loading…",
        "err_part": "Failed to load: {what}",
        "na": "n/a",
        "portfolio_title": "Portfolio",
        "col_qty": "Qty",
        "col_avg": "Avg cost",
        "col_value": "Value",
        "col_pnl": "P&L",
        "total": "Total",
        "portfolio_empty": "Portfolio empty — edit ~/.config/vnx/portfolio.yaml (template inside)",
        "market_title": "Market overview",
        "sec_indices": "Indices",
        "sec_movers": "Top movers (10)",
        "sec_industries": "Top industry moves (5)",
        "col_industry": "Industry",
        "col_index": "Index",
        "refresh_hint": "R: refresh · Esc: back",
        "alert_fired": "Price alert: {symbol} {op} {price} — last {last}₫",
        "news_title": "News & posts",
        "col_time": "Time",
        "col_author": "Source",
        "col_headline": "Headline",
        "disclaimer": "For reference only — not investment advice.",
    },
}

_lang = "vi"


def set_lang(lang: str) -> None:
    global _lang
    _lang = lang if lang in STRINGS else "vi"


def current_lang() -> str:
    return _lang


def t(key: str, **kwargs) -> str:
    """Translate a key in the current language, falling back to vi, then the key itself."""
    text = STRINGS.get(_lang, {}).get(key) or STRINGS["vi"].get(key) or key
    if kwargs:
        try:
            text = text.format(**kwargs)
        except (KeyError, IndexError):
            pass
    return text
