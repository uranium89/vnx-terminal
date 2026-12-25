"""Textual application entry point."""

from __future__ import annotations

import asyncio
import contextlib
import datetime as dt

from textual.app import App

from . import i18n
from .alerts import AlertEngine
from .config import Config, load_config
from .feed import PollingFeed
from .fireant import FireAntClient, Quote, TZ_VN
from .i18n import t
from .screens.watchlist import WatchlistScreen


class VnxApp(App):
    CSS = """
    #board { height: 1fr; }
    #banner { dock: top; height: auto; padding: 0 1; background: $warning-darken-2; }
    #status { dock: bottom; height: auto; padding: 0 1; background: $panel; }
    """

    BINDINGS = [("q", "quit", "Quit"), ("l", "toggle_language", "Language")]

    def __init__(
        self,
        config: Config,
        client: FireAntClient | None = None,
        feed: PollingFeed | None = None,
    ) -> None:
        super().__init__()
        self.config = config
        self.client = client or FireAntClient()
        self.feed = feed
        # shared state mutated by the feed, drained by screens on a timer
        self.quotes: dict[str, Quote] = {}
        self.failed: dict[str, bool] = {}
        self.phase: str = "closed"
        self.last_update: str | None = None  # HH:MM:SS of last refresh
        self.last_session_date: str | None = None
        self.net_error: bool = False
        self.alerts_engine = AlertEngine(config.alerts)
        self._feed_task: asyncio.Task | None = None

    def on_mount(self) -> None:
        i18n.set_lang(self.config.language)
        self.push_screen(WatchlistScreen(self))
        if self.feed is None:
            self.feed = PollingFeed(
                self.client,
                self.config.watchlist,
                on_quote=self._on_quote,
                on_error=self._on_error,
                on_phase=self._on_phase,
                interval=self.config.poll_interval,
            )
        self._feed_task = asyncio.create_task(self.feed.run())

    # ---- feed callbacks (same event loop, mutate state only) -------------

    def _on_quote(self, quote: Quote) -> None:
        self.net_error = False
        self.failed[quote.symbol] = False
        self.quotes[quote.symbol] = quote
        self.last_session_date = quote.date
        self.last_update = dt.datetime.now(TZ_VN).strftime("%H:%M:%S")
        for alert in self.alerts_engine.evaluate(quote):
            message = t("alert_fired", symbol=alert.symbol, op=alert.op, price=f"{alert.price:,.0f}", last=f"{quote.last:,.0f}")
            self.notify(message, severity="warning", timeout=10)
            self.bell()

    def _on_error(self, symbol: str, exc: Exception) -> None:
        self.failed[symbol] = True
        if all(self.failed.get(s) for s in self.config.watchlist):
            self.net_error = True

    def _on_phase(self, phase: str) -> None:
        self.phase = phase

    def action_toggle_language(self) -> None:
        self.config.language = "en" if self.config.language == "vi" else "vi"
        self.config.save()
        i18n.set_lang(self.config.language)
        for screen in self.screen_stack:
            refresh = getattr(screen, "_refresh_texts", None)
            if refresh:
                refresh()

    async def on_unmount(self) -> None:
        if self._feed_task:
            self._feed_task.cancel()
            with contextlib.suppress(asyncio.CancelledError):
                await self._feed_task
        with contextlib.suppress(Exception):
            await self.client.aclose()


def main() -> None:
    VnxApp(load_config()).run()


if __name__ == "__main__":
    main()
