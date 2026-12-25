# vnx-terminal

Terminal (TUI) hỗ trợ nhà đầu tư Việt Nam ra quyết định đầu tư cổ phiếu — **A terminal UI that helps Vietnamese investors make stock investment decisions.**

Data: [FireAnt API](https://restv2.fireant.vn/swagger/docs/v1) (anonymous token). Read-only: no order placement.

> ⚠️ This tool presents data and light analytics only. Nothing here is investment advice.

## Roadmap

| Milestone | Scope | Status |
|---|---|---|
| **M1 — Watchlist & symbol detail** | Live price board, watchlist from config, symbol detail (profile, P/E, P/B, EPS, mktcap, dividend, 1Y daily chart), vi/en | ✅ code complete — live-session check pending next trading day |
| **M2 — Market, portfolio, alerts** | Movers + index overview, per-symbol news, manual portfolio P&L, in-app alerts | ✅ |
| **M3 — Screener & signals** | Valuation vs industry, MA20/50 + 52w position, foreign flow + proprietary trading, disclaimer | ✅ |
| Backlog | `quote.fireant.vn` socket stream via `LiveFeed` interface (protocol to be recovered) | 🔍 investigating |

Detailed tasks live in [Issues](../../issues) grouped by [milestones](../../milestones).

## Quick start (after M1 lands)

```bash
uv sync
uv run vnx
```

Config lives in `~/.config/vnx/` (`config.yaml` = watchlist, language, alerts; `portfolio.yaml` = manual holdings).

Keys: `Enter` symbol detail · `M` market overview · `S` screener · `P` portfolio · `L` vi/en · `Q` quit

## Data source notes

- REST base: `restv2.fireant.vn` (same v1 spec as `api.fireant.vn`)
- Auth: `POST /authentication/anonymous-login` → JWT (~7 days, no refresh token) — re-login on 401
- Prices come back in **thousands of VND**; converted to ₫ in the client
- The REST v1 spec has **no intraday quote endpoint** — live prices during market hours require the socket stream (host found: `quote.fireant.vn`, protocol still unknown)
- `historical-quotes` caps at **20 rows per call** (newest-first) — the client paginates in 28-day windows; `all-financial-data` / `dynamic-financial-data` return `null` anonymously, so industry comparison uses `financial-indicators.industryValue`
