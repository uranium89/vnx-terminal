"""Screener screen: filters select the expected subset; disclaimer always visible."""

from textual.widgets import Checkbox

from vnx.app import VnxApp
from vnx.screens.screener import ScreenerScreen

from conftest import FakeClient, StaticFeed


async def test_screener_filters(config):
    config.language = "vi"
    app = VnxApp(config, client=FakeClient(), feed=None)
    app.feed = StaticFeed(app)
    async with app.run_test(size=(130, 45)) as pilot:
        await pilot.pause()
        await pilot.press("s")
        await pilot.pause(0.1)
        assert isinstance(app.screen, ScreenerScreen)
        for _ in range(120):
            if app.screen.loaded:
                break
            await pilot.pause(0.05)
        assert app.screen.loaded
        table = app.screen.query_one("#s-table")
        # universe: watchlist (FPT, VCB) + 10 movers, deduped
        assert len(app.screen.snapshots) == 11  # VCB also appears in movers
        assert table.row_count == 11
        # single condition: P/E < industry → only FPT (pe_ratio 0.8)
        app.screen.query_one("#f-pe", Checkbox).value = True
        app.screen._refilter()
        await pilot.pause()
        assert table.row_count == 1
        assert str(table.get_row("FPT")[0]) == "FPT"
        # two conditions: + foreign streak ≥3 → still only FPT
        app.screen.query_one("#f-streak", Checkbox).value = True
        app.screen._refilter()
        await pilot.pause()
        assert table.row_count == 1
        # switch to P/B < industry → FPT also qualifies (0.9): still 1
        app.screen.query_one("#f-pe", Checkbox).value = False
        app.screen.query_one("#f-pb", Checkbox).value = True
        app.screen._refilter()
        await pilot.pause()
        assert table.row_count == 1
        # impossible combo: P/B < industry AND above MA50 → FPT is below MA50 → none
        app.screen.query_one("#f-ma50", Checkbox).value = True
        app.screen._refilter()
        await pilot.pause()
        assert table.row_count == 1 and "Không mã nào" in str(table.get_row_at(0)[0])
        # disclaimer always visible
        assert app.screen.query_one("#s-footer").display


async def test_detail_signal_panel(config):
    config.language = "vi"
    app = VnxApp(config, client=FakeClient(), feed=None)
    app.feed = StaticFeed(app)
    async with app.run_test(size=(130, 45)) as pilot:
        await pilot.pause()
        from vnx.screens.detail import DetailScreen

        app.push_screen(DetailScreen(app, "FPT"))
        for _ in range(80):
            if getattr(app.screen, "header_text", None):
                break
            await pilot.pause(0.05)
        info = app.screen.info_text
        assert "Định giá" in info and "0.80×" in info
        assert "Xu hướng" in info and "dưới MA50" in info
        assert "Dòng tiền" in info and "mua ròng 5 phiên" in info
