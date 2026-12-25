"""Price alert engine: config-persisted rules, evaluated per tick, fired once per session."""

from __future__ import annotations

from .config import Alert
from .fireant import Quote


class AlertEngine:
    def __init__(self, alerts: list[Alert]) -> None:
        self.alerts = alerts
        self._fired: set[tuple[str, str, float]] = set()

    def evaluate(self, quote: Quote) -> list[Alert]:
        """Return rules whose condition holds and that have not fired this session."""
        triggered = []
        for alert in self.alerts:
            if alert.symbol != quote.symbol:
                continue
            key = (alert.symbol, alert.op, alert.price)
            if key in self._fired:
                continue
            if alert.holds(quote.last):
                self._fired.add(key)
                triggered.append(alert)
        return triggered
