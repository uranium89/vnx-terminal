"""M1 polish acceptance: live vi/en toggle + offline degradation."""

from vnx import i18n
from vnx.app import VnxApp
from vnx.screens.watchlist import WatchlistScreen

from vnx.fireant import Quote

from conftest import ErrorFeed, FakeClient, OfflineClient, StaticFeed


async def test_language_toggle_is_live_and_persisted(config, tmp_path, monkeypatch):
    monkeypatch.setattr("vnx.config.config_dir", lambda: tmp_path)
    config.language = "vi"
    app = VnxApp(config, client=FakeClient(), feed=None)
    app.feed = StaticFeed(app)
    async with app.run_test(size=(100, 40)) as pilot:
        await pilot.pause()
        assert isinstance(app.screen, WatchlistScreen)
        table = app.screen.query_one("#board")
        assert table.columns["last"].label == "Giá cuối"
        await pilot.press("l")
        assert app.config.language == "en"
        assert table.columns["last"].label == "Last"
        assert app.screen.status_text  # status rebuilt in new language
        assert "Q: quit" in app.screen.status_text
        assert (tmp_path / "config.yaml").exists()  # toggle persisted
        await pilot.press("l")
        assert table.columns["last"].label == "Giá cuối"
        assert "Q: thoát" in app.screen.status_text


async def test_offline_shows_banner_without_crash(config):
    config.language = "vi"
    app = VnxApp(config, client=OfflineClient(), feed=None)
    app.feed = ErrorFeed(app)
    async with app.run_test(size=(100, 40)) as pilot:
        await pilot.pause()
        assert app.net_error is True
        banner = app.screen.query_one("#banner")
        assert banner.display is True
        assert "Mất kết nối FireAnt" in app.screen.status_text
        # recovery clears the banner (after the 0.5s drain timer ticks)
        for sym in config.watchlist:
            app._on_quote(Quote(sym, "2026-12-25", 45950.0, 450.0, 0.99, 1_263_700.0))
        for _ in range(40):
            if not app.screen.query_one("#banner").display:
                break
            await pilot.pause(0.05)
        assert app.net_error is False
        assert app.screen.query_one("#banner").display is False
