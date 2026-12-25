"""Portfolio screen: manual holdings (portfolio.yaml) with live P&L."""

from __future__ import annotations

from rich.text import Text
from textual import work
from textual.app import ComposeResult
from textual.containers import Vertical
from textual.screen import Screen
from textual.widgets import DataTable, Static

from ..config import Holding
from ..i18n import t
from .watchlist import fmt_vnd


class PortfolioScreen(Screen):
    BINDINGS = [("escape", "app.pop_screen", "Back")]

    def __init__(self, app_state, holdings: list[Holding]) -> None:
        super().__init__()
        self.state = app_state
        self.holdings = holdings
        self.loaded: bool = False
        self.summary_text: str = ""

    def compose(self) -> ComposeResult:
        with Vertical():
            yield Static(t("loading"), id="p-status")
            yield DataTable(id="p-table", cursor_type="none")
            yield Static("", id="p-summary")
            yield Static(t("refresh_hint"), id="p-hints")

    def on_screen_resume(self) -> None:
        self._refresh_texts()
        table = self.query_one("#p-table", DataTable)
        table.clear(columns=True)
        table.add_column(t("col_symbol"), key="sym")
        table.add_column(t("col_qty"), key="qty")
        table.add_column(t("col_avg"), key="avg")
        table.add_column(t("col_last"), key="last")
        table.add_column(t("col_value"), key="value")
        table.add_column(t("col_pnl"), key="pnl")
        table.add_column(t("col_pct"), key="pct")
        self._load()

    def _refresh_texts(self) -> None:
        self.query_one("#p-hints", Static).update(t("refresh_hint"))

    @work(exclusive=True)
    async def _load(self) -> None:
        table = self.query_one("#p-table", DataTable)
        table.clear()
        total_value = total_pnl = 0.0
        total_cost = 0.0
        for h in self.holdings:
            try:
                q = await self.state.client.get_last_quote(h.symbol)
            except Exception:
                table.add_row(h.symbol, fmt_vnd(h.qty), fmt_vnd(h.avg_cost), t("na"), "", "", "", key=h.symbol)
                continue
            value = h.qty * q.last
            pnl = h.qty * (q.last - h.avg_cost)
            pnl_pct = (q.last - h.avg_cost) / h.avg_cost * 100
            color = "green" if pnl > 0 else "red" if pnl < 0 else "white"
            table.add_row(
                h.symbol,
                fmt_vnd(h.qty),
                fmt_vnd(h.avg_cost),
                fmt_vnd(q.last),
                fmt_vnd(value),
                Text(f"{pnl:+,.0f}", style=color),
                Text(f"{pnl_pct:+.2f}%", style=color),
                key=h.symbol,
            )
            total_value += value
            total_pnl += pnl
            total_cost += h.qty * h.avg_cost

        if not self.holdings:
            self.summary_text = t("portfolio_empty")
        else:
            total_pct = (total_value - total_cost) / total_cost * 100 if total_cost else 0.0
            color = "green" if total_pnl > 0 else "red" if total_pnl < 0 else "white"
            self.summary_text = (
                f"[b]{t('total')}[/b]: {fmt_vnd(total_value)} ₫  ·  "
                f"[{color}]{total_pnl:+,.0f} ₫ ({total_pct:+.2f}%)[/{color}]"
            )
        self.query_one("#p-summary", Static).update(self.summary_text)
        status = t("portfolio_title")
        if not self.holdings:
            status = self.summary_text
        self.query_one("#p-status", Static).update(status)
        self.loaded = True
