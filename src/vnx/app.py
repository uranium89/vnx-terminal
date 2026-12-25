"""Textual application entry point — app shell (screens arrive in later issues)."""

from textual.app import App
from textual.widgets import Static

from .config import load_config


class VnxApp(App):
    TITLE = "vnx-terminal"

    def compose(self):
        yield Static("vnx-terminal")


def main() -> None:
    load_config()  # creates ~/.config/vnx/config.yaml with defaults on first run
    VnxApp().run()


if __name__ == "__main__":
    main()
