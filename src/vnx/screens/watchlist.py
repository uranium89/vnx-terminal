"""Watchlist screen — price board fed by LiveFeed updates."""

from __future__ import annotations

from rich.text import Text
from textual.app import ComposeResult
from textual.containers import Vertical
from textual.screen import Screen
from textual.widgets import DataTable, Static

from ..config import load_portfolio
from ..fireant import Quote
from ..i18n import t


def fmt_vnd(v: float) -> str:
    return f"{v:,.0f}"


class WatchlistScreen(Screen):
    BINDINGS = [
        ("enter", "open_detail", "Detail"),
        ("m", "open_market", "Market"),
        ("p", "open_portfolio", "Portfolio"),
        ("s", "open_screener", "Screener"),
    ]

    def __init__(self, app_state) -> None:  # VnxApp
        super().__init__()
        self.state = app_state

    def compose(self) -> ComposeResult:
        with Vertical():
            yield Static("", id="banner")
            yield DataTable(id="board", cursor_type="row", zebra_stripes=True)
            yield Static("", id="status")

    def on_screen_resume(self) -> None:
        self._build_table()
        self._refresh_texts()
        self.set_interval(0.5, self._drain)

    def _build_table(self) -> None:
        table = self.query_one("#board", DataTable)
        table.clear(columns=True)
        table.add_column(t("col_symbol"), key="sym")
        table.add_column(t("col_last"), key="last")
        table.add_column(t("col_change"), key="chg")
        table.add_column(t("col_pct"), key="pct")
        table.add_column(t("col_volume"), key="vol")
        for sym in self.state.config.watchlist:
            table.add_row(sym, "…", "", "", "", key=sym)

    def _refresh_texts(self) -> None:
        self.app.title = t("app_title")
        table = self.query_one("#board", DataTable)
        for key, name in (("sym", "col_symbol"), ("last", "col_last"), ("chg", "col_change"), ("pct", "col_pct"), ("vol", "col_volume")):
            if key in table.columns:
                table.columns[key].label = t(name)
        self._drain()

    def _drain(self) -> None:
        """Pull app-level state into the table + status line (runs on a timer)."""
        state = self.state
        table = self.query_one("#board", DataTable)
        banner = self.query_one("#banner", Static)
        status = self.query_one("#status", Static)

        if state.net_error:
            banner.update(Text(t("offline"), style="bold"))
            banner.display = True
        else:
            banner.display = False

        for sym in state.config.watchlist:
            q: Quote | None = state.quotes.get(sym)
            if q is None:
                if state.failed.get(sym):
                    self._set_row(table, sym, t("na"), "", "", "")
                continue
            color = "green" if q.change > 0 else "red" if q.change < 0 else "white"
            self._set_row(
                table,
                sym,
                fmt_vnd(q.last),
                Text(f"{q.change:+,.0f}", style=color),
                Text(f"{q.pct:+.2f}%", style=color),
                fmt_vnd(q.volume),
            )

        if state.net_error:
            status_text = t("offline")
        elif state.phase == "open":
            status_text = t("status_open", time=state.last_update or "…")
        elif state.phase == "lunch":
            status_text = t("status_lunch", date=state.last_session_date or "…")
        else:
            status_text = t("status_closed", date=state.last_session_date or "…")
        self.status_text = f"{status_text}  ·  {t('hints')}  ·  {t('disclaimer')}"
        status.update(self.status_text)

    @staticmethod
    def _set_row(table: DataTable, sym: str, last, chg, pct, vol) -> None:
        try:
            table.update_cell(sym, "last", last, update_width=True)
            table.update_cell(sym, "chg", chg, update_width=True)
            table.update_cell(sym, "pct", pct, update_width=True)
            table.update_cell(sym, "vol", vol, update_width=True)
        except KeyError:
            pass

    def action_open_market(self) -> None:
        from .market import MarketScreen

        self.app.push_screen(MarketScreen(self.state))

    def action_open_portfolio(self) -> None:
        from .portfolio import PortfolioScreen

        self.app.push_screen(PortfolioScreen(self.state, load_portfolio()))

    def action_open_screener(self) -> None:
        from .screener import ScreenerScreen

        self.app.push_screen(ScreenerScreen(self.state))

    def action_open_detail(self) -> None:
        table = self.query_one("#board", DataTable)
        row_key = table.coordinate_to_cell_key(table.cursor_coordinate).row_key
        if row_key and row_key.value:
            # imported lazily: the detail screen lands in its own issue
            from .detail import DetailScreen

            self.app.push_screen(DetailScreen(self.state, row_key.value))

    def on_data_table_row_selected(self, event: DataTable.RowSelected) -> None:
        """Enter pressed on the table (DataTable consumes the key)."""
        if event.row_key and event.row_key.value:
            from .detail import DetailScreen

            self.app.push_screen(DetailScreen(self.state, event.row_key.value))
