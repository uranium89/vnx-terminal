"""Shared test doubles: offline-safe FireAnt client + minimal feeds."""

import pytest

from vnx.config import Config
from vnx.fireant import Quote


INDEX_QUOTES = {
    "VNINDEX": (1567.26, 1571.11),
    "VN30": (1685.4, 1690.0),
    "HNXINDEX": (268.5, 267.9),
}


class FakeClient:
    """Deterministic in-memory client — no network."""

    async def get_last_quote(self, symbol):
        if symbol in INDEX_QUOTES:
            last, basic = INDEX_QUOTES[symbol]
            return Quote(symbol, "2026-12-25", last, last - basic, (last - basic) / basic * 100, 164_872_963.0)
        return Quote(symbol, "2026-12-25", 45950.0, 450.0, 0.99, 1_263_700.0)

    async def get_symbol(self, symbol):
        return {"symbol": symbol, "name": "CTCP FPT", "exchange": "HSX", "type": "stock"}

    async def get_fundamental(self, symbol):
        return {
            "marketCap": 86_932_044_572_800.0,
            "eps": 5451.89,
            "low52Week": 43060.11,
            "high52Week": 95285.08,
            "dividendYield": 0.0449,
            "avgVolume10d": 7_611_740.0,
        }

    async def get_indicators(self, symbol):
        if symbol == "FPT":  # cheaper than industry on both multiples
            return {
                "P/E": {"value": 8.0, "industry_value": 10.0, "name": "P/E"},
                "P/B": {"value": 1.8, "industry_value": 2.0, "name": "P/B"},
                "ROE": {"value": 23.67, "industry_value": 20.59, "name": "ROE"},
                "EPS": {"value": 5451.89, "industry_value": 5164.0, "name": "EPS"},
            }
        return {
            "P/E": {"value": 12.0, "industry_value": 10.0, "name": "P/E"},
            "P/B": {"value": 2.6, "industry_value": 2.0, "name": "P/B"},
        }

    async def get_dividends(self, symbol):
        return [{"year": 2025, "cashDividend": 2000.0, "stockDividend": 15.0}]

    async def get_history_rows(self, symbol, days=365):
        # 60 sessions: FPT falls (below MA50, 5-day foreign buy streak),
        # everything else rises (above MA50, no streak)
        rows = []
        for i in range(60):
            if symbol == "FPT":
                close = 47_000.0 - i * 20
                foreign = 2_000_000.0 if i >= 55 else 0.0
            else:
                close = 40_000.0 + i * 30
                foreign = 0.0
            rows.append(
                {
                    "symbol": symbol,
                    "date": f"2026-{10 + i // 30:02d}-{1 + i % 30:02d}",
                    "open": close + 50,
                    "close": close,
                    "high": close + 150,
                    "low": close - 150,
                    "volume": 1_263_700.0,
                    "foreign_buy_value": foreign,
                    "foreign_sell_value": 1_000_000.0 if foreign == 0 else 0.0,
                    "prop_net": 5_000_000_000.0 if symbol == "FPT" else None,
                }
            )
        return rows

    async def get_posts(self, symbol, limit=20):
        return [
            {"id": 2, "author": "CafeF", "title": "FPT đề xuất cổ tức tiền 2.000đ/cp", "date": "2026-12-25 09:15"},
            {"id": 1, "author": "Nhà đầu tư A", "title": "FPT_test nhận thầu dự án AI", "date": "2026-12-24 17:40"},
        ]

    async def get_movers(self):
        return ["VIC", "GAS", "SSI", "HPG", "MWG", "VCB", "TCB", "MBS", "SHB", "PDR"]

    async def get_icb_industries(self):
        return [
            {"code": "10", "name": "Công nghệ", "index": 121.29, "change_pct": -0.07},
            {"code": "20", "name": "Ngân hàng", "index": 312.45, "change_pct": 0.85},
            {"code": "35", "name": "Thép", "index": 98.1, "change_pct": -1.2},
        ]

    async def aclose(self):
        pass


class OfflineClient(FakeClient):
    async def get_last_quote(self, symbol):
        raise ConnectionError("network down")


class StaticFeed:
    """Pushes one quote per watchlist symbol, then a phase, then idles."""

    def __init__(self, app):
        self.app = app

    async def run(self):
        for sym in self.app.config.watchlist:
            self.app._on_quote(Quote(sym, "2026-12-25", 45950.0, 450.0, 0.99, 1_263_700.0))
        self.app._on_phase("closed")

    async def stop(self):
        pass


class ErrorFeed(StaticFeed):
    async def run(self):
        for sym in self.app.config.watchlist:
            self.app._on_error(sym, ConnectionError("network down"))
        self.app._on_phase("closed")


@pytest.fixture
def config():
    return Config(watchlist=["FPT", "VCB"])
