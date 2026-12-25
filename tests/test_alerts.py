"""Alert rules: parsing, crossing semantics, session dedupe, app wiring."""

from vnx.alerts import AlertEngine
from vnx.app import VnxApp
from vnx.config import Alert, Config, load_config
from vnx.fireant import Quote

from conftest import FakeClient, StaticFeed


def _q(symbol="FPT", last=94500.0):
    return Quote(symbol, "2026-12-25", last, 500.0, 0.55, 1_000_000.0)


def test_engine_fires_on_ge_and_dedupes():
    engine = AlertEngine([Alert("FPT", ">=", 94000.0)])
    assert engine.evaluate(_q()) == [Alert("FPT", ">=", 94000.0)]
    assert engine.evaluate(_q(last=96000.0)) == []  # same session: no re-fire
    assert engine.evaluate(_q(last=93000.0)) == []  # condition no longer holds anyway


def test_engine_fires_on_le_and_filters_other_symbols():
    engine = AlertEngine([Alert("VCB", "<=", 40000.0)])
    assert engine.evaluate(_q("FPT", 35000.0)) == []  # wrong symbol
    assert engine.evaluate(_q("VCB", 39500.0)) == [Alert("VCB", "<=", 40000.0)]


def test_config_parses_and_validates_alerts(tmp_path):
    path = tmp_path / "config.yaml"
    path.write_text(
        "language: vi\n"
        "alerts:\n"
        "  - symbol: FPT\n    op: '>='\n    price: 94000\n"
        "  - symbol: BAD\n    op: '~'\n    price: 100\n"
        "  - symbol: VCB\n    op: '<='\n    price: -5\n"
        "  - foo: bar\n"
    )
    cfg = load_config(path)
    assert cfg.alerts == [Alert("FPT", ">=", 94000.0)]


def test_config_save_roundtrips_alerts(tmp_path):
    path = tmp_path / "config.yaml"
    cfg = load_config(path)
    cfg.alerts = [Alert("FPT", ">=", 94000.0)]
    cfg.save(path)
    assert load_config(path).alerts == [Alert("FPT", ">=", 94000.0)]


async def test_app_fires_notification_and_bell(config, monkeypatch):
    config.alerts = [Alert("FPT", ">=", 94000.0)]
    config.language = "vi"
    app = VnxApp(config, client=FakeClient(), feed=None)
    fired = []
    monkeypatch.setattr(app, "notify", lambda message, **kw: fired.append(message))
    monkeypatch.setattr(app, "bell", lambda: fired.append("BELL"))
    app.feed = StaticFeed(app)  # pushes FPT @45,950 — below threshold, no fire
    async with app.run_test(size=(100, 30)) as pilot:
        await pilot.pause()
        assert fired == []
        app._on_quote(_q(last=94_500.0))  # crossing tick
        await pilot.pause()
        assert len(fired) == 2 and "BELL" in fired
        assert "94,000" in fired[0] and "94,500" in fired[0]
        app._on_quote(_q(last=95_000.0))  # deduped
        await pilot.pause()
        assert len(fired) == 2
