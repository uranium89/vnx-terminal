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


def test_prop_net_passthrough_with_none():
    row = _convert_quote({**ROW, "propTradingNetValue": 9227605000.0})
    assert row["prop_net"] == 9_227_605_000.0
    row = _convert_quote({**ROW})
    assert row["prop_net"] is None


def test_missing_unit_defaults_to_1000():
    row = _convert_quote({**ROW, "unit": None})
    assert row["close"] == 45950.0


async def test_history_pagination_stitches_windows():
    """Endpoint caps at 20 rows/call — client must walk windows and dedupe."""
    from datetime import date, timedelta

    from vnx.fireant import FireAntClient

    client = FireAntClient()
    calls = []

    async def fake_get(path, params=None):
        calls.append(params)
        start = date.fromisoformat(params["startDate"])
        end = date.fromisoformat(params["endDate"])
        rows = []
        d = end
        while d >= start and len(rows) < 20:
            if d.weekday() < 5:
                rows.append({"date": f"{d.isoformat()}T00:00:00", "symbol": "FPT",
                             "priceClose": 10.0, "unit": 1000.0})
            d -= timedelta(days=1)
        return rows

    client._get = fake_get
    rows = await client.get_history_rows("FPT", days=70)
    await client.aclose()
    dates = [r["date"] for r in rows]
    assert len(calls) == 3  # 70 days → 3 windows (28/28/14)
    assert dates == sorted(dates)
    assert len(dates) == len(set(dates))
    # every weekday in the covered range must be present exactly once
    start = date.today() - timedelta(days=70)
    expected = sum(1 for i in range(71) if (start + timedelta(days=i)).weekday() < 5)
    assert len(dates) == expected
