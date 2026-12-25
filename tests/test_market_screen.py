"""Market overview screen: indices, movers, industries."""

from vnx.app import VnxApp
from vnx.screens.market import MarketScreen
from vnx.screens.watchlist import WatchlistScreen

from conftest import FakeClient, StaticFeed


async def test_market_screen_renders(config):
    config.language = "vi"
    app = VnxApp(config, client=FakeClient(), feed=None)
    app.feed = StaticFeed(app)
    async with app.run_test(size=(120, 45)) as pilot:
        await pilot.pause()
        await pilot.press("m")
        await pilot.pause(0.1)
        assert isinstance(app.screen, MarketScreen)
        for _ in range(60):
            if app.screen.loaded:
                break
            await pilot.pause(0.05)
        assert app.screen.loaded
        idx = app.screen.query_one("#m-idx")
        assert idx.row_count == 3
        # index quotes render with 2 decimals (index points, not ₫)
        assert idx.get_cell("VNINDEX", "last") == "1,567.26"
        mov = app.screen.query_one("#m-mov")
        assert mov.row_count == 10
        ind = app.screen.query_one("#m-ind")
        assert ind.row_count == 3
        assert "Ngân hàng" in str(ind.get_cell("20", "name"))
        # refresh + back
        await pilot.press("r")
        await pilot.pause(0.2)
        await pilot.press("escape")
        await pilot.pause()
        assert isinstance(app.screen, WatchlistScreen)
