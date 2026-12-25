"""Unit tests for VN market hours."""

import datetime as dt
from zoneinfo import ZoneInfo

from vnx.feed import market_phase

TZ = ZoneInfo("Asia/Ho_Chi_Minh")


def at(y, m, d, hh, mm):
    return dt.datetime(y, m, d, hh, mm, tzinfo=TZ)


def test_open_hours():
    assert market_phase(at(2026, 12, 21, 9, 0)) == "open"  # Monday open
    assert market_phase(at(2026, 12, 21, 10, 30)) == "open"
    assert market_phase(at(2026, 12, 21, 11, 29)) == "open"
    assert market_phase(at(2026, 12, 21, 13, 0)) == "open"
    assert market_phase(at(2026, 12, 21, 14, 59)) == "open"


def test_lunch_break():
    assert market_phase(at(2026, 12, 21, 11, 30)) == "lunch"
    assert market_phase(at(2026, 12, 21, 12, 0)) == "lunch"
    assert market_phase(at(2026, 12, 21, 12, 59)) == "lunch"


def test_closed_outside_hours_and_weekend():
    assert market_phase(at(2026, 12, 21, 8, 59)) == "closed"
    assert market_phase(at(2026, 12, 21, 15, 0)) == "closed"
    assert market_phase(at(2026, 12, 21, 3, 0)) == "closed"
    assert market_phase(at(2026, 12, 26, 10, 0)) == "closed"  # Saturday
    assert market_phase(at(2026, 12, 27, 10, 0)) == "closed"  # Sunday


def test_naive_and_foreign_tz_normalized():
    naive = dt.datetime(2026, 12, 21, 10, 0)  # treated as VN local
    assert market_phase(naive) == "open"
    utc_open = dt.datetime(2026, 12, 21, 2, 30, tzinfo=ZoneInfo("UTC"))  # 09:30 VN
    assert market_phase(utc_open) == "open"
