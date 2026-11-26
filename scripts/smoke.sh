#!/usr/bin/env bash
# End-to-end API test against a running Dennoly with an EMPTY database.
#   scripts/smoke.sh [base-url]
# Uses the sandbox by default (scripts/reset-test.sh wipes it).
set -euo pipefail

BASE="${1:-http://127.0.0.1:8891}"
WORK="$(mktemp -d)"
ADMIN="$WORK/admin.jar"
MEMBER="$WORK/member.jar"
ANON="$WORK/anon.jar"
pass=0
export PYTHONUTF8=1

ok() { pass=$((pass + 1)); printf '  ok  %s\n' "$1"; }
fail() { printf '  FAIL %s\n' "$1"; exit 1; }
uuid() { python -c "import uuid; print(uuid.uuid4())"; }
jget() { python -c "import sys,json; d=json.load(sys.stdin); print(eval('d'+sys.argv[1]))" "$1"; }
# call <jar> <method> <path> [json] -> body, then a last line with the HTTP code
call() {
  local jar=$1 method=$2 path=$3 body=${4:-}
  if [ -n "$body" ]; then
    curl -s -w '\n%{http_code}' -b "$jar" -c "$jar" -X "$method" -H 'content-type: application/json' -d "$body" "$BASE$path"
  else
    curl -s -w '\n%{http_code}' -b "$jar" -c "$jar" -X "$method" "$BASE$path"
  fi
}
code_of() { local out; out=$(call "$@"); printf '%s' "${out##*$'\n'}"; }
api() { # api <jar> <method> <path> [json] -> body; fails on non-2xx
  local out code
  out=$(call "$@"); code=${out##*$'\n'}; out=${out%$'\n'*}
  [[ $code == 2* ]] || { echo "  HTTP $code from $2 $3: $out" >&2; return 1; }
  printf '%s' "$out"
}
expect() { # expect <code> <label> <call args...>
  local want=$1 label=$2; shift 2
  local got; got=$(code_of "$@")
  [ "$got" = "$want" ] || fail "$label: wanted HTTP $want, got $got"
  ok "$label"
}

echo "Dennoly smoke test against $BASE"
[ "$(curl -sf "$BASE/api/health" | jget "['status']")" = "ok" ] || fail "health"
[ "$(curl -sf "$BASE/api/setup" | jget "['needs_setup']")" = "True" ] || fail "server must be fresh"
ok "fresh server needs setup"

# --- accounts -----------------------------------------------------------------
expect 400 "setup refuses a short password" "$ADMIN" POST /api/setup '{"username":"asha","display_name":"Asha","password":"short"}'
expect 400 "setup refuses a bad username" "$ADMIN" POST /api/setup '{"username":"a b","display_name":"Asha","password":"longenough1"}'
ME=$(api "$ADMIN" POST /api/setup '{"username":"Asha","display_name":"Asha Kulkarni","password":"longenough1","locale":"mr","household":"  The   Kulkarnis "}')
[ "$(echo "$ME" | jget "['role']")" = "admin" ] && [ "$(echo "$ME" | jget "['username']")" = "asha" ] || fail "setup creates the admin"
[ "$(echo "$ME" | jget "['household']")" = "The Kulkarnis" ] && [ "$(echo "$ME" | jget "['locale']")" = "mr" ] || fail "household and language"
[ "$(echo "$ME" | jget "['currency']")" = "INR" ] || fail "currency defaults to INR"
[ "$(echo "$ME" | jget "['tour_seen']")" = "False" ] && [ "$(echo "$ME" | jget "['checklist_hidden']")" = "False" ] || fail "a new admin gets the tour and the checklist"
ok "a new admin is shown the welcome tour and the getting-started checklist"
ok "setup creates the admin with family name, language and currency"
expect 409 "a second setup is refused" "$ANON" POST /api/setup '{"username":"evil","display_name":"Evil","password":"longenough1"}'
[ "$(curl -sf "$BASE/api/setup" | jget "['needs_setup']")" = "False" ] || fail "setup done"

expect 400 "wrong password" "$ANON" POST /api/auth/login '{"username":"asha","password":"nope-nope"}'
expect 400 "unknown user gets the same answer" "$ANON" POST /api/auth/login '{"username":"ghost","password":"nope-nope"}'
expect 200 "sign in is case-insensitive for the username" "$ANON" POST /api/auth/login '{"username":"ASHA","password":"longenough1"}'
expect 200 "sign out" "$ANON" POST /api/auth/logout
expect 401 "signed out session no longer works" "$ANON" GET /api/me

OUT=$(api "$ADMIN" PATCH /api/me '{"display_name":"Asha K","locale":"hi","theme":"saffron"}')
[ "$(echo "$OUT" | jget "['display_name']")" = "Asha K" ] && [ "$(echo "$OUT" | jget "['theme']")" = "saffron" ] || fail "profile update"
ok "profile: name, language and theme"
expect 400 "unknown theme refused" "$ADMIN" PATCH /api/me '{"theme":"neon"}'
[ "$(api "$ADMIN" PATCH /api/me '{"tour_seen":true}' | jget "['tour_seen']")" = "True" ] || fail "tour seen"
[ "$(api "$ADMIN" PATCH /api/me '{"checklist_hidden":true}' | jget "['checklist_hidden']")" = "True" ] || fail "checklist hidden"
[ "$(api "$ADMIN" PATCH /api/me '{"tour_seen":false}' | jget "['tour_seen']")" = "False" ] || fail "tour again"
api "$ADMIN" PATCH /api/me '{"tour_seen":true}' > /dev/null
ok "the tour can be finished and shown again, the checklist put away"
P=$(api "$ADMIN" GET /api/me/progress)
[ "$(echo "$P" | jget "['members']")" = "1" ] || fail "progress: $P"
ok "getting-started progress starts at nothing"
expect 400 "unknown language refused" "$ADMIN" PATCH /api/me '{"locale":"fr"}'

ROHAN=$(api "$ADMIN" POST /api/admin/users '{"username":"rohan","display_name":"Rohan","password":"rohanpass1"}' | jget "['id']")
expect 409 "duplicate username refused" "$ADMIN" POST /api/admin/users '{"username":"Rohan","display_name":"Other","password":"rohanpass1"}'
api "$MEMBER" POST /api/auth/login '{"username":"rohan","password":"rohanpass1"}' > /dev/null
ok "admin adds a member who can sign in"
expect 403 "a member cannot list accounts" "$MEMBER" GET /api/admin/users
expect 403 "a member cannot add accounts" "$MEMBER" POST /api/admin/users '{"username":"x2","display_name":"x","password":"longenough1"}'
expect 403 "a member cannot change settings" "$MEMBER" PATCH /api/admin/settings '{"household":"Hacked"}'
[ "$(api "$MEMBER" GET /api/members | jget ".__len__()")" = "2" ] || fail "members list"
ok "everyone sees the family's members"

expect 400 "admin cannot demote themself" "$ADMIN" PATCH "/api/admin/users/$(echo "$ME" | jget "['id']")" '{"role":"member"}'
expect 400 "the last admin cannot be deleted by themself" "$ADMIN" DELETE "/api/admin/users/$(echo "$ME" | jget "['id']")"
api "$ADMIN" PATCH "/api/admin/users/$ROHAN" '{"disabled":true}' > /dev/null
expect 401 "disabling a member ends their session" "$MEMBER" GET /api/me
expect 400 "a disabled member cannot sign in" "$MEMBER" POST /api/auth/login '{"username":"rohan","password":"rohanpass1"}'
api "$ADMIN" PATCH "/api/admin/users/$ROHAN" '{"disabled":false,"password":"newrohanpass"}' > /dev/null
expect 200 "admin re-enables and resets the password" "$MEMBER" POST /api/auth/login '{"username":"rohan","password":"newrohanpass"}'

expect 400 "password change needs the current password" "$MEMBER" POST /api/me/password '{"current":"wrong-wrong","new":"another-pass1"}'
expect 200 "password change" "$MEMBER" POST /api/me/password '{"current":"newrohanpass","new":"another-pass1"}'
expect 200 "the session that changed it stays signed in" "$MEMBER" GET /api/me

api "$ADMIN" PATCH /api/admin/settings '{"household":"Kulkarni family"}' > /dev/null
[ "$(api "$MEMBER" GET /api/me | jget "['household']")" = "Kulkarni family" ] || fail "household rename"
ok "admin renames the family"
expect 404 "unknown API path is a JSON 404" "$ADMIN" GET /api/nope

# --- helpers --------------------------------------------------------------------
MAID=$(uuid)
MAID_BODY='{"name":"  Sunita   tai ","work":"maid","phone":"98765 43210","start_date":"2025-03-01","note":"Comes at 7","terms":{"pay_kind":"monthly","amount":600000,"week_offs":64,"paid_leaves":2}}'
expect 403 "a member cannot add a helper" "$MEMBER" PUT "/api/helpers/$MAID" "$MAID_BODY"
H=$(api "$ADMIN" PUT "/api/helpers/$MAID" "$MAID_BODY")
echo "$H" | python -c "
import sys,json; h=json.load(sys.stdin)
assert h['name']=='Sunita tai' and h['work']=='maid' and h['phone']=='919876543210', h
assert h['terms']['from_month']=='2025-03' and h['terms']['amount']==600000 and h['terms']['week_offs']==64, h['terms']
assert len(h['history'])==1 and h['active'] and h['color'].startswith('#')
" || fail "add a helper: $H"
ok "admin adds a helper; name tidied, phone ready for WhatsApp"
api "$ADMIN" PUT "/api/helpers/$MAID" "$MAID_BODY" > /dev/null
[ "$(api "$MEMBER" GET /api/helpers | jget ".__len__()")" = "1" ] || fail "retry duplicated"
ok "sending the same helper twice (a retry) does not add them twice"
[ "$(api "$ADMIN" GET /api/me/progress | jget "['helpers']")" = "1" ] || fail "progress helpers"
ok "the checklist counts helpers"

bad_helper() { expect 400 "$1" "$ADMIN" PUT "/api/helpers/$(uuid)" "$2"; }
T='"terms":{"pay_kind":"monthly","amount":500000,"week_offs":64,"paid_leaves":2}'
LONG=$(printf 'a%.0s' $(seq 1 61))
bad_helper "a new helper needs their pay" '{"name":"Raju","work":"driver","start_date":"2026-01-01"}'
bad_helper "unknown kind of work" "{\"name\":\"Raju\",\"work\":\"butler\",\"start_date\":\"2026-01-01\",$T}"
bad_helper "an empty name" "{\"name\":\"   \",\"work\":\"driver\",\"start_date\":\"2026-01-01\",$T}"
bad_helper "a name that is far too long" "{\"name\":\"$LONG\",\"work\":\"driver\",\"start_date\":\"2026-01-01\",$T}"
bad_helper "a phone number that is not one" "{\"name\":\"Raju\",\"work\":\"driver\",\"phone\":\"call me\",\"start_date\":\"2026-01-01\",$T}"
bad_helper "30 February" "{\"name\":\"Raju\",\"work\":\"driver\",\"start_date\":\"2026-02-30\",$T}"
bad_helper "a year from long ago" "{\"name\":\"Raju\",\"work\":\"driver\",\"start_date\":\"1066-10-14\",$T}"
bad_helper "leaving before joining" "{\"name\":\"Raju\",\"work\":\"driver\",\"start_date\":\"2026-03-01\",\"end_date\":\"2026-02-01\",$T}"
bad_helper "every day a week off" '{"name":"Raju","work":"driver","start_date":"2026-01-01","terms":{"pay_kind":"monthly","amount":500000,"week_offs":127}}'
bad_helper "no pay" '{"name":"Raju","work":"driver","start_date":"2026-01-01","terms":{"pay_kind":"monthly","amount":0}}'
bad_helper "too many paid leaves" '{"name":"Raju","work":"driver","start_date":"2026-01-01","terms":{"pay_kind":"monthly","amount":500000,"paid_leaves":11}}'
bad_helper "paid leaves on pay per visit" '{"name":"Raju","work":"cleaner","start_date":"2026-01-01","terms":{"pay_kind":"per_visit","amount":30000,"paid_leaves":2}}'
bad_helper "an unknown kind of pay" '{"name":"Raju","work":"driver","start_date":"2026-01-01","terms":{"pay_kind":"daily","amount":30000}}'
[ "$(api "$ADMIN" GET /api/helpers | jget ".__len__()")" = "1" ] || fail "a refused helper was saved"
ok "none of the refused helpers was saved"

# November 2026 has 30 days and five Sundays.
E=$(api "$MEMBER" GET "/api/helpers?month=2026-11" | jget "[0]['estimate']")
[ "$E" = "{'employed_days': 30, 'working_days': 25, 'amount': 600000}" ] || fail "estimate $E"
ok "a month's estimate: 30 days with the family, 25 working days, the full salary"
expect 400 "a month that is not one" "$MEMBER" GET "/api/helpers?month=2026-13"

# A raise from April 2026.
RAISE='{"pay_kind":"monthly","amount":700000,"week_offs":64,"paid_leaves":2}'
expect 403 "a member cannot change pay" "$MEMBER" PUT "/api/helpers/$MAID/terms/2026-04" "$RAISE"
api "$ADMIN" PUT "/api/helpers/$MAID/terms/2026-04" "$RAISE" > /dev/null
[ "$(api "$MEMBER" GET "/api/helpers/$MAID?month=2026-03" | jget "['terms']['amount']")" = "600000" ] || fail "March pay"
[ "$(api "$MEMBER" GET "/api/helpers/$MAID?month=2026-11" | jget "['terms']['amount']")" = "700000" ] || fail "November pay"
[ "$(api "$MEMBER" GET "/api/helpers/$MAID" | jget "['history'].__len__()")" = "2" ] || fail "history"
ok "a raise applies from its month; earlier months keep the old pay"
expect 400 "a pay change before they joined" "$ADMIN" PUT "/api/helpers/$MAID/terms/2025-01" "$RAISE"
expect 400 "the pay they started on cannot be removed" "$ADMIN" DELETE "/api/helpers/$MAID/terms/2025-03"
expect 404 "no pay change to undo in that month" "$ADMIN" DELETE "/api/helpers/$MAID/terms/2026-07"
expect 404 "pay for a helper who does not exist" "$ADMIN" PUT "/api/helpers/$(uuid)/terms/2026-04" "$RAISE"
api "$ADMIN" PUT "/api/helpers/$MAID/terms/2026-08" "$RAISE" > /dev/null
api "$ADMIN" DELETE "/api/helpers/$MAID/terms/2026-08" > /dev/null
[ "$(api "$MEMBER" GET "/api/helpers/$MAID" | jget "['history'].__len__()")" = "2" ] || fail "undo pay change"
ok "a pay change can be undone"

# She actually joined in May 2026: the raise from April is the pay she joined on.
MOVED=$(echo "$MAID_BODY" | python -c "import sys,json; b=json.load(sys.stdin); b['start_date']='2026-05-10'; del b['terms']; print(json.dumps(b))")
api "$ADMIN" PUT "/api/helpers/$MAID" "$MOVED" | python -c "
import sys,json; h=json.load(sys.stdin)['history']
assert [(t['from_month'],t['amount']) for t in h]==[('2026-05',700000)], h
" || fail "start date moved later"
ok "moving the start date later keeps the pay that applied then"
MOVED=$(echo "$MOVED" | python -c "import sys,json; b=json.load(sys.stdin); b['start_date']='2024-12-01'; print(json.dumps(b))")
api "$ADMIN" PUT "/api/helpers/$MAID" "$MOVED" | python -c "
import sys,json; h=json.load(sys.stdin)['history']
assert [(t['from_month'],t['amount']) for t in h]==[('2024-12',700000)], h
" || fail "start date moved earlier"
ok "moving it earlier moves the first pay with it"
EDIT=$(echo "$MOVED" | python -c "import sys,json; b=json.load(sys.stdin); b['terms']={'pay_kind':'monthly','amount':650000,'week_offs':64,'paid_leaves':3}; print(json.dumps(b))")
[ "$(api "$ADMIN" PUT "/api/helpers/$MAID" "$EDIT" | jget "['history'][0]['paid_leaves']")" = "3" ] || fail "edit first terms"
ok "editing a helper can correct the pay they started on"

# A cleaner paid per visit, joined mid-November (Sundays off): 13 visits.
CLEANER=$(uuid)
api "$ADMIN" PUT "/api/helpers/$CLEANER" '{"name":"Ramesh","work":"cleaner","start_date":"2026-11-16","terms":{"pay_kind":"per_visit","amount":30000,"week_offs":64}}' > /dev/null
[ "$(api "$MEMBER" GET "/api/helpers/$CLEANER?month=2026-11" | jget "['estimate']['amount']")" = "390000" ] || fail "per visit estimate"
[ "$(api "$MEMBER" GET "/api/helpers/$CLEANER?month=2026-10" | jget "['active']")" = "False" ] || fail "before joining"
ok "pay per visit: 13 visits in the second half of November; not active before joining"
# A driver who left at the end of October.
DRIVER=$(uuid)
api "$ADMIN" PUT "/api/helpers/$DRIVER" '{"name":"Anil","work":"driver","start_date":"2026-01-01","end_date":"2026-10-31","terms":{"pay_kind":"monthly","amount":1500000,"week_offs":64,"paid_leaves":2}}' > /dev/null
api "$MEMBER" GET "/api/helpers?month=2026-11" | python -c "
import sys,json; hs=json.load(sys.stdin)
assert [h['name'] for h in hs]==['Ramesh','Sunita tai','Anil'], [h['name'] for h in hs]
assert hs[-1]['active'] is False and hs[-1]['estimate']['amount']==0
" || fail "left helper"
ok "a helper who left is listed last, with nothing due"
expect 400 "a pay change after they left" "$ADMIN" PUT "/api/helpers/$DRIVER/terms/2026-11" "$RAISE"

expect 403 "a member cannot remove a helper" "$MEMBER" DELETE "/api/helpers/$DRIVER"
expect 200 "admin removes a helper added by mistake" "$ADMIN" DELETE "/api/helpers/$DRIVER"
expect 404 "and they are gone" "$MEMBER" GET "/api/helpers/$DRIVER"
expect 400 "a helper id that is not a UUID" "$MEMBER" GET /api/helpers/not-a-uuid

# --- attendance -------------------------------------------------------------------
# Sunita: monthly, Sundays off, 3 paid leaves (from the edits above); November 2026.
mark() { api "$1" PUT "/api/helpers/$MAID/days/$2" "{\"kind\":\"$3\"}" > /dev/null; }
mark "$MEMBER" 2026-11-03 absent
mark "$MEMBER" 2026-11-04 absent
mark "$ADMIN" 2026-11-14 half
mark "$ADMIN" 2026-11-20 absent
mark "$ADMIN" 2026-11-21 absent
mark "$MEMBER" 2026-11-22 extra
ok "anyone in the family marks a day: absent, half day, extra"
D=$(api "$MEMBER" GET "/api/helpers/$MAID?month=2026-11" | jget "['days']")
echo "$D" | python -c "
import sys,ast; d=ast.literal_eval(sys.stdin.read())
assert (d['absent'],d['half'],d['extra'])==(4,1,1), d
assert (d['leave_halves'],d['paid_halves'],d['unpaid_halves'])==(9,6,3), d
assert d['working_days']==25 and d['visit_halves']==50-9+2, d
" || fail "month days $D"
ok "4½ days of leave, 3 paid, 1½ unpaid; the Sunday visit counts as extra"
mark "$ADMIN" 2026-11-20 half
[ "$(api "$MEMBER" GET "/api/helpers/$MAID?month=2026-11" | jget "['days']['leave_halves']")" = "8" ] || fail "change a mark"
ok "marking a day again changes it"
expect 200 "back to a normal day" "$MEMBER" DELETE "/api/helpers/$MAID/days/2026-11-21"
expect 200 "clearing it again is fine (a retry)" "$MEMBER" DELETE "/api/helpers/$MAID/days/2026-11-21"
[ "$(api "$MEMBER" GET "/api/helpers/$MAID?month=2026-11" | jget "['days']['absent']")" = "2" ] || fail "cleared"
ok "a cleared day counts as present"
api "$MEMBER" GET "/api/attendance?month=2026-11" | python -c "
import sys,json; m=json.load(sys.stdin)
assert [x['date'] for x in m]==['2026-11-03','2026-11-04','2026-11-14','2026-11-20','2026-11-22'], m
assert m[0]['kind']=='absent' and m[0]['marked_by'] and m[2]['kind']=='half'
" || fail "attendance list"
[ "$(api "$MEMBER" GET "/api/attendance?month=2026-10" | jget ".__len__()")" = "0" ] || fail "other month"
ok "the month's marks, in order, with who marked them"
api "$ADMIN" PUT "/api/helpers/$MAID/days/2026-11-05" '{"kind":"absent","note":"  Fever  "}' | python -c "
import sys,json; assert json.load(sys.stdin)['note']=='Fever'" || fail "note"
ok "a day can carry a note"
expect 400 "absent on a week off" "$MEMBER" PUT "/api/helpers/$MAID/days/2026-11-15" '{"kind":"absent"}'
expect 400 "a half day on a week off" "$MEMBER" PUT "/api/helpers/$MAID/days/2026-11-15" '{"kind":"half"}'
expect 200 "but coming on a week off is an extra" "$MEMBER" PUT "/api/helpers/$MAID/days/2026-11-15" '{"kind":"extra"}'
expect 400 "an unknown kind of day" "$MEMBER" PUT "/api/helpers/$MAID/days/2026-11-06" '{"kind":"present"}'
expect 400 "a day that is not a date" "$MEMBER" PUT "/api/helpers/$MAID/days/2026-02-30" '{"kind":"absent"}'
expect 400 "before they joined" "$MEMBER" PUT "/api/helpers/$MAID/days/2024-01-02" '{"kind":"absent"}'
expect 400 "more than 90 days ahead" "$MEMBER" PUT "/api/helpers/$MAID/days/$(python -c "import datetime; print(datetime.date.today()+datetime.timedelta(days=120))")" '{"kind":"absent"}'
expect 200 "leave told in advance" "$MEMBER" PUT "/api/helpers/$MAID/days/$(python -c "
import datetime; d=datetime.date.today()+datetime.timedelta(days=10)
while d.weekday()==6: d+=datetime.timedelta(days=1)
print(d)")" '{"kind":"absent"}'
expect 404 "a helper who does not exist" "$MEMBER" PUT "/api/helpers/$(uuid)/days/2026-11-03" '{"kind":"absent"}'
expect 400 "a note far too long" "$MEMBER" PUT "/api/helpers/$MAID/days/2026-11-06" "{\"kind\":\"absent\",\"note\":\"$(printf 'n%.0s' $(seq 1 201))\"}"
# Ramesh the cleaner (per visit, from 16 November, Sundays off): 13 visits, less one.
api "$MEMBER" PUT "/api/helpers/$CLEANER/days/2026-11-17" '{"kind":"absent"}' > /dev/null
[ "$(api "$MEMBER" GET "/api/helpers/$CLEANER?month=2026-11" | jget "['days']['visit_halves']")" = "24" ] || fail "visits"
ok "pay per visit: a missed visit is one fewer"
expect 400 "a day before the cleaner started" "$MEMBER" PUT "/api/helpers/$CLEANER/days/2026-11-10" '{"kind":"absent"}'
# A pay change that moves the week off to Monday from December: old marks stay as they were.
api "$ADMIN" PUT "/api/helpers/$CLEANER/terms/2026-12" '{"pay_kind":"per_visit","amount":30000,"week_offs":1}' > /dev/null
expect 400 "absent on the new week off" "$MEMBER" PUT "/api/helpers/$CLEANER/days/2026-12-07" '{"kind":"absent"}'
expect 200 "absent on what used to be the week off" "$MEMBER" PUT "/api/helpers/$CLEANER/days/2026-12-06" '{"kind":"absent"}'
[ "$(api "$MEMBER" GET "/api/helpers/$CLEANER?month=2026-11" | jget "['days']['absent']")" = "1" ] || fail "november unchanged"
ok "a new week off applies from its month; November is counted as before"

# --- money and slips -------------------------------------------------------------
# Meena: ₹6,000 a month, Sundays off, 2 paid leaves. November 2026 (30 days): the README example.
MEENA=$(uuid)
api "$ADMIN" PUT "/api/helpers/$MEENA" '{"name":"Meena","work":"maid","start_date":"2025-03-01","terms":{"pay_kind":"monthly","amount":600000,"week_offs":64,"paid_leaves":2}}' > /dev/null
for d in 03 04 20; do api "$MEMBER" PUT "/api/helpers/$MEENA/days/2026-11-$d" '{"kind":"absent"}' > /dev/null; done
api "$MEMBER" PUT "/api/helpers/$MEENA/days/2026-11-14" '{"kind":"half"}' > /dev/null
ADV=$(uuid)
expect 403 "a member cannot give an advance" "$MEMBER" PUT "/api/helpers/$MEENA/money/$ADV" '{"kind":"advance","date":"2026-11-12","amount":100000}'
api "$ADMIN" PUT "/api/helpers/$MEENA/money/$ADV" '{"kind":"advance","date":"2026-11-12","amount":100000,"note":"School fees"}' > /dev/null
slip() { api "$MEMBER" GET "/api/helpers/$MEENA/slip?month=${1:-2026-11}"; }
slip | python -c "
import sys,json; s=json.load(sys.stdin)['slip']
assert s['base']==600000 and s['leave_deduction']==30000, s
assert [(r['kind'],r['amount'],r['remaining']) for r in s['recoveries']]==[('advance',100000,0)], s['recoveries']
assert s['total']==470000 and s['rounding']==0, s
assert s['days']['unpaid_halves']==3
" || fail "the README slip: $(slip)"
ok "the README's slip: ₹6,000, 1½ unpaid days (₹300), a ₹1,000 advance: ₹4,700"

LOAN=$(uuid)
api "$ADMIN" PUT "/api/helpers/$MEENA/money/$LOAN" '{"kind":"loan","date":"2026-09-05","amount":1000000,"instalment":300000,"note":"Phone"}' > /dev/null
[ "$(slip | jget "['slip']['total']")" = "170000" ] || fail "loan instalment"
[ "$(slip 2026-12 | jget "['slip']['recoveries'][0]['amount']")" = "100000" ] || fail "last instalment"
api "$MEMBER" GET "/api/helpers/$MEENA/money" | python -c "
import sys,json; l=[m for m in json.load(sys.stdin) if m['kind']=='loan'][0]
assert l['remaining']==100000 and l['last_month']=='2026-12', l
" || fail "loan list"
ok "a ₹10,000 loan at ₹3,000 a month from September: ₹3,000 off November, ₹1,000 left for December"
BONUS=$(uuid)
api "$ADMIN" PUT "/api/helpers/$MEENA/money/$BONUS" '{"kind":"bonus","date":"2026-11-08","amount":300000,"note":"Diwali"}' > /dev/null
[ "$(slip | jget "['slip']['total']")" = "470000" ] || fail "bonus"
ok "a Diwali bonus is added to its month"

bad_money() { expect 400 "$1" "$ADMIN" PUT "/api/helpers/$MEENA/money/$(uuid)" "$2"; }
bad_money "a loan needs an instalment" '{"kind":"loan","date":"2026-11-01","amount":100000}'
bad_money "an instalment above the loan" '{"kind":"loan","date":"2026-11-01","amount":100000,"instalment":200000}'
bad_money "a loan over more than 10 years" '{"kind":"loan","date":"2026-11-01","amount":100000000,"instalment":10000}'
bad_money "counting before it was given" '{"kind":"advance","date":"2026-11-10","amount":100000,"month":"2026-10"}'
bad_money "counting more than a year later" '{"kind":"advance","date":"2026-11-10","amount":100000,"month":"2028-01"}'
bad_money "an unknown kind of money" '{"kind":"gift","date":"2026-11-10","amount":100000}'
bad_money "no amount" '{"kind":"bonus","date":"2026-11-10","amount":0}'
bad_money "before they joined" '{"kind":"bonus","date":"2025-01-10","amount":100000}'
bad_money "a date that is not one" '{"kind":"bonus","date":"2026-13-01","amount":100000}'
expect 400 "a slip for a month before they joined" "$MEMBER" GET "/api/helpers/$MEENA/slip?month=2024-01"

# Paying November locks it.
TODAY=$(date +%Y-%m-%d)
expect 403 "a member cannot mark a month paid" "$MEMBER" PUT "/api/helpers/$MEENA/payouts/2026-11" "{\"paid_on\":\"$TODAY\",\"method\":\"upi\"}"
expect 400 "an unknown way of paying" "$ADMIN" PUT "/api/helpers/$MEENA/payouts/2026-11" "{\"paid_on\":\"$TODAY\",\"method\":\"cheque\"}"
expect 400 "paid on a day in the future" "$ADMIN" PUT "/api/helpers/$MEENA/payouts/2026-11" '{"paid_on":"2099-01-01","method":"upi"}'
expect 400 "paid before the month began" "$ADMIN" PUT "/api/helpers/$MEENA/payouts/2026-11" '{"paid_on":"2026-10-31","method":"upi"}'
expect 400 "a month that has not started" "$ADMIN" PUT "/api/helpers/$MEENA/payouts/2099-01" "{\"paid_on\":\"$TODAY\",\"method\":\"upi\"}"
P=$(api "$ADMIN" PUT "/api/helpers/$MEENA/payouts/2026-11" "{\"paid_on\":\"$TODAY\",\"method\":\"upi\"}")
echo "$P" | python -c "
import sys,json; p=json.load(sys.stdin)
assert p['payout']['amount']==470000 and p['payout']['method']=='upi' and p['payout']['carried'] is None, p['payout']
assert p['slip']['total']==470000
" || fail "pay: $P"
ok "admin marks November paid: ₹4,700 by UPI"
expect 409 "a month is paid once" "$ADMIN" PUT "/api/helpers/$MEENA/payouts/2026-11" "{\"paid_on\":\"$TODAY\",\"method\":\"upi\"}"
expect 409 "a paid month's attendance is locked" "$MEMBER" PUT "/api/helpers/$MEENA/days/2026-11-05" '{"kind":"absent"}'
expect 409 "and cannot be cleared" "$MEMBER" DELETE "/api/helpers/$MEENA/days/2026-11-03"
expect 409 "a pay change into a paid month" "$ADMIN" PUT "/api/helpers/$MEENA/terms/2026-11" '{"pay_kind":"monthly","amount":900000}'
expect 409 "a bonus in a paid month" "$ADMIN" PUT "/api/helpers/$MEENA/money/$(uuid)" '{"kind":"bonus","date":"2026-11-20","amount":100000}'
expect 409 "removing an advance taken back in a paid month" "$ADMIN" DELETE "/api/helpers/$MEENA/money/$ADV"
expect 409 "changing a loan that was being repaid" "$ADMIN" PUT "/api/helpers/$MEENA/money/$LOAN" '{"kind":"loan","date":"2026-09-05","amount":1200000,"instalment":300000}'
expect 200 "but its note can change" "$ADMIN" PUT "/api/helpers/$MEENA/money/$LOAN" '{"kind":"loan","date":"2026-09-05","amount":1000000,"instalment":300000,"note":"New phone"}'
expect 409 "moving the start date into a paid month" "$ADMIN" PUT "/api/helpers/$MEENA" '{"name":"Meena","work":"maid","start_date":"2026-11-10"}'
expect 409 "an end date inside a paid month" "$ADMIN" PUT "/api/helpers/$MEENA" '{"name":"Meena","work":"maid","start_date":"2025-03-01","end_date":"2026-11-20"}'
expect 200 "a new name is fine" "$ADMIN" PUT "/api/helpers/$MEENA" '{"name":"Meena tai","work":"maid","start_date":"2025-03-01"}'
expect 200 "December is still open" "$MEMBER" PUT "/api/helpers/$MEENA/days/2026-12-01" '{"kind":"half"}'
[ "$(slip | jget "['slip']['total']")" = "470000" ] && [ "$(slip | jget "['payout']['amount']")" = "470000" ] || fail "stored slip"
ok "the paid slip stays exactly as it was paid"
api "$MEMBER" GET "/api/slips?month=2026-11" | python -c "
import sys,json; ss=json.load(sys.stdin)
m=[s for s in ss if s['helper_id']=='$MEENA'][0]; assert m['payout']['amount']==470000
assert all(s['payout'] is None for s in ss if s['helper_id']!='$MEENA')
" || fail "month slips"
ok "the month's slips, paid and not"

expect 403 "a member cannot reopen a month" "$MEMBER" DELETE "/api/helpers/$MEENA/payouts/2026-11"
[ "$(api "$ADMIN" DELETE "/api/helpers/$MEENA/payouts/2026-11" | jget "['payout']")" = "None" ] || fail "reopen"
expect 200 "a reopened month can change again" "$MEMBER" PUT "/api/helpers/$MEENA/days/2026-11-05" '{"kind":"absent"}'
[ "$(slip | jget "['slip']['total']")" = "450000" ] || fail "after reopening"
ok "reopened: one more unpaid day, ₹4,500"
expect 404 "reopening a month that is not paid" "$ADMIN" DELETE "/api/helpers/$MEENA/payouts/2026-11"

# More off than earned: Joy joined on 25 November with a ₹5,000 advance.
JOY=$(uuid)
api "$ADMIN" PUT "/api/helpers/$JOY" '{"name":"Joy","work":"driver","start_date":"2026-11-25","terms":{"pay_kind":"monthly","amount":600000,"week_offs":64,"paid_leaves":2}}' > /dev/null
api "$ADMIN" PUT "/api/helpers/$JOY/money/$(uuid)" '{"kind":"advance","date":"2026-11-25","amount":500000}' > /dev/null
[ "$(api "$MEMBER" GET "/api/helpers/$JOY/slip?month=2026-11" | jget "['slip']['total']")" = "-380000" ] || fail "negative slip"
P=$(api "$ADMIN" PUT "/api/helpers/$JOY/payouts/2026-11" "{\"paid_on\":\"$TODAY\",\"method\":\"cash\"}")
[ "$(echo "$P" | jget "['payout']['amount']")" = "0" ] && [ "$(echo "$P" | jget "['payout']['carried']")" = "380000" ] || fail "carry: $P"
[ "$(api "$MEMBER" GET "/api/helpers/$JOY/slip?month=2026-12" | jget "['slip']['recoveries'][0]['amount']")" = "380000" ] || fail "carried into December"
ok "when more comes off than was earned, nothing is paid and the rest comes back next month"
api "$ADMIN" DELETE "/api/helpers/$JOY/payouts/2026-11" > /dev/null
[ "$(api "$MEMBER" GET "/api/helpers/$JOY/slip?month=2026-12" | jget "['slip']['recoveries'].__len__()")" = "0" ] || fail "uncarried"
ok "reopening the month takes the carried advance back out"

# --- deliveries ----------------------------------------------------------------------
MILK=$(uuid)
MILK_BODY='{"name":"Cow milk","kind":"milk","unit":"litre","vendor":"Gokul dairy","vendor_phone":"98500 12345","price_kind":"per_unit","start_date":"2025-01-01","usual":{"qty":1000,"days":127,"price":6200}}'
expect 403 "a member cannot add a delivery" "$MEMBER" PUT "/api/deliveries/$MILK" "$MILK_BODY"
api "$ADMIN" PUT "/api/deliveries/$MILK" "$MILK_BODY" | python -c "
import sys,json; d=json.load(sys.stdin)
assert d['vendor_phone']=='919850012345' and d['usual']['qty']==1000 and d['usual']['price']==6200, d
assert len(d['history'])==1 and d['price_kind']=='per_unit'
" || fail "add milk"
api "$ADMIN" PUT "/api/deliveries/$MILK" "$MILK_BODY" > /dev/null
[ "$(api "$MEMBER" GET /api/deliveries | jget ".__len__()")" = "1" ] || fail "retry"
ok "admin adds the milk; sending it twice adds it once"
[ "$(api "$ADMIN" GET /api/me/progress | jget "['deliveries']")" = "1" ] || fail "progress deliveries"

bad_item() { expect 400 "$1" "$ADMIN" PUT "/api/deliveries/$(uuid)" "$2"; }
U='"usual":{"qty":1000,"days":127,"price":500}'
bad_item "a new delivery needs its usual" '{"name":"Paper","kind":"newspaper","unit":"piece","price_kind":"monthly","start_date":"2026-01-01"}'
bad_item "an unknown kind" "{\"name\":\"Paper\",\"kind\":\"pizza\",\"unit\":\"piece\",\"price_kind\":\"monthly\",\"start_date\":\"2026-01-01\",$U}"
bad_item "an unknown unit" "{\"name\":\"Paper\",\"kind\":\"newspaper\",\"unit\":\"tonne\",\"price_kind\":\"monthly\",\"start_date\":\"2026-01-01\",$U}"
bad_item "an unknown kind of price" "{\"name\":\"Paper\",\"kind\":\"newspaper\",\"unit\":\"piece\",\"price_kind\":\"weekly\",\"start_date\":\"2026-01-01\",$U}"
bad_item "no usual quantity" '{"name":"Paper","kind":"newspaper","unit":"piece","price_kind":"monthly","start_date":"2026-01-01","usual":{"qty":0,"days":127,"price":500}}'
bad_item "no delivery days" '{"name":"Paper","kind":"newspaper","unit":"piece","price_kind":"monthly","start_date":"2026-01-01","usual":{"qty":1000,"days":0,"price":500}}'
bad_item "no price" '{"name":"Paper","kind":"newspaper","unit":"piece","price_kind":"monthly","start_date":"2026-01-01","usual":{"qty":1000,"days":127,"price":0}}'
bad_item "stopping before starting" "{\"name\":\"Paper\",\"kind\":\"newspaper\",\"unit\":\"piece\",\"price_kind\":\"monthly\",\"start_date\":\"2026-03-01\",\"end_date\":\"2026-02-01\",$U}"
bad_item "a vendor phone that is not one" "{\"name\":\"Paper\",\"kind\":\"newspaper\",\"unit\":\"piece\",\"vendor_phone\":\"abc\",\"price_kind\":\"monthly\",\"start_date\":\"2026-01-01\",$U}"
[ "$(api "$ADMIN" GET /api/deliveries | jget ".__len__()")" = "1" ] || fail "refused item saved"
ok "none of the refused deliveries was saved"

# November 2026: guests on the 5th, skipped the 6th, ₹64 from the 16th, away 20–24.
api "$MEMBER" PUT "/api/deliveries/$MILK/days/2026-11-05" '{"qty":2500}' > /dev/null
api "$MEMBER" PUT "/api/deliveries/$MILK/days/2026-11-06" '{"qty":0}' > /dev/null
expect 403 "a member cannot change the price" "$MEMBER" PUT "/api/deliveries/$MILK/usual/2026-11-16" '{"qty":1000,"days":127,"price":6400}'
api "$ADMIN" PUT "/api/deliveries/$MILK/usual/2026-11-16" '{"qty":1000,"days":127,"price":6400}' > /dev/null
TRIP=$(uuid)
api "$MEMBER" PUT "/api/deliveries/$MILK/pauses/$TRIP" '{"from":"2026-11-20","to":"2026-11-24","note":"Goa"}' > /dev/null
ok "anyone changes a day or pauses; the admin changes the price"
api "$MEMBER" GET "/api/deliveries/$MILK?month=2026-11" | python -c "
import sys,json; d=json.load(sys.stdin); b=d['bill']
runs=[(r['from'][8:],r['to'][8:],r['qty'],r['price'],r['amount']) for r in b['runs']]
assert runs==[('01','04',1000,6200,24800),('05','05',2500,6200,15500),('07','15',1000,6200,55800),('16','19',1000,6400,25600),('25','30',1000,6400,38400)], runs
assert (b['paused_days'],b['skipped_days'],b['changed_days'],b['units'],b['total'])==(5,1,2,25500,160100), b
assert d['changes']==[['2026-11-05',2500],['2026-11-06',0]], d['changes']
assert [(p['from'],p['to'],p['note']) for p in d['pauses']]==[('2026-11-20','2026-11-24','Goa')]
" || fail "milk bill"
ok "November's milk: 25½ litres across five runs, ₹1,601"
[ "$(api "$MEMBER" GET "/api/deliveries/$MILK?month=2026-10" | jget "['bill']['total']")" = "192200" ] || fail "October milk"
ok "October keeps the old price: 31 litres at ₹62"

expect 400 "a quantity on a paused day" "$MEMBER" PUT "/api/deliveries/$MILK/days/2026-11-21" '{"qty":1000}'
expect 400 "a day before it started" "$MEMBER" PUT "/api/deliveries/$MILK/days/2024-12-31" '{"qty":1000}'
expect 400 "more than 100 in a day" "$MEMBER" PUT "/api/deliveries/$MILK/days/2026-11-07" '{"qty":100001}'
expect 400 "more than 90 days ahead" "$MEMBER" PUT "/api/deliveries/$MILK/days/2099-01-01" '{"qty":1000}'
expect 400 "a pause that ends before it starts" "$MEMBER" PUT "/api/deliveries/$MILK/pauses/$(uuid)" '{"from":"2026-11-10","to":"2026-11-09"}'
expect 400 "a pause longer than a year" "$MEMBER" PUT "/api/deliveries/$MILK/pauses/$(uuid)" '{"from":"2026-01-01","to":"2027-06-01"}'
expect 400 "a price change before it started" "$ADMIN" PUT "/api/deliveries/$MILK/usual/2024-06-01" '{"qty":1000,"days":127,"price":6400}'
expect 400 "what it started with cannot be removed" "$ADMIN" DELETE "/api/deliveries/$MILK/usual/2025-01-01"
expect 200 "back to the usual on a day" "$MEMBER" DELETE "/api/deliveries/$MILK/days/2026-11-06"
expect 200 "and again (a retry)" "$MEMBER" DELETE "/api/deliveries/$MILK/days/2026-11-06"
api "$MEMBER" PUT "/api/deliveries/$MILK/days/2026-11-06" '{"qty":0}' > /dev/null

PAPER=$(uuid)
api "$ADMIN" PUT "/api/deliveries/$PAPER" '{"name":"Loksatta","kind":"newspaper","unit":"piece","price_kind":"monthly","start_date":"2025-01-01","usual":{"qty":1000,"days":127,"price":30000}}' > /dev/null
api "$MEMBER" PUT "/api/deliveries/$PAPER/pauses/$(uuid)" '{"from":"2026-11-20","to":"2026-11-24"}' > /dev/null
[ "$(api "$MEMBER" GET "/api/deliveries/$PAPER?month=2026-11" | jget "['bill']['total']")" = "25000" ] || fail "paper"
ok "a newspaper at ₹300 a month, away for 5 days: ₹250"

TODAY=$(date +%Y-%m-%d)
expect 403 "a member cannot pay a bill" "$MEMBER" PUT "/api/deliveries/$MILK/payments/2026-11" "{\"paid_on\":\"$TODAY\",\"method\":\"upi\"}"
[ "$(api "$ADMIN" PUT "/api/deliveries/$MILK/payments/2026-11" "{\"paid_on\":\"$TODAY\",\"method\":\"upi\"}" | jget "['payment']['amount']")" = "160100" ] || fail "pay milk"
ok "the milk bill is paid: ₹1,601"
expect 409 "a bill is paid once" "$ADMIN" PUT "/api/deliveries/$MILK/payments/2026-11" "{\"paid_on\":\"$TODAY\",\"method\":\"upi\"}"
expect 409 "a paid month's days are locked" "$MEMBER" PUT "/api/deliveries/$MILK/days/2026-11-07" '{"qty":2000}'
expect 409 "and cannot go back to the usual" "$MEMBER" DELETE "/api/deliveries/$MILK/days/2026-11-05"
expect 409 "a pause inside a paid month" "$MEMBER" PUT "/api/deliveries/$MILK/pauses/$(uuid)" '{"from":"2026-11-28","to":"2026-12-02"}'
expect 409 "removing a pause in a paid month" "$MEMBER" DELETE "/api/deliveries/$MILK/pauses/$TRIP"
expect 409 "a price change inside a paid month" "$ADMIN" PUT "/api/deliveries/$MILK/usual/2026-11-25" '{"qty":1000,"days":127,"price":7000}'
expect 409 "switching to a monthly price" "$ADMIN" PUT "/api/deliveries/$MILK" '{"name":"Cow milk","kind":"milk","unit":"litre","price_kind":"monthly","start_date":"2025-01-01"}'
expect 200 "a new price from next month is fine" "$ADMIN" PUT "/api/deliveries/$MILK/usual/2026-12-01" '{"qty":1500,"days":127,"price":6600}'
expect 200 "and so is a new name" "$ADMIN" PUT "/api/deliveries/$MILK" '{"name":"Gokul cow milk","kind":"milk","unit":"litre","vendor":"Gokul dairy","vendor_phone":"98500 12345","price_kind":"per_unit","start_date":"2025-01-01"}'
[ "$(api "$MEMBER" GET "/api/deliveries/$MILK?month=2026-11" | jget "['bill']['total']")" = "160100" ] || fail "stored bill"
[ "$(api "$MEMBER" GET "/api/deliveries/$MILK?month=2026-12" | jget "['bill']['runs'][0]['qty']")" = "1500" ] || fail "december usual"
ok "the paid bill stays as paid; December has 1½ litres at ₹66"
api "$MEMBER" GET "/api/bills?month=2026-11" | python -c "
import sys,json; b={d['name']:(d['bill']['total'], d['payment'] and d['payment']['amount']) for d in json.load(sys.stdin)}
assert b=={'Gokul cow milk':(160100,160100),'Loksatta':(25000,None)}, b
" || fail "month bills"
ok "the month's bills, paid and not"
[ "$(api "$ADMIN" DELETE "/api/deliveries/$MILK/payments/2026-11" | jget "['payment']")" = "None" ] || fail "reopen bill"
expect 200 "a reopened bill can change" "$MEMBER" PUT "/api/deliveries/$MILK/days/2026-11-07" '{"qty":2000}'
expect 403 "a member cannot remove a delivery" "$MEMBER" DELETE "/api/deliveries/$PAPER"
expect 200 "the admin removes one added by mistake" "$ADMIN" DELETE "/api/deliveries/$PAPER"
expect 404 "and it is gone" "$MEMBER" GET "/api/deliveries/$PAPER"

# --- month end: languages and the payments export -------------------------------
[ "$(api "$ADMIN" PUT "/api/helpers/$MEENA" '{"name":"Meena tai","work":"maid","start_date":"2025-03-01","language":"mr"}' | jget "['language']")" = "mr" ] || fail "helper language"
expect 400 "an unsupported slip language" "$ADMIN" PUT "/api/helpers/$MEENA" '{"name":"Meena tai","work":"maid","start_date":"2025-03-01","language":"fr"}'
[ "$(api "$MEMBER" GET "/api/helpers/$MEENA" | jget "['language']")" = "mr" ] || fail "language kept"
ok "a helper's slip goes in their own language (Marathi)"
api "$ADMIN" PUT "/api/helpers/$MEENA/payouts/2026-11" "{\"paid_on\":\"$TODAY\",\"method\":\"cash\"}" > /dev/null
api "$ADMIN" PUT "/api/deliveries/$MILK/payments/2026-11" "{\"paid_on\":\"$TODAY\",\"method\":\"upi\"}" > /dev/null
api "$ADMIN" PUT "/api/helpers/$MEENA" '{"name":"=HYPERLINK(\"http://evil\")","work":"maid","start_date":"2025-03-01","language":"mr"}' > /dev/null
HDR=$(curl -s -o /dev/null -D - -b "$MEMBER" "$BASE/api/export/payments.csv?from=2026-11&to=2026-11")
echo "$HDR" | grep -qi '^content-type: text/csv' && echo "$HDR" | grep -qi 'filename="dennoly-payments-2026-11-to-2026-11.csv"' && echo "$HDR" | grep -qi '^cache-control: no-store' || fail "csv headers: $HDR"
curl -s -b "$MEMBER" "$BASE/api/export/payments.csv?from=2026-11&to=2026-11" | python -c "
import sys,csv,io
raw=sys.stdin.read()
assert raw.startswith('﻿Month,Paid on,Type,Name,Work or item,Vendor,Method,Amount,Paid by'), raw[:90]
rows=list(csv.reader(io.StringIO(raw.lstrip('﻿'))))[1:]
by={r[2]:r for r in rows}
assert by['Salary'][3].startswith(\"'=HYPERLINK\") and by['Salary'][7]=='4500.00' and by['Salary'][6]=='cash', by['Salary']
assert by['Delivery'][3]=='Gokul cow milk' and by['Delivery'][5]=='Gokul dairy' and by['Delivery'][7]=='1663.00', by['Delivery']
assert len(rows)==2 and all(r[8]=='Asha K' for r in rows), rows
" || fail "payments csv"
ok "the payments export: salaries and bills, amounts in rupees, formulas defused"
api "$ADMIN" PUT "/api/helpers/$MEENA" '{"name":"Meena tai","work":"maid","start_date":"2025-03-01","language":"mr"}' > /dev/null
[ "$(curl -s -b "$MEMBER" "$BASE/api/export/payments.csv?from=2026-10&to=2026-10" | wc -l)" = "1" ] || fail "empty month"
ok "a month with nothing paid exports only the header"
expect 400 "months in the wrong order" "$MEMBER" GET "/api/export/payments.csv?from=2026-12&to=2026-01"
expect 400 "more than ten years at once" "$MEMBER" GET "/api/export/payments.csv?from=2000-01&to=2026-01"
expect 400 "a month that is not one" "$MEMBER" GET "/api/export/payments.csv?from=2026-13"
expect 401 "the export needs a signed-in member" "$ANON" GET /api/export/payments.csv

# --- edge cases ----------------------------------------------------------------------
# Leela leaves on 15 October owing ₹7,000 of a loan: her last slip takes it all back.
LEELA=$(uuid)
api "$ADMIN" PUT "/api/helpers/$LEELA" '{"name":"Leela","work":"cook","start_date":"2025-01-01","terms":{"pay_kind":"monthly","amount":600000,"week_offs":64,"paid_leaves":2}}' > /dev/null
api "$ADMIN" PUT "/api/helpers/$LEELA/money/$(uuid)" '{"kind":"loan","date":"2026-09-01","amount":1000000,"instalment":300000}' > /dev/null
api "$ADMIN" PUT "/api/helpers/$LEELA" '{"name":"Leela","work":"cook","start_date":"2025-01-01","end_date":"2026-10-15"}' > /dev/null
api "$MEMBER" GET "/api/helpers/$LEELA/slip?month=2026-10" | python -c "
import sys,json; s=json.load(sys.stdin)['slip']
assert s['base']==290323 and [(r['amount'],r['remaining']) for r in s['recoveries']]==[(700000,0)], s
assert s['total']==-409700, s['total']
" || fail "final slip"
ok "leaving mid-month: half a month's pay, and the rest of the loan comes back in full"
P=$(api "$ADMIN" PUT "/api/helpers/$LEELA/payouts/2026-10" "{\"paid_on\":\"$TODAY\",\"method\":\"cash\"}")
[ "$(echo "$P" | jget "['payout']['amount']")" = "0" ] && [ "$(echo "$P" | jget "['payout']['carried']")" = "None" ] || fail "final carry: $P"
ok "a last month that ends owing is not carried into a month they will not work"
expect 409 "a delivery's unit cannot change once a bill is paid" "$ADMIN" PUT "/api/deliveries/$MILK" '{"name":"Gokul cow milk","kind":"milk","unit":"packet","price_kind":"per_unit","start_date":"2025-01-01"}'

# --- the year ----------------------------------------------------------------------------
api "$MEMBER" GET "/api/year?year=2026" | python -c "
import sys,json,datetime; y=json.load(sys.stdin)
now=datetime.date.today()
assert y['months'][0]=='2026-01' and len(y['months'])==(12 if now.year>2026 else now.month), y['months']
h={x['name']:x for x in y['helpers']}
m=h['Meena tai']; nov=[x for x in m['months'] if x['month']=='2026-11'][0]
assert nov['total']==450000 and nov['paid'] and nov['absent']==4 and nov['half']==1, nov
assert m['paid']==450000 and m['total']>=m['paid'], m
assert 'Leela' in h and [x['month'] for x in h['Leela']['months']][-1]=='2026-10', h['Leela']['months'][-1]
d={x['name']:x for x in y['deliveries']}
assert [x for x in d['Gokul cow milk']['months'] if x['month']=='2026-11'][0]=={'month':'2026-11','total':166300,'units':26500,'paid':True}, d['Gokul cow milk']['months'][-2:]
" || fail "year"
ok "the year: each helper's months with pay and leave, each delivery's bills and quantities"
expect 400 "a year still to come" "$MEMBER" GET "/api/year?year=2099"
expect 400 "a year long ago" "$MEMBER" GET "/api/year?year=1066"

# --- backups ------------------------------------------------------------------
expect 403 "only an admin sees backups" "$MEMBER" GET /api/admin/backups
expect 403 "only an admin takes backups" "$MEMBER" POST /api/admin/backups
B=$(api "$ADMIN" POST /api/admin/backups)
BN=$(echo "$B" | jget "['name']")
[ "$(api "$ADMIN" GET /api/admin/backups | jget "['items'][0]['name']")" = "$BN" ] || fail "backup listed"
ok "an admin takes a backup and sees it listed"
curl -s -b "$ADMIN" -o "$WORK/backup.db" "$BASE/api/admin/backups/$BN"
python -c "
import sqlite3,sys
c=sqlite3.connect(sys.argv[1]); n=c.execute('select count(*) from users').fetchone()[0]; assert n==2, n
" "$WORK/backup.db" || fail "downloaded backup is a database"
ok "the downloaded backup is a working copy of the database"
expect 403 "a member cannot download a backup" "$MEMBER" GET "/api/admin/backups/$BN"
expect 404 "only backup names can be downloaded" "$ADMIN" GET "/api/admin/backups/dennoly.db"
expect 404 "no climbing out of the backup folder" "$ADMIN" GET "/api/admin/backups/..%2Fdennoly.db"

# --- removing a member ----------------------------------------------------------
expect 403 "a member cannot remove anyone" "$MEMBER" DELETE "/api/admin/users/$(echo "$ME" | jget "['id']")"
api "$ADMIN" DELETE "/api/admin/users/$ROHAN" > /dev/null
expect 401 "a removed member is signed out" "$MEMBER" GET /api/me
[ "$(api "$ADMIN" GET /api/members | jget ".__len__()")" = "1" ] || fail "member removed"
ok "an admin removes a member"

echo "All $pass smoke checks passed."
