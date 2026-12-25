"""Config auto-create + validation tests."""

from pathlib import Path

from vnx.config import Config, load_config


def test_missing_config_auto_created(tmp_path):
    path = tmp_path / "vnx" / "config.yaml"
    cfg = load_config(path)
    assert path.exists(), "default config file must be created"
    assert cfg.language == "vi"
    assert len(cfg.watchlist) == 10
    assert cfg.poll_interval >= 2


def test_invalid_values_fall_back_to_defaults(tmp_path):
    path = tmp_path / "config.yaml"
    path.write_text("language: fr\nwatchlist: []\npoll_interval: 0.1\n")
    cfg = load_config(path)
    assert cfg.language == "vi"
    assert cfg.watchlist == Config().watchlist
    assert cfg.poll_interval == Config().poll_interval


def test_save_roundtrip(tmp_path):
    path = tmp_path / "config.yaml"
    cfg = load_config(path)
    cfg.language = "en"
    cfg.watchlist = ["FPT", "VCB"]
    cfg.save(path)
    again = load_config(path)
    assert again.language == "en"
    assert again.watchlist == ["FPT", "VCB"]
