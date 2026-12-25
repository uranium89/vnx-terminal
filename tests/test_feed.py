"""PollingFeed behavior: quotes dispatch, per-symbol errors isolated."""

import asyncio

from vnx.feed import PollingFeed
from vnx.fireant import Quote


class FlakyClient:
    def __init__(self, fail_for=()):
        self.fail_for = set(fail_for)
        self.called = []

    async def get_last_quote(self, symbol):
        self.called.append(symbol)
        if symbol in self.fail_for:
            raise ConnectionError("boom")
        return Quote(symbol, "2026-12-25", 10000.0, 100.0, 1.0, 1000.0)


async def test_fetch_all_dispatches_quotes_and_isolates_errors():
    quotes, errors = {}, {}
    client = FlakyClient(fail_for={"VCB"})
    feed = PollingFeed(
        client, ["FPT", "VCB"],
        on_quote=lambda q: quotes.__setitem__(q.symbol, q),
        on_error=lambda s, e: errors.__setitem__(s, e),
        on_phase=lambda p: None,
    )
    await feed._fetch_all()
    assert set(quotes) == {"FPT"}
    assert set(errors) == {"VCB"}
    assert client.called == ["FPT", "VCB"]


async def test_run_paints_once_when_closed(monkeypatch):
    import vnx.feed as feed_mod

    monkeypatch.setattr(feed_mod, "market_phase", lambda now=None: "closed")
    calls = {"n": 0}

    class OnceClient(FlakyClient):
        async def get_last_quote(self, symbol):
            calls["n"] += 1
            return await super().get_last_quote(symbol)

    phases = []
    feed = PollingFeed(OnceClient(), ["FPT"], on_quote=lambda q: None,
                       on_error=lambda s, e: None, on_phase=phases.append)
    task = asyncio.create_task(feed.run())
    await asyncio.sleep(0.3)  # closed phase -> single snapshot then idle
    task.cancel()
    try:
        await task
    except asyncio.CancelledError:
        pass
    assert phases == ["closed"]
    assert calls["n"] == 1  # no hammering outside market hours


async def test_run_refreshes_at_interval_when_open(monkeypatch):
    import vnx.feed as feed_mod

    monkeypatch.setattr(feed_mod, "market_phase", lambda now=None: "open")
    calls = {"n": 0}

    class CountingClient(FlakyClient):
        async def get_last_quote(self, symbol):
            calls["n"] += 1
            return await super().get_last_quote(symbol)

    feed = PollingFeed(CountingClient(), ["FPT"], on_quote=lambda q: None,
                       on_error=lambda s, e: None, on_phase=lambda p: None,
                       interval=0.05, stagger=0.0)
    task = asyncio.create_task(feed.run())
    await asyncio.sleep(0.3)
    task.cancel()
    try:
        await task
    except asyncio.CancelledError:
        pass
    assert calls["n"] >= 3  # keeps polling while market is open
