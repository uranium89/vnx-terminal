"""Portfolio: YAML loading + P&L screen."""

from pathlib import Path

from vnx.config import load_portfolio
from vnx.app import VnxApp
from vnx.screens.portfolio import PortfolioScreen

from conftest import FakeClient, StaticFeed


def test_portfolio_auto_creates_template(tmp_path):
    path = tmp_path / "portfolio.yaml"
    holdings = load_portfolio(path)
    assert path.exists()
    assert holdings[0].symbol == "FPT"  # template has one example row


def test_portfolio_skips_malformed_rows(tmp_path):
    path = tmp_path / "portfolio.yaml"
    path.write_text(
        "holdings:\n"
        "  - symbol: FPT\n    qty: 100\n    avg_cost: 42000\n"
        "  - symbol: BAD\n    qty: -5\n    avg_cost: 100\n"
        "  - symbol: VCB\n    qty: 200\n    avg_cost: 35000\n"
        "  - foo: bar\n"
    )
    holdings = load_portfolio(path)
    assert [h.symbol for h in holdings] == ["FPT", "VCB"]


async def test_portfolio_screen_pnl_math(config, tmp_path, monkeypatch):
    monkeypatch.setattr("vnx.config.config_dir", lambda: tmp_path)
    path = tmp_path / "portfolio.yaml"
    path.write_text(
        "holdings:\n"
        "  - symbol: FPT\n    qty: 100\n    avg_cost: 42000\n"
        "  - symbol: VCB\n    qty: 200\n    avg_cost: 35000\n"
    )
    config.language = "vi"
    app = VnxApp(config, client=FakeClient(), feed=None)
    app.feed = StaticFeed(app)
    async with app.run_test(size=(120, 40)) as pilot:
        await pilot.pause()
        await pilot.press("p")
        await pilot.pause(0.1)
        assert isinstance(app.screen, PortfolioScreen)
        for _ in range(60):
            if app.screen.loaded:
                break
            await pilot.pause(0.05)
        table = app.screen.query_one("#p-table")
        assert table.row_count == 2
        # FPT: 100 @42,000, last 45,950 → value 4,595,000, P&L +395,000
        assert table.get_cell("FPT", "value") == "4,595,000"
        assert str(table.get_cell("FPT", "pnl")) == "+395,000"
        assert str(table.get_cell("FPT", "pct")) == "+9.40%"
        # summary: FPT +395,000 + VCB 200*(45,950-35,000)=+2,190,000 → +2,585,000
        assert "+2,585,000" in app.screen.summary_text


async def test_portfolio_empty_message(config, tmp_path, monkeypatch):
    monkeypatch.setattr("vnx.config.config_dir", lambda: tmp_path)
    (tmp_path / "portfolio.yaml").write_text("holdings: []\n")
    config.language = "en"
    app = VnxApp(config, client=FakeClient(), feed=None)
    app.feed = StaticFeed(app)
    async with app.run_test(size=(120, 40)) as pilot:
        await pilot.pause()
        app.push_screen(PortfolioScreen(app, load_portfolio()))
        for _ in range(60):
            if app.screen.loaded:
                break
            await pilot.pause(0.05)
        assert "Portfolio empty" in app.screen.summary_text
