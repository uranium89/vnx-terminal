"""Screener screen: signal filters over watchlist + top movers."""

from __future__ import annotations

import asyncio

from rich.text import Text
from textual import work
from textual.app import ComposeResult
from textual.containers import Horizontal, Vertical, VerticalScroll
from textual.screen import Screen
from textual.widgets import Checkbox, DataTable, Static

from ..i18n import t
from ..signals import FILTERS, SignalSnapshot, evaluate
from .watchlist import fmt_vnd

MAX_UNIVERSE = 20


def _ratio_cell(ratio: float | None) -> str:
    return f"{ratio:.2f}×" if ratio is not None else t("na")


def _ratio_color(ratio: float | None) -> str:
    if ratio is None:
        return "white"
    return "green" if ratio < 1 else "red" if ratio > 1 else "white"


class ScreenerScreen(Screen):
    BINDINGS = [("escape", "app.pop_screen", "Back")]

    def __init__(self, app_state) -> None:
        super().__init__()
        self.state = app_state
        self.snapshots: list[SignalSnapshot] = []
        self.loaded: bool = False

    def compose(self) -> ComposeResult:
        with Vertical():
            yield Static(t("loading"), id="s-status")
            with Horizontal(id="s-filters"):
                for key, label, _ in FILTERS:
                    yield Checkbox(t(label), id=f"f-{key}")
            yield DataTable(id="s-table", cursor_type="row")
            yield Static("", id="s-hint")
            yield Static(t("disclaimer"), id="s-footer")

    def on_screen_resume(self) -> None:
        self._build_table()
        self._refresh_texts()
        self._load()

    def _refresh_texts(self) -> None:
        for key, label, _ in FILTERS:
            self.query_one(f"#f-{key}", Checkbox).label = t(label)
        self.query_one("#s-footer", Static).update(t("disclaimer"))
        self.query_one("#s-hint", Static).update(t("refresh_hint"))

    def _build_table(self) -> None:
        table = self.query_one("#s-table", DataTable)
        table.clear(columns=True)
        table.add_column(t("col_symbol"), key="sym")
        table.add_column("P/E", key="pe")
        table.add_column("P/B", key="pb")
        table.add_column("MA50", key="ma50")
        table.add_column("52w", key="d52")
        table.add_column("KN", key="streak")
        table.add_column(t("col_prop"), key="prop")

    def on_checkbox_changed(self, event: Checkbox.Changed) -> None:
        if self.loaded:
            self._refilter()

    def _refilter(self) -> None:
        table = self.query_one("#s-table", DataTable)
        table.clear()
        active = [(key, fn) for key, _, fn in FILTERS if self.query_one(f"#f-{key}", Checkbox).value]
        shown = 0
        for snap in self.snapshots:
            if all(fn(snap) for _, fn in active):
                self._add_row(table, snap)
                shown += 1
        if not shown:
            table.add_row(t("screener_none"), "", "", "", "", "", "")

    @staticmethod
    def _add_row(table: DataTable, snap: SignalSnapshot) -> None:
        color = "green" if (snap.dist_52w_pct or 0) > -5 else "white"
        streak_color = "green" if snap.foreign_streak > 0 else "red" if snap.foreign_streak < 0 else "white"
        prop = f"{snap.prop_net / 1e9:+,.1f}" if snap.prop_net is not None else t("na")
        ma = Text("✓", style="green") if snap.above_ma50 else Text("✗", style="red") if snap.above_ma50 is False else Text(t("na"))
        table.add_row(
            snap.symbol,
            Text(_ratio_cell(snap.pe_ratio), style=_ratio_color(snap.pe_ratio)),
            Text(_ratio_cell(snap.pb_ratio), style=_ratio_color(snap.pb_ratio)),
            ma,
            Text(f"{snap.dist_52w_pct:+.1f}%" if snap.dist_52w_pct is not None else t("na"), style=color),
            Text(f"{snap.foreign_streak:+d}", style=streak_color),
            prop,
            key=snap.symbol,
        )

    @work(exclusive=True)
    async def _load(self) -> None:
        client = self.state.client
        universe: list[str] = []
        for sym in self.state.config.watchlist:
            if sym not in universe:
                universe.append(sym)
        try:
            for sym in (await client.get_movers()):
                if sym not in universe:
                    universe.append(sym)
        except Exception:
            pass  # movers are a bonus; watchlist alone still screens
        universe = universe[:MAX_UNIVERSE]

        self.snapshots = []
        for sym in universe:
            indicators, rows = {}, []
            try:
                indicators = await client.get_indicators(sym)
            except Exception:
                pass
            try:
                rows = await client.get_history_rows(sym, days=90)
            except Exception:
                pass
            if indicators or rows:
                self.snapshots.append(evaluate(sym, indicators, rows))
            await asyncio.sleep(0.05)

        self.snapshots.sort(key=lambda s: s.symbol)
        self._refilter()
        self.query_one("#s-status", Static).update(
            f"{t('screener_title')}  ·  {len(self.snapshots)} / {len(universe)}"
        )
        self.loaded = True

    def action_refresh(self) -> None:
        self._load()
