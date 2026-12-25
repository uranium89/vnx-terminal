"""Config loading for ~/.config/vnx/config.yaml — auto-created with defaults."""

from __future__ import annotations

import os
from dataclasses import dataclass, field
from pathlib import Path

import yaml

DEFAULT_WATCHLIST = ["VIC", "VNM", "FPT", "VCB", "BID", "HPG", "MWG", "GAS", "SSI", "ACB"]
DEFAULT_POLL_INTERVAL = 10.0  # seconds between full-board refreshes during market hours


def config_dir() -> Path:
    base = os.environ.get("XDG_CONFIG_HOME") or str(Path.home() / ".config")
    return Path(base) / "vnx"


@dataclass
class Config:
    language: str = "vi"  # "vi" | "en"
    watchlist: list[str] = field(default_factory=lambda: list(DEFAULT_WATCHLIST))
    poll_interval: float = DEFAULT_POLL_INTERVAL

    def save(self, path: Path | None = None) -> None:
        path = path or (config_dir() / "config.yaml")
        path.parent.mkdir(parents=True, exist_ok=True)
        payload = {
            "language": self.language,
            "watchlist": self.watchlist,
            "poll_interval": self.poll_interval,
        }
        path.write_text(yaml.safe_dump(payload, allow_unicode=True, sort_keys=False))


def load_config(path: Path | None = None) -> Config:
    """Load config, creating a default file when missing."""
    path = path or (config_dir() / "config.yaml")
    if not path.exists():
        cfg = Config()
        cfg.save(path)
        return cfg
    raw = yaml.safe_load(path.read_text()) or {}
    cfg = Config()
    lang = raw.get("language")
    if lang in ("vi", "en"):
        cfg.language = lang
    wl = raw.get("watchlist")
    if isinstance(wl, list) and wl and all(isinstance(s, str) and s.strip() for s in wl):
        cfg.watchlist = [s.strip().upper() for s in wl]
    interval = raw.get("poll_interval")
    if isinstance(interval, (int, float)) and interval >= 2:
        cfg.poll_interval = float(interval)
    return cfg
