"""FireAnt REST client (restv2.fireant.vn).

Verified API facts baked in here (see AGENTS.md):
- Plain HTTP clients get 404 from the swagger host — a browser User-Agent is required.
- POST /authentication/anonymous-login (empty body) -> JWT ~7 days, no refresh token;
  we re-login silently on 401.
- Quote rows carry `unit` (1000): price fields are in thousands of VND while volume and
  value fields are in base units. Conversion happens once, here, at the client boundary.
- There is no intraday endpoint; the latest daily row (which includes today during a
  session) is the best REST source for a live-ish price board.
"""

from __future__ import annotations

import asyncio
import datetime as dt
import html as html_mod
from dataclasses import dataclass
from zoneinfo import ZoneInfo

import httpx

BASE_URL = "https://restv2.fireant.vn"
USER_AGENT = (
    "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 "
    "(KHTML, like Gecko) Chrome/126.0 Safari/537.36"
)
TZ_VN = ZoneInfo("Asia/Ho_Chi_Minh")

_PRICE_FIELDS = ("priceOpen", "priceHigh", "priceLow", "priceAverage", "priceClose", "priceBasic")


class FireAntError(RuntimeError):
    """Raised when FireAnt returns a non-recoverable error."""


@dataclass
class Quote:
    symbol: str
    date: str  # ISO date of the session the row belongs to
    last: float  # VND
    change: float  # VND vs reference (priceBasic)
    pct: float  # percent vs reference
    volume: float  # shares


def today_vn() -> dt.date:
    return dt.datetime.now(TZ_VN).date()


def _convert_quote(row: dict) -> dict:
    """Normalize one historical-quotes row to base VND units."""
    unit = float(row.get("unit") or 1000)
    out = {
        "symbol": row.get("symbol"),
        "date": str(row.get("date", ""))[:10],
        "volume": float(row.get("totalVolume") or 0),
        "foreign_buy_value": float(row.get("buyForeignValue") or 0),
        "foreign_sell_value": float(row.get("sellForeignValue") or 0),
        "adj_ratio": float(row.get("adjRatio") or 1),
        "prop_net": (float(row["propTradingNetValue"]) if row.get("propTradingNetValue") is not None else None),
    }
    for f in _PRICE_FIELDS:
        out[f.removeprefix("price").lower()] = float(row.get(f) or 0) * unit
    return out


def quote_from_row(row: dict) -> Quote:
    basic = row["basic"]
    change = row["close"] - basic
    pct = (change / basic * 100) if basic else 0.0
    return Quote(
        symbol=row["symbol"],
        date=row["date"],
        last=row["close"],
        change=change,
        pct=pct,
        volume=row["volume"],
    )


