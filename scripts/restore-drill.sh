#!/usr/bin/env bash
# A real restore, without touching the running Dennoly:
#   1. takes a backup through the admin API and downloads it,
#   2. starts a second Dennoly on that file, on another port,
#   3. signs in to both and checks they hold the same family.
#
#   scripts/restore-drill.sh [base-url] [admin-user] [admin-password]
# Needs a built server: DENNOLY_BIN (default target/release/dennoly, then
# target-prod/debug/dennoly). Run it against the sandbox, or your own
# server when you want proof that its backups restore.
set -euo pipefail

BASE="${1:-http://127.0.0.1:8891}"
USER_NAME="${2:-asha}"
PASS="${3:-longenough1}"
PORT="${DRILL_PORT:-8899}"
WORK="$(mktemp -d)"
LIVE="$WORK/live.jar"; COPY="$WORK/copy.jar"
export PYTHONUTF8=1
cd "$(dirname "$0")/.."

BIN="${DENNOLY_BIN:-}"
for b in target/release/dennoly target/release/dennoly.exe target-prod/debug/dennoly target-prod/debug/dennoly.exe; do
  [ -z "$BIN" ] && [ -x "$b" ] && BIN="$b"
done
[ -n "$BIN" ] || { echo "Build the server first (cargo build --release -p dennoly-server) or set DENNOLY_BIN."; exit 2; }

say() { printf '\n== %s\n' "$1"; }
login() { curl -sf -c "$1" -H 'content-type: application/json' -d "{\"username\":\"$USER_NAME\",\"password\":\"$PASS\"}" "$2/api/auth/login" > /dev/null; }
fingerprint() { # what the family has, as one line per kind of thing
  local jar=$1 base=$2
  {
    curl -sf -b "$jar" "$base/api/me" | python -c "import sys,json; d=json.load(sys.stdin); print('family', repr(d['household']), d['currency'])"
    curl -sf -b "$jar" "$base/api/members" | python -c "import sys,json; print('members', sorted(m['username'] for m in json.load(sys.stdin)))"
    curl -sf -b "$jar" "$base/api/helpers?month=$(date +%Y-%m)" | python -c "import sys,json; print('helpers', sorted((h['name'], h['terms']['amount'], h['terms']['from_month']) for h in json.load(sys.stdin)))"
    curl -sf -b "$jar" "$base/api/attendance?month=$(date +%Y-%m)" | python -c "import sys,json; print('days marked this month', sorted((m['date'], m['kind']) for m in json.load(sys.stdin)))"
    for m in $(python -c "import datetime as d; t=d.date.today().replace(day=1); print((t-d.timedelta(days=1)).strftime('%Y-%m'), t.strftime('%Y-%m'))"); do
      curl -sf -b "$jar" "$base/api/slips?month=$m" | python -c "import sys,json; ss=json.load(sys.stdin); print('slips $m', sorted((s['slip']['total'], s['payout'] and (s['payout']['amount'], s['payout']['paid_on'])) for s in ss))"
      curl -sf -b "$jar" "$base/api/bills?month=$m" | python -c "import sys,json; ds=json.load(sys.stdin); print('bills $m', sorted((d['name'], d['bill']['total'], d['payment'] and d['payment']['amount']) for d in ds))"
    done
    curl -sf -b "$jar" "$base/api/helpers?month=$(date +%Y-%m)" | python -c "import sys,json; print('expected this month Rs {:,.0f}'.format(sum(h['estimate']['amount'] for h in json.load(sys.stdin))/100))"
  }
}

say "1. Take a backup of $BASE and download it"
login "$LIVE" "$BASE"
NAME=$(curl -sf -b "$LIVE" -X POST -H 'content-type: application/json' -d '{}' "$BASE/api/admin/backups" | python -c "import sys,json; print(json.load(sys.stdin)['name'])")
mkdir -p "$WORK/restored"
curl -sf -b "$LIVE" -o "$WORK/restored/dennoly.db" "$BASE/api/admin/backups/$NAME"
echo "   $NAME, $(wc -c < "$WORK/restored/dennoly.db") bytes"
fingerprint "$LIVE" "$BASE" > "$WORK/live.txt"

say "2. Start a second Dennoly from that file, on port $PORT"
DENNOLY_DATA_DIR="$WORK/restored" DENNOLY_BIND="127.0.0.1:$PORT" DENNOLY_BACKUP_HOURS=0 DENNOLY_WEB_DIR= "$BIN" > "$WORK/server.log" 2>&1 &
PID=$!
trap 'kill $PID 2>/dev/null || true' EXIT
for _ in $(seq 1 50); do curl -sf "http://127.0.0.1:$PORT/api/health" > /dev/null && break; sleep 0.2; done
curl -sf "http://127.0.0.1:$PORT/api/health" > /dev/null || { cat "$WORK/server.log"; exit 1; }
echo "   running (pid $PID)"

say "3. Sign in to the copy with the same password and compare"
login "$COPY" "http://127.0.0.1:$PORT" || { echo "   could not sign in to the restored copy"; exit 1; }
fingerprint "$COPY" "http://127.0.0.1:$PORT" > "$WORK/copy.txt"
sed 's/^/   /' "$WORK/copy.txt"
if diff -u "$WORK/live.txt" "$WORK/copy.txt"; then
  printf '\nRESTORE OK: the backup holds the same family, members, helpers, attendance, money, paid slips and delivery bills.\n'
else
  printf '\nRESTORE DIFFERS (see above). Something changed between the backup and the check, or the backup is wrong.\n'
  exit 1
fi
