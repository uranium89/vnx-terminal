# AGENTS.md

## Project

`vnx-terminal` — Python 3.12 / Textual TUI that helps Vietnamese investors analyze VN equities (HOSE/HNX/UPCOM) using the FireAnt API. Read-only decision support; never places orders. Tasks are tracked as GitHub Issues grouped into milestones M1→M3 — check them before starting work.

Decisions already made (don't re-litigate): Textual + httpx + plotext + pandas; uv + single `vnx` package, entry command `vnx`; config in `~/.config/vnx/`; no database (YAML config only); bilingual vi (default) / en via string tables from day one; FireAnt as the only data source behind a thin `LiveFeed` interface so a socket can replace polling later.

## Commands (verified)

- `uv sync` — install dependencies
- `uv run vnx` — launch the TUI (reads `~/.config/vnx/config.yaml`, auto-created on first run)
- `uv run pytest` — full suite (currently 20 tests); runs offline, never hits the network
- Workflow: every issue ships as its own branch → PR (`Closes #N`) → squash-merge → branch deleted. Never merge with a red suite — `uv run pytest | tail` swallows the exit code; check `echo $?` or run without a pipe.

## Verified FireAnt API facts (probed live, 2026-12-25)

- Spec: `https://restv2.fireant.vn/swagger/docs/v1` (same spec as `api.fireant.vn`). **Plain HTTP clients get 404 — requests must send a browser `User-Agent`.**
- Auth: `POST /authentication/anonymous-login` (empty JSON body) → JWT valid **~7 days**, no refresh token; scope includes `symbols-read` (and `orders-read/write`, unused by us). Re-login silently on 401/expiry.
- Confirmed working anonymously: `GET /symbols/{sym}` (static info), `GET /symbols/{sym}/historical-quotes?startDate&endDate` (daily OHLCV + foreign flows + adjRatio).
- **Prices are in thousands of VND** (94.2 = 94,200₫) — convert once at the client boundary.
- **No intraday quote endpoint exists in the REST spec.** Live prices require the socket stream: host `quote.fireant.vn` resolves (Cloudflare→IIS) but `POST /negotiate` 503s outside market hours; hub path/auth unknown. Do not assume a protocol — verify first.
- Other useful confirmed endpoints: `/symbols/{sym}/fundamental`, `/symbols/{sym}/financial-data`, `/symbols/{sym}/estimated-price`, `/symbols/movers` (returns symbol strings only), `/symbols/contribute-to-index`, `/icb/latest-index`, `/symbols/search`.

## Behavioral guidelines

These bias toward caution over speed. For trivial tasks, use judgment.

### Think before coding
- State assumptions explicitly; if uncertain, ask.
- If multiple interpretations exist, present them — don't pick silently.
- If a simpler approach exists, say so. Push back when warranted.
- If something is unclear, stop, name what's confusing, and ask.

### Simplicity first
- Minimum code that solves the problem. Nothing speculative.
- No features, abstractions, "flexibility", or configurability beyond what was asked.
- No error handling for impossible scenarios.
- If 200 lines could be 50, rewrite them. Test: "Would a senior engineer call this overcomplicated?"

### Surgical changes
- Touch only what the task requires. Match existing style, even if you'd do it differently.
- Don't "improve" adjacent code, comments, or formatting. Don't refactor what isn't broken.
- Unrelated dead code: mention it, don't delete it.
- Remove only orphans (imports/variables/functions) that your own changes made unused.
- Every changed line should trace directly to the user's request.

### Goal-driven execution
- Convert tasks into verifiable goals first:
  - "Add validation" → write tests for invalid inputs, then make them pass.
  - "Fix the bug" → write a test that reproduces it, then make it pass.
  - "Refactor X" → tests pass before and after.
- For multi-step tasks, state a brief plan with a verify step per step.
- Strong success criteria let you loop independently; weak ones ("make it work") force constant clarification.

These guidelines are working when diffs stay minimal, rewrites from overcomplication are rare, and clarifying questions come before implementation instead of after mistakes.
