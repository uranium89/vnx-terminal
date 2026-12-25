"""Symbol detail screen: opens from the board, renders fundamentals + chart."""

from vnx import i18n
from vnx.app import VnxApp
from vnx.screens.detail import DetailScreen
from vnx.screens.watchlist import WatchlistScreen

from conftest import FakeClient, StaticFeed


async def test_detail_opens_and_renders(config):
    config.language = "en"  # on_mount applies config language
    app = VnxApp(config, client=FakeClient(), feed=None)
    app.feed = StaticFeed(app)
    async with app.run_test(size=(120, 40)) as pilot:
        await pilot.pause()
        await pilot.press("enter")
        for _ in range(60):
            if getattr(app.screen, "header_text", None):
                break
            await pilot.pause(0.05)
        assert isinstance(app.screen, DetailScreen)
        assert app.screen.symbol == "FPT"
        assert "FPT" in app.screen.header_text
        assert "CTCP FPT" in app.screen.header_text
        # fundamentals + industry comparators + dividend rendered
        assert "P/E" in app.screen.info_text
        assert "8.00" in app.screen.info_text
        assert "industry 10.00" in app.screen.info_text
        assert "86,932.0" in app.screen.info_text  # market cap rendered in billions
        assert "2,000" in app.screen.info_text  # cash dividend
        # back to board
        await pilot.press("escape")
        await pilot.pause()
        assert isinstance(app.screen, WatchlistScreen)


async def test_detail_tolerates_partial_api_failure(config, monkeypatch):
    i18n.set_lang("vi")

    class HalfBrokenClient(FakeClient):
        async def get_indicators(self, symbol):
            raise ConnectionError("boom")

    app = VnxApp(config, client=HalfBrokenClient(), feed=None)
    app.feed = StaticFeed(app)
    async with app.run_test(size=(120, 40)) as pilot:
        await pilot.pause()
        app.push_screen(DetailScreen(app, "FPT"))
        for _ in range(60):
            if getattr(app.screen, "header_text", None):
                break
            await pilot.pause(0.05)
        # header still renders; failed section flagged, no crash
        assert "FPT" in app.screen.header_text
        assert "Không tải được" in app.screen.info_text


async def test_detail_renders_news(config):
    config.language = "vi"
    app = VnxApp(config, client=FakeClient(), feed=None)
    app.feed = StaticFeed(app)
    async with app.run_test(size=(130, 45)) as pilot:
        await pilot.pause()
        app.push_screen(DetailScreen(app, "FPT"))
        for _ in range(60):
            if getattr(app.screen, "header_text", None):
                break
            await pilot.pause(0.05)
        news = app.screen.query_one("#d-news")
        assert news.display is True
        assert news.row_count == 2
        assert "CafeF" in str(news.get_cell("2", "author"))
        assert "cổ tức" in str(news.get_cell("2", "headline"))
