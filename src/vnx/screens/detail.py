"""Symbol detail screen — profile, fundamentals, dividend, 1Y daily chart."""

from __future__ import annotations

from textual import work
from textual.app import ComposeResult
from textual.containers import Horizontal, Vertical
from textual.screen import Screen
from textual.widgets import DataTable, Static
from textual_plotext import PlotextPlot

from ..i18n import current_lang, t
from ..signals import evaluate


def _na(x) -> str:
    return t("na") if x is None else x


class DetailScreen(Screen):
    BINDINGS = [("escape", "app.pop_screen", "Back")]

    def __init__(self, app_state, symbol: str) -> None:
        super().__init__()
        self.state = app_state
        self.symbol = symbol.upper()

    def compose(self) -> ComposeResult:
        with Vertical():
            yield Static(t("loading"), id="d-header")
            with Horizontal(id="d-body"):
                yield Static("", id="d-info")
                with Vertical(id="d-charts"):
                    yield PlotextPlot(id="d-chart")
                    yield PlotextPlot(id="d-vol")
            yield DataTable(id="d-news", cursor_type="none")
            yield Static(t("disclaimer"), id="d-footer")

    def on_screen_resume(self) -> None:
        self._refresh_texts()
        self._build_news_table()
        self._load()

    def _build_news_table(self) -> None:
        table = self.query_one("#d-news", DataTable)
        table.clear(columns=True)
        table.add_column(t("col_time"), key="time", width=17)
        table.add_column(t("col_author"), key="author", width=18)
        table.add_column(t("col_headline"), key="headline")
        table.display = False

    def _refresh_texts(self) -> None:
        """Re-render on language toggle (re-runs the load worker)."""
        self.query_one("#d-footer", Static).update(t("disclaimer"))
        self.header_text = None
        self.info_text = None
        self._load()

    @work(exclusive=True)
    async def _load(self) -> None:
        client = self.state.client
        sym_info: dict = {}
        fund: dict = {}
        ind: dict[str, dict] = {}
        divs: list[dict] = []
        rows: list[dict] = []
        posts: list[dict] = []
        errors: list[str] = []

        async def safe(what: str, coro, sink) -> None:
            try:
                result = await coro
            except Exception as exc:
                errors.append(f"{t('err_part', what=what)} ({exc.__class__.__name__})")
            else:
                if isinstance(sink, list):
                    sink.extend(result)
                else:
                    sink.update(result)

        await safe(self.symbol, client.get_symbol(self.symbol), sym_info)
        await safe(self.symbol, client.get_fundamental(self.symbol), fund)
        await safe(self.symbol, client.get_indicators(self.symbol), ind)
        await safe(self.symbol, client.get_dividends(self.symbol), divs)
        await safe(self.symbol, client.get_posts(self.symbol), posts)
        await safe(self.symbol, client.get_history_rows(self.symbol, days=365), rows)

        name = sym_info.get("name") or self.symbol
        exchange = sym_info.get("exchange") or "?"
        header = f"[b]{self.symbol}[/b] — {name} ({exchange})"

        def ind_str(key: str) -> str:
            d = ind.get(key, {})
            v, iv = d.get("value"), d.get("industry_value")
            if v is None:
                return t("na")
            suffix = "ngành" if current_lang() == "vi" else "industry"
            extra = f" ({suffix} {iv:,.2f})" if isinstance(iv, (int, float)) else ""
            return f"{v:,.2f}{extra}"

        def fmt_cap(v) -> str:
            if not isinstance(v, (int, float)):
                return t("na")
            return f"{v / 1e9:,.1f} tỷ ₫" if current_lang() == "vi" else f"{v / 1e9:,.1f}B ₫"

        pe, pb, roe = ind_str("P/E"), ind_str("P/B"), ind_str("ROE")
        eps = ind.get("EPS", {}).get("value") or fund.get("eps")
        eps_str = f"{eps:,.0f} ₫" if isinstance(eps, (int, float)) else t("na")
        low52, high52 = fund.get("low52Week"), fund.get("high52Week")
        range52 = (
            f"{low52:,.0f} – {high52:,.0f} ₫"
            if isinstance(low52, (int, float)) and isinstance(high52, (int, float))
            else t("na")
        )
        last_div = divs[-1] if divs else {}
        div_str = (
            f"{last_div['cashDividend']:,.0f} ₫"
            if isinstance(last_div.get("cashDividend"), (int, float))
            else t("na")
        )
        dy = fund.get("dividendYield")
        dy_str = f"{dy * 100:,.2f}%" if isinstance(dy, (int, float)) else t("na")
        avg_vol = fund.get("avgVolume10d")
        avg_vol_str = f"{avg_vol:,.0f}" if isinstance(avg_vol, (int, float)) else t("na")

        info = "\n".join(
            [
                f"[b]{t('detail_pe')}[/b]: {pe}",
                f"[b]{t('detail_pb')}[/b]: {pb}",
                f"[b]{t('detail_roe')}[/b]: {roe}",
                f"[b]{t('detail_eps')}[/b]: {eps_str}",
                f"[b]{t('detail_cap')}[/b]: {fmt_cap(fund.get('marketCap'))}",
                f"[b]{t('detail_52w')}[/b]: {range52}",
                f"[b]{t('detail_div', year=last_div.get('year', '…'))}[/b]: {div_str}",
                f"[b]{t('detail_yield')}[/b]: {dy_str}",
                f"[b]{t('detail_vol_avg')}[/b]: {avg_vol_str}",
            ]
        )
        if errors:
            info += "\n\n" + "\n".join(f"[yellow]{e}[/yellow]" for e in errors)

        # signal panel (reuses the data already loaded above)
        if rows or ind:
            snap = evaluate(self.symbol, ind, rows)
            if snap.pe_ratio is not None and snap.pb_ratio is not None:
                val = f"P/E {snap.pe_ratio:.2f}× {t('vs_industry')} · P/B {snap.pb_ratio:.2f}×"
            else:
                val = t("na")
            if snap.above_ma50 is True:
                trend = t("above_ma50")
            elif snap.above_ma50 is False:
                trend = t("below_ma50")
            else:
                trend = t("na")
            d52 = f"{snap.dist_52w_pct:+.1f}%" if snap.dist_52w_pct is not None else t("na")
            if snap.foreign_streak > 0:
                flow = t("buy_streak", n=snap.foreign_streak)
            elif snap.foreign_streak < 0:
                flow = t("sell_streak", n=-snap.foreign_streak)
            else:
                flow = t("na")
            info += (
                "\n\n"
                f"[b]{t('signal_valuation')}[/b]: {val}\n"
                f"[b]{t('signal_trend')}[/b]: {trend} · 52w {d52}\n"
                f"[b]{t('signal_flow')}[/b]: {flow}"
            )

        if rows:
            dates = [r["date"] for r in rows]
            vols = [r["volume"] for r in rows]
            step = max(1, len(dates) // 8)
            ticks = list(range(0, len(dates), step))
            labels = [dates[i] for i in ticks]

            price_plt = self.query_one("#d-chart", PlotextPlot).plt
            price_plt.date_form("Y-m-d")
            price_plt.candlestick(
                dates,
                {
                    "Open": [r["open"] for r in rows],
                    "Close": [r["close"] for r in rows],
                    "High": [r["high"] for r in rows],
                    "Low": [r["low"] for r in rows],
                },
            )
            price_plt.xticks(ticks, labels)
            price_plt.title(t("chart_title"))

            vol_plt = self.query_one("#d-vol", PlotextPlot).plt
            vol_plt.bar(vols)
            vol_plt.xticks(ticks, labels)
            vol_plt.title(t("chart_volume"))

        news = self.query_one("#d-news", DataTable)
        if posts:
            for post in posts:
                snippet = post["title"][:70] + ("…" if len(post["title"]) > 70 else "")
                news.add_row(post["date"], post["author"][:18], snippet, key=str(post["id"]))
            news.display = True

        self.header_text = header
        self.info_text = info
        self.query_one("#d-header", Static).update(header)
        self.query_one("#d-info", Static).update(info)
