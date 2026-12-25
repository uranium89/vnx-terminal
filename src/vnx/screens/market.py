"""Market overview screen: indices, top movers, top industry moves."""

from __future__ import annotations

from rich.text import Text
from textual import work
from textual.app import ComposeResult
from textual.containers import Vertical, VerticalScroll
from textual.screen import Screen
from textual.widgets import DataTable, Static

from ..fireant import Quote
from ..i18n import t

INDEX_SYMBOLS = ["VNINDEX", "VN30", "HNXINDEX"]


class MarketScreen(Screen):
    BINDINGS = [("r", "refresh", "Refresh"), ("escape", "app.pop_screen", "Back")]

    def __init__(self, app_state) -> None:
        super().__init__()
        self.state = app_state
        self.loaded: bool = False

    def compose(self) -> ComposeResult:
        with VerticalScroll():
            yield Static(t("loading"), id="m-status")
            yield Static(f"[b]{t('sec_indices')}[/b]", id="m-lbl-idx")
            yield DataTable(id="m-idx", cursor_type="none")
            yield Static(f"[b]{t('sec_movers')}[/b]", id="m-lbl-mov")
            yield DataTable(id="m-mov", cursor_type="row")
            yield Static(f"[b]{t('sec_industries')}[/b]", id="m-lbl-ind")
            yield DataTable(id="m-ind", cursor_type="none")
            yield Static(t("refresh_hint"), id="m-hints")

    def on_screen_resume(self) -> None:
        self._refresh_texts()
        self._build_tables()
        self._load()

    def _refresh_texts(self) -> None:
        for lbl_id, key in (("m-lbl-idx", "sec_indices"), ("m-lbl-mov", "sec_movers"), ("m-lbl-ind", "sec_industries")):
            self.query_one(f"#{lbl_id}", Static).update(f"[b]{t(key)}[/b]")
        self.query_one("#m-hints", Static).update(t("refresh_hint"))

    def _build_tables(self) -> None:
        idx = self.query_one("#m-idx", DataTable)
        idx.clear(columns=True)
        idx.add_column(t("col_symbol"), key="sym")
        idx.add_column(t("col_last"), key="last")
        idx.add_column(t("col_change"), key="chg")
        idx.add_column(t("col_pct"), key="pct")
        mov = self.query_one("#m-mov", DataTable)
        mov.clear(columns=True)
        mov.add_column(t("col_symbol"), key="sym")
        mov.add_column(t("col_last"), key="last")
        mov.add_column(t("col_change"), key="chg")
        mov.add_column(t("col_pct"), key="pct")
        mov.add_column(t("col_volume"), key="vol")
        ind = self.query_one("#m-ind", DataTable)
        ind.clear(columns=True)
        ind.add_column(t("col_industry"), key="name")
        ind.add_column(t("col_index"), key="index")
        ind.add_column(t("col_pct"), key="pct")

    @staticmethod
    def _quote_row(q: Quote, decimals: int = 0):
        color = "green" if q.change > 0 else "red" if q.change < 0 else "white"
        return (
            f"{q.last:,.{decimals}f}",
            Text(f"{q.change:+,.{decimals}f}", style=color),
            Text(f"{q.pct:+.2f}%", style=color),
        )

    @work(exclusive=True)
    async def _load(self) -> None:
        client = self.state.client
        idx = self.query_one("#m-idx", DataTable)
        mov = self.query_one("#m-mov", DataTable)
        ind = self.query_one("#m-ind", DataTable)
        notes: list[str] = []

        async def fetch_quote(sym: str) -> Quote | None:
            try:
                return await client.get_last_quote(sym)
            except Exception:
                return None

        idx.clear()
        for sym in INDEX_SYMBOLS:
            q = await fetch_quote(sym)
            if q:
                idx.add_row(sym, *self._quote_row(q, decimals=2), key=sym)
            else:
                idx.add_row(sym, t("na"), "", "", key=sym)

        ind.clear()
        try:
            industries = await client.get_icb_industries()
        except Exception:
            industries, notes = [], notes + [t("err_part", what=t("sec_industries"))]
        industries.sort(key=lambda i: abs(i["change_pct"]), reverse=True)
        for item in industries[:5]:
            color = "green" if item["change_pct"] > 0 else "red" if item["change_pct"] < 0 else "white"
            ind.add_row(item["name"], f"{item['index']:,.2f}", Text(f"{item['change_pct']:+.2f}%", style=color), key=item["code"])

        mov.clear()
        try:
            movers = (await client.get_movers())[:10]
        except Exception:
            movers, notes = [], notes + [t("err_part", what=t("sec_movers"))]
        for sym in movers:
            q = await fetch_quote(sym)
            if q:
                mov.add_row(sym, *self._quote_row(q), f"{q.volume:,.0f}", key=sym)
            else:
                mov.add_row(sym, t("na"), "", "", "", key=sym)

        status = t("market_title")
        if notes:
            status += "  ·  " + "  ".join(f"[yellow]{n}[/yellow]" for n in notes)
        else:
            last_update = getattr(self.state, "last_update", None)
            if last_update:
                status += f"  ·  {last_update}"
        self.query_one("#m-status", Static).update(status)
        self.loaded = True

    def action_refresh(self) -> None:
        self._load()
