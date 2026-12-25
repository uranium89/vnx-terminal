"""Signal engine math on deterministic fixtures."""

import pytest

from vnx.signals import (
    SignalSnapshot,
    dist_from_52w_high,
    evaluate,
    foreign_net_streak,
    sma,
)


def test_sma():
    assert sma([1, 2, 3, 4], 2) == 3.5
    assert sma([10], 20) is None
    assert sma([], 1) is None
    assert sma([5, 5, 5], 3) == 5.0


def _rows(nets: list[float], closes: list[float], highs: list[float]):
    rows = []
    for i, net in enumerate(nets):
        buy = max(net, 0) + 1_000_000
        sell = max(-net, 0) + 1_000_000
        rows.append(
            {
                "close": closes[i],
                "high": highs[i],
                "foreign_buy_value": buy,
                "foreign_sell_value": sell,
                "prop_net": None,
            }
        )
    return rows


def test_foreign_streak_counts_trailing_days():
    rows = _rows([+5, +2, +1, -3, +4], [10] * 5, [10] * 5)  # ends on a buy day
    assert foreign_net_streak(rows) == 1
    rows = _rows([+5, +2, +1, +3, +4], [10] * 5, [10] * 5)
    assert foreign_net_streak(rows) == 5
    rows = _rows([-5, -2, +1], [10] * 3, [10] * 3)
    assert foreign_net_streak(rows) == 1
    rows = _rows([-5, -2, -1], [10] * 3, [10] * 3)
    assert foreign_net_streak(rows) == -3
    assert foreign_net_streak([]) == 0


def test_dist_from_52w_high():
    rows = _rows([0], [90.0], [100.0, 95.0])
    assert dist_from_52w_high(rows) == pytest.approx(-10.0)
    assert dist_from_52w_high([]) is None


def test_evaluate_relative_valuation_and_trend():
    indicators = {
        "P/E": {"value": 8.0, "industry_value": 10.0},
        "P/B": {"value": 2.4, "industry_value": 2.0},
    }
    closes = [100 - i for i in range(60)]  # falling: last 41, MA50 above
    rows = _rows([1] * 60, closes, [c + 5 for c in closes])
    snap = evaluate("FPT", indicators, rows)
    assert snap.pe_ratio == 0.8
    assert snap.pb_ratio == 1.2
    assert snap.last == 41.0
    assert snap.above_ma50 is False
    assert snap.foreign_streak == 60
    assert snap.dist_52w_pct == pytest.approx((41 / 105 - 1) * 100)


def test_evaluate_handles_missing_industry_values():
    snap = evaluate("XYZ", {"P/E": {"value": 8.0, "industry_value": 0}}, [])
    assert snap.pe_ratio is None
    assert snap.above_ma50 is None
    assert snap.last is None


def test_filter_predicates():
    from vnx.signals import FILTERS

    by_key = {k: fn for k, _, fn in FILTERS}
    cheap = SignalSnapshot(symbol="A", pe_ratio=0.9, pb_ratio=1.5, above_ma50=True, foreign_streak=3)
    assert by_key["pe"](cheap) is True
    assert by_key["pb"](cheap) is False
    assert by_key["ma50"](cheap) is True
    assert by_key["streak"](cheap) is True
    missing = SignalSnapshot(symbol="B", pe_ratio=None, above_ma50=None, foreign_streak=0)
    assert by_key["pe"](missing) is False
    assert by_key["ma50"](missing) is False
