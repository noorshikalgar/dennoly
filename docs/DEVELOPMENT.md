# Developing Dennoly

## Requirements

- Rust 1.85+ (`rustup`), Node 22+ with pnpm, Python 3 (test scripts).
- No database server: Dennoly uses SQLite (`data/dennoly.db`).

## Run

```bash
cargo run -p dennoly-server                    # API on http://127.0.0.1:8890, data in ./data
pnpm --dir web install
DENNOLY_API=http://127.0.0.1:8890 pnpm --dir web dev   # web app on http://localhost:5290
```

## Sandbox (keeps your own data safe)

A second server with its own data folder (`data-test/`) and build folder (`target-test/`):

```bash
DENNOLY_DATA_DIR=./data-test DENNOLY_BIND=127.0.0.1:8891 CARGO_TARGET_DIR=target-test cargo run -p dennoly-server
DENNOLY_API=http://127.0.0.1:8891 pnpm --dir web exec vite dev --port 5291
scripts/reset-test.sh      # wipe the sandbox (stop its server first)
scripts/smoke.sh           # end-to-end API test against a fresh sandbox (200 checks)
scripts/pentest.sh         # attacker-style checks; run after smoke.sh (uses its admin)
scripts/restore-drill.sh   # backup, start a second server on it, compare (DENNOLY_BIN=target-test/debug/dennoly)
python scripts/seed_demo.py   # or: a demo household (helpers, deliveries, two months) in an empty sandbox
```

The service worker (offline use, installing) exists only in a built app, so
to try it, build the web app and let the server serve it:

```bash
pnpm --dir web build
DENNOLY_DATA_DIR=./data-test DENNOLY_BIND=127.0.0.1:8892 DENNOLY_WEB_DIR=web/build CARGO_TARGET_DIR=target-prod cargo run -p dennoly-server
```

Stopping that server is a good stand-in for "no connection": the app keeps
working from its cache and queues changes until it is back.

## Checks

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
pnpm --dir web check       # types, and every language has every string
pnpm --dir web test        # unit tests (amounts, helpers, attendance, slips, deliveries)
docker build -f deploy/Dockerfile -t dennoly:test .   # the release image
```

The image can be checked the same way: run it on a spare port and point
`scripts/smoke.sh` and `scripts/pentest.sh` at it.

## Gotchas

- After editing a `.svelte.ts` store, restart the dev server if something
  looks stuck: hot reloading can leave two copies of a module's state.
- Amounts in the API are paise; `formatMoney` and `parseAmount` convert.
- Git for Windows ships GNU grep 3.0, which crashes on `grep -iF`. The test
  scripts avoid it; keep it that way.

## Conventions

- The month-end rules are in [PLAN.md](PLAN.md); they live in `dennoly-core` as
  pure functions, each case with a test.
- The app icons come from `web/scripts/make-icons.py` (one mark, drawn the same
  way in `Logo.svelte`).
- Money is integer paise everywhere (`i64` in Rust, `number` in TypeScript). Never floats.
- Moments in time are stored as milliseconds since 1970 (`INTEGER`); dates as `YYYY-MM-DD` text.
- IDs are UUIDs (text), so the app can create them offline.
- Every user-facing string goes through `t()`; English in `web/src/lib/i18n/en.ts` is the source of truth.
- Icons are Lucide (ISC licence).
- Work on a branch per feature, merge into main with `--no-ff` once tests pass.
