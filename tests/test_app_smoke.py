"""Headless app smoke test: the board renders and updates from feed state."""

from vnx import i18n
from vnx.app import VnxApp
from vnx.screens.watchlist import WatchlistScreen

from conftest import FakeClient, StaticFeed


async def test_board_renders_and_updates(config):
    i18n.set_lang("vi")
    app = VnxApp(config, client=FakeClient(), feed=None)
    app.feed = StaticFeed(app)
    async with app.run_test(size=(100, 40)) as pilot:
        await pilot.pause()
        assert isinstance(app.screen, WatchlistScreen)
        table = app.screen.query_one("#board")
        assert table.row_count == 2
        assert table.get_cell("FPT", "last") == "45,950"
        assert table.get_cell("VCB", "last") == "45,950"
        assert table.get_cell("FPT", "vol") == "1,263,700"
        assert app.phase == "closed"
        assert app.last_session_date == "2026-12-25"
        # status line reflects phase + hints + disclaimer
        assert "đóng cửa" in app.screen.status_text