class FireAntClient:
    def __init__(self, base_url: str = BASE_URL, timeout: float = 10.0) -> None:
        self._http = httpx.AsyncClient(
            base_url=base_url,
            timeout=timeout,
            headers={"User-Agent": USER_AGENT, "Accept": "application/json"},
        )
        self._token: str | None = None

    async def aclose(self) -> None:
        await self._http.aclose()

    # ---- auth ------------------------------------------------------------

    async def _login(self) -> None:
        resp = await self._http.post("/authentication/anonymous-login", json={})
        if resp.status_code != 200:
            raise FireAntError(f"anonymous login failed: HTTP {resp.status_code}")
        token = resp.json().get("accessToken")
        if not token:
            raise FireAntError("anonymous login returned no accessToken")
        self._token = token

    async def _get(self, path: str, params: dict | None = None) -> dict | list:
        if self._token is None:
            await self._login()
        resp = await self._http.get(
            path, params=params, headers={"Authorization": f"Bearer {self._token}"}
        )
        if resp.status_code == 401:  # token expired (~7d) -> silent re-login, retry once
            await self._login()
            resp = await self._http.get(
                path, params=params, headers={"Authorization": f"Bearer {self._token}"}
            )
        if resp.status_code != 200:
            raise FireAntError(f"GET {path} -> HTTP {resp.status_code}")
        return resp.json()

    # ---- endpoints -------------------------------------------------------

    async def get_symbol(self, symbol: str) -> dict:
        return await self._get(f"/symbols/{symbol.upper()}")

    async def get_history_rows(self, symbol: str, days: int = 365) -> list[dict]:
        """Converted daily rows, oldest first, covering the last `days` days.

        The endpoint returns at most 20 rows per call (verified live), so we
        walk backwards in ~28-calendar-day windows and stitch the result.
        """
        end = today_vn()
        start = end - dt.timedelta(days=days)
        window = dt.timedelta(days=27)  # inclusive span of 28 days = max 20 weekdays, under the cap
        cursor_end = end
        merged: dict[str, dict] = {}
        while cursor_end >= start:
            cursor_start = max(start, cursor_end - window)
            data = await self._get(
                f"/symbols/{symbol.upper()}/historical-quotes",
                params={"startDate": cursor_start.isoformat(), "endDate": cursor_end.isoformat()},
            )
            for row in data if isinstance(data, list) else []:
                converted = _convert_quote(row)
                merged[converted["date"]] = converted
            cursor_end = cursor_start - dt.timedelta(days=1)
            await asyncio.sleep(0.05)  # be polite across the 1y chart's ~13 calls
        return [merged[date] for date in sorted(merged)]

    async def get_last_quote(self, symbol: str) -> Quote:
        """Most recent session row (today's while the market runs)."""
        rows = await self.get_history_rows(symbol, days=7)
        if not rows:
            raise FireAntError(f"no quote rows for {symbol}")
        return quote_from_row(rows[-1])

    async def get_fundamental(self, symbol: str) -> dict:
        data = await self._get(f"/symbols/{symbol.upper()}/fundamental")
        unit = 1000.0
        for f in ("low52Week", "high52Week"):  # these two come in thousands of VND
            if isinstance(data.get(f), (int, float)):
                data[f] = data[f] * unit
        return data

    async def get_indicators(self, symbol: str) -> dict[str, dict]:
        """shortName -> {value, industry_value, name} (P/E, P/B, EPS, ROE, ...)."""
        data = await self._get(f"/symbols/{symbol.upper()}/financial-indicators")
        out: dict[str, dict] = {}
        if isinstance(data, list):
            for item in data:
                sn = item.get("shortName")
                if sn:
                    out[sn] = {
                        "value": item.get("value"),
                        "industry_value": item.get("industryValue"),
                        "name": item.get("name"),
                    }
        return out

    async def get_dividends(self, symbol: str) -> list[dict]:
        data = await self._get(f"/symbols/{symbol.upper()}/dividends")
        return data if isinstance(data, list) else []

    async def get_movers(self) -> list[str]:
        """Top movers as symbol strings. NOTE: the documented params (exchange,
        type, topType) all return [] — only the bare call works (verified live)."""
        data = await self._get("/symbols/movers")
        return data if isinstance(data, list) else []

    async def get_icb_industries(self) -> list[dict]:
        """All ICB industry index snapshots, normalized with change vs prev."""
        data = await self._get("/icb/latest-index")
        out = []
        for item in data if isinstance(data, list) else []:
            vals = item.get("indexValues") or {}
            close, prev = vals.get("IndexClose"), vals.get("IndexPrev")
            if not isinstance(close, (int, float)) or not isinstance(prev, (int, float)) or not prev:
                continue
            out.append(
                {
                    "code": vals.get("ICBCode") or item.get("industryCode"),
                    "name": html_mod.unescape(vals.get("ICBName") or ""),
                    "index": close,
                    "change_pct": (close - prev) / prev * 100,
                }
            )
        return out

    async def get_posts(self, symbol: str, limit: int = 20) -> list[dict]:
        """Recent posts/news for a symbol, newest first, normalized."""
        data = await self._get(f"/symbols/{symbol.upper()}/posts")
        if not isinstance(data, list):
            return []
        out = []
        for item in data:
            title = html_mod.unescape(item.get("title") or item.get("linkTitle") or "")
            content = html_mod.unescape(item.get("content") or item.get("originalContent") or "")
            out.append(
                {
                    "id": item.get("postID"),
                    "author": html_mod.unescape((item.get("user") or {}).get("name") or "FireAnt"),
                    "title": title or content,
                    "date": str(item.get("date") or "")[:16].replace("T", " "),
                }
            )
            if len(out) >= limit:
                break
        return out
