"""VN market hours + LiveFeed abstraction.

The REST API has no intraday endpoint, so PollingFeed re-reads each symbol's latest
daily row (which FireAnt updates live during a session). The LiveFeed interface exists
so a socket implementation (quote.fireant.vn, protocol TBD) can replace polling
without touching the UI.
"""

from __future__ import annotations

import asyncio
import datetime as dt
from typing import Awaitable, Callable
from zoneinfo import ZoneInfo

from .fireant import Quote, TZ_VN

OPEN = dt.time(9, 0)
LUNCH_START = dt.time(11, 30)
LUNCH_END = dt.time(13, 0)
CLOSE = dt.time(15, 0)


def market_phase(now: dt.datetime | None = None) -> str:
    """'open' | 'lunch' | 'closed' for the Vietnamese market (HOSE/HNX Mon-Fri).

    Naive datetimes are interpreted as Vietnam local time.
    """
    if now is None:
        now = dt.datetime.now(TZ_VN)
    elif now.tzinfo is None:
        now = now.replace(tzinfo=TZ_VN)
    else:
        now = now.astimezone(TZ_VN)
    if now.weekday() >= 5:
        return "closed"
    t = now.time()
    if t < OPEN or t >= CLOSE:
        return "closed"
    if LUNCH_START <= t < LUNCH_END:
        return "lunch"
    return "open"


class PollingFeed:
    """Polls per-symbol latest quotes; full refresh at `interval` while open.

    Outside open hours it paints once per day (or on phase transitions) and idles,
    so the board shows last-session data without hammering the API.
    """

    def __init__(
        self,
        client,
        symbols: list[str],
        on_quote: Callable[[Quote], None],
        on_error: Callable[[str, Exception], None],
        on_phase: Callable[[str], None],
        interval: float = 10.0,
        closed_interval: float = 60.0,
        stagger: float = 0.15,
    ) -> None:
        self.client = client
        self.symbols = [s.upper() for s in symbols]
        self.on_quote = on_quote
        self.on_error = on_error
        self.on_phase = on_phase
        self.interval = interval
        self.closed_interval = closed_interval
        self.stagger = stagger
        self._task: asyncio.Task | None = None
        self._last_phase: str | None = None
        self._snapshot_day: str | None = None

    def start(self) -> None:
        self._task = asyncio.create_task(self.run())

    async def stop(self) -> None:
        if self._task:
            self._task.cancel()
            try:
                await self._task
            except asyncio.CancelledError:
                pass
            self._task = None

    async def _fetch_all(self) -> None:
        for sym in self.symbols:
            try:
                quote = await self.client.get_last_quote(sym)
            except Exception as exc:  # network/API errors must never kill the loop
                self.on_error(sym, exc)
            else:
                self.on_quote(quote)
            if self.stagger:
                await asyncio.sleep(self.stagger)  # stagger requests

    async def run(self) -> None:
        try:
            while True:
                phase = market_phase()
                if phase != self._last_phase:
                    self.on_phase(phase)
                    self._last_phase = phase
                if phase == "open":
                    await self._fetch_all()
                    await asyncio.sleep(self.interval)
                else:
                    today = dt.datetime.now(TZ_VN).date().isoformat()
                    if self._snapshot_day != today:
                        await self._fetch_all()
                        self._snapshot_day = today
                    await asyncio.sleep(self.closed_interval)
        except asyncio.CancelledError:
            raise
