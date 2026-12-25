"""Signal engine — pure functions, no I/O, no UI.

Verified API notes baked in:
- /symbols/all-financial-data and /symbols/dynamic-financial-data return `null`
  anonymously, so industry comparison comes from /symbols/{sym}/financial-indicators
  (each indicator carries its own `industryValue`).
- Foreign flows and proprietary trading come from historical-quotes rows
  (buyForeignValue/sellForeignValue, propTradingNetValue — VND, not thousands).
"""

from __future__ import annotations

from dataclasses import dataclass, field


def sma(values: list[float], n: int) -> float | None:
    """Simple moving average of the last n values; None when fewer than n."""
    if len(values) < n or n <= 0:
        return None
    return sum(values[-n:]) / n


def foreign_net_streak(rows: list[dict]) -> int:
    """Consecutive sessions of net foreign buying ending at the latest row.

    rows: oldest-first, each with foreign_buy_value/foreign_sell_value (VND).
    Positive = buy streak length, negative = sell streak length, 0 = no data.
    """
    streak = 0
    for row in reversed(rows):
        net = (row.get("foreign_buy_value") or 0) - (row.get("foreign_sell_value") or 0)
        if net > 0:
            if streak < 0:
                break
            streak += 1
        elif net < 0:
            if streak > 0:
                break
            streak -= 1
        else:
            break
    return streak


def dist_from_52w_high(rows: list[dict]) -> float | None:
    """% the latest close sits below the 52w intraday high (negative = below)."""
    if not rows:
        return None
    high = max((r.get("high") or 0) for r in rows)
    last = rows[-1].get("close")
    if not high or last is None:
        return None
    return (last / high - 1) * 100


def _relative(indicator: dict | None) -> float | None:
    """value / industryValue from a financial-indicators entry; None when absent."""
    if not indicator:
        return None
    v, iv = indicator.get("value"), indicator.get("industry_value")
    if not isinstance(v, (int, float)) or not isinstance(iv, (int, float)) or iv == 0:
        return None
    return v / iv


@dataclass
class SignalSnapshot:
    symbol: str
    pe_ratio: float | None = None       # P/E ÷ industry P/E (<1 = cheaper than industry)
    pb_ratio: float | None = None       # P/B ÷ industry P/B
    last: float | None = None
    ma20: float | None = None
    ma50: float | None = None
    above_ma50: bool | None = None
    dist_52w_pct: float | None = None   # % below 52w high
    foreign_streak: int = 0             # + buy streak, − sell streak (sessions)
    prop_net: float | None = None       # latest session proprietary net (VND)
    notes: list[str] = field(default_factory=list)


def evaluate(symbol: str, indicators: dict[str, dict], rows: list[dict]) -> SignalSnapshot:
    """Build a snapshot from financial-indicators + historical rows (both converted)."""
    snap = SignalSnapshot(symbol=symbol)
    snap.pe_ratio = _relative(indicators.get("P/E"))
    snap.pb_ratio = _relative(indicators.get("P/B"))
    pe = indicators.get("P/E", {})
    snap.notes = []
    if rows:
        snap.last = rows[-1].get("close")
        snap.ma20 = sma([r["close"] for r in rows], 20)
        snap.ma50 = sma([r["close"] for r in rows], 50)
        if snap.ma50 is not None and snap.last is not None:
            snap.above_ma50 = snap.last > snap.ma50
        snap.dist_52w_pct = dist_from_52w_high(rows)
        snap.foreign_streak = foreign_net_streak(rows)
        for row in reversed(rows):
            prop = row.get("prop_net")
            if prop is not None:
                snap.prop_net = prop
                break
    return snap


# Screener predicates: (key, i18n label key, predicate)
def _f_pe_below_ind(s: SignalSnapshot) -> bool:
    return s.pe_ratio is not None and s.pe_ratio < 1


def _f_pb_below_ind(s: SignalSnapshot) -> bool:
    return s.pb_ratio is not None and s.pb_ratio < 1


def _f_above_ma50(s: SignalSnapshot) -> bool:
    return s.above_ma50 is True


def _f_foreign_streak(s: SignalSnapshot) -> bool:
    return s.foreign_streak >= 3


FILTERS: list[tuple[str, str, object]] = [
    ("pe", "filter_pe", _f_pe_below_ind),
    ("pb", "filter_pb", _f_pb_below_ind),
    ("ma50", "filter_ma50", _f_above_ma50),
    ("streak", "filter_streak", _f_foreign_streak),
]
