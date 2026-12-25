"""Price-unit conversion tests (API returns prices in thousands of VND)."""

from vnx.fireant import _convert_quote, quote_from_row

ROW = {
    "date": "2026-12-25T00:00:00",
    "symbol": "FPT",
    "priceHigh": 46.5,
    "priceLow": 45.7,
    "priceOpen": 45.7,
    "priceAverage": 46.034,
    "priceClose": 45.95,
    "priceBasic": 45.5,
    "totalVolume": 1263700.0,
    "buyForeignValue": 21715240304.0,
    "sellForeignValue": 1882797694.0,
    "adjRatio": 1.0,
    "unit": 1000.0,
}


def test_quote_conversion_to_vnd():
    row = _convert_quote(ROW)
    assert row["close"] == 45950.0
    assert row["basic"] == 45500.0
    assert row["volume"] == 1_263_700.0  # volume NOT multiplied
    assert row["foreign_buy_value"] == 21715240304.0  # values NOT multiplied
    q = quote_from_row(row)
    assert q.last == 45950.0
    assert q.change == 450.0
    assert q.pct == 450 / 45500 * 100


def test_quote_change_zero_reference():
    row = _convert_quote(ROW)
    row["basic"] = 0.0
    assert quote_from_row(row).pct == 0.0


def test_missing_unit_defaults_to_1000():
    row = _convert_quote({**ROW, "unit": None})
    assert row["close"] == 45950.0
