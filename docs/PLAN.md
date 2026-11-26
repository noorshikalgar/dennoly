# Dennoly: product plan

Dennoly keeps track of the people and the deliveries that keep an Indian home
running: the maid, the cook, the driver, the milkman, the newspaper, the
ironing, the water can. Who came, who didn't, what was delivered, and what
everyone is owed at month end, worked out fairly and sent on WhatsApp.

It is the third app in the *nnoly* family, after Fennoly (files) and Pennoly
(money), and follows the same footprints: a Rust server, a SvelteKit PWA,
local accounts, English, हिंदी and मराठी, three themes, one Docker image,
AGPL-3.0, no tracking.

## Why

Almost every city household in India pays someone at home every month, and
almost every household settles it from memory, a calendar on the fridge or a
notebook by the door. Month end brings the same questions every time: how
many days did she take off, was the 14th a half day, how much advance is
still to come back, how many extra litres of milk did we take when guests
came. Getting it wrong costs money or, worse, trust with someone you see
every day.

Existing apps are either payroll software for businesses, or single-purpose
milk-tracking apps that want your phone number and show ads. Dennoly is
private, runs on the family's own server, and handles both kinds of
"regulars" in one place.

## Principles

- **Mark only what changed.** Every working day counts as present and every
  delivery as usual. You tap only when something is different, so a normal
  day takes zero taps.
- **Show the working.** Every month-end amount comes with the days behind it,
  so a helper or a vendor can check it, and so can you.
- **Fair by default.** Paid leaves, week offs, joining mid-month and price
  changes are all handled the way Indian households usually handle them, and
  each rule is written down here.
- **Exact money.** Amounts are integer paise. Slips are rounded to whole rupees
  only at the end, once.
- **Works offline.** Marking a day off works without a connection and syncs later.
- **Simple to host.** One container, one SQLite file.

## Who uses it

- One household per server. The first account is the admin; the admin adds
  family members.
- Everyone in the family sees the same helpers and deliveries; anyone can mark
  a day. (Helpers and vendors never sign in. They receive WhatsApp messages.)
- Roles: admin (members, settings, backups, helper pay terms) and member.

## Features by phase

Each phase is built on its own branch, tested end to end, and merged into main.

### Phase 0: foundation (done)
- Rust workspace (Axum, Tokio, SQLx with SQLite), config, migrations, health,
  backups, healthcheck.
- Accounts: first-run setup (language first), sign in and out, sessions,
  password change, admin adds and manages members.
- SvelteKit PWA shell: i18n (en, hi, mr), themes, welcome tour, getting
  started checklist, install help, offline outbox.
- Smoke test, pen test and restore drill for the foundation.

### Phase 1: helpers (done)
- Add a helper: name, work (maid, cook, driver, cleaner, gardener, nanny,
  cook-and-clean, other), phone, photo colour, start date.
- Pay terms: **monthly salary** or **per visit**; week offs (any days);
  paid leaves per month; rate for an extra visit.
- Pay changes from a given month (a raise in April keeps March as it was).
- A helper who leaves keeps their history; the last month is prorated.
- The month's estimate (if nothing unusual happens) on the list, the helper's
  page and Home; one tap to call or open their WhatsApp chat.
- Only an admin adds helpers or changes pay; everyone sees them.

### Phase 2: attendance (done)
- **Today** screen: everyone expected today, each with one tap for *absent*,
  *half day* or *extra*. Nothing to do on a normal day.
- A month calendar per helper: week offs greyed, exceptions marked, a note per day.
- Marks work offline and sync later; waiting marks show as if sent.
- Leave can be marked up to 90 days ahead (told in advance). Absent or half
  day on a week off is refused; coming on a week off is an extra.
- The calendar counts leave against paid leaves (in half days) as you mark.

### Phase 3: helper money and the salary slip (done)
- Advances (deducted at the next month end), loans (repaid in instalments
  over months), bonuses (Diwali, festivals) and one-off payments.
- The month's slip: salary, unpaid days, extras, advance and loan deductions,
  bonus, total, with each day listed.
- Mark paid (cash, UPI or bank), with the date. Paid months are locked: that
  month's attendance, pay changes reaching it, start or end dates inside it,
  and money whose schedule touches it. An admin can reopen the month.
- When more comes off than was earned, nothing is paid and the rest becomes
  an advance for the next month (removed again if the month is reopened).
- Send the slip on WhatsApp, with the days behind it.

### Phase 4: deliveries (done)
- Delivery items: milk, curd, newspaper, ironing, water can, flowers, eggs,
  bread, other. Each with a vendor, a unit and the usual quantity per day (or
  only on some weekdays).
- Price per unit with history (milk went up on the 10th: days before stay at
  the old price). Or a fixed monthly price (most newspapers).
- Change one day's quantity (guests came: 2 litres), pause for a trip, skip a day.
- The usual quantity, delivery days and price change from a date onwards, so
  earlier days keep what applied then.
- The month's bill: runs of days with their quantity and price, the total;
  paid like a slip (the month locks), sent to the vendor on WhatsApp.
- "Going away": pause every delivery at once. Today's quantity with − / +
  on Home. Day changes and pauses work offline.

### Phase 5: month end (done)
- One month-end screen: every helper's slip and every vendor's bill, what is
  paid and what is left.
- **Send on WhatsApp**: a clear slip or bill in the person's language, straight
  to their number (wa.me) or through the phone's share sheet.
- Mark paid; a badge in the navigation while bills are open.
- CSV export of what was paid (a month or a year), so it can be added to
  Pennoly; formulas in names are defused.
- Each helper and vendor can have their own slip language; the share sheet
  starts in it and can switch.

### Phase 6: release (done)
- Year view per helper (days worked, leaves, paid in total) and per item.
- Full Hindi and Marathi review, mobile and accessibility audit.
- Docker image, pen test and restore drill covering every section, README,
  screenshots, the three-language website.
- Edge cases: leaving with a loan (the last slip takes the rest), a negative
  last slip (not carried), a delivery's unit locked once billed, the time zone
  in the image ("today" after midnight in India).

## Data model

Money is integer paise, dates are `YYYY-MM-DD` text, moments are milliseconds
since 1970, IDs are UUIDs (so the app can create them offline).

| Table | What it holds |
| --- | --- |
| `users`, `sessions`, `settings` | Accounts, sessions, household name and currency (Phase 0) |
| `helpers` | name, work, phone, colour, start and end date, note |
| `helper_terms` | helper, from month, pay kind (`monthly` / `per_visit`), amount, week offs (bitmask Mon..Sun), paid leaves per month, extra-visit rate |
| `attendance` | helper, date, kind (`absent` / `half` / `extra`), note: exceptions only, one row per helper per day |
| `helper_money` | helper, date, kind (`advance` / `loan` / `bonus` / `payment`), amount, instalment (loans), note |
| `payouts` | helper, month, amount, paid on, method, the slip as calculated (JSON, kept as proof) |
| `delivery_items` | name, kind, vendor, vendor phone, unit, price kind (`per_unit` / `monthly`), start and end date, note |
| `delivery_usual` | item, from date, usual quantity (thousandths of the unit), delivery days, price |
| `delivery_days` | item, date, quantity (an override; 0 means skipped) |
| `delivery_pauses` | item, from, to |
| `delivery_payments` | item, month, amount, paid on, method, the bill as calculated (JSON) |

## Month-end rules

These live in `dennoly-core` as pure functions with tests for every case.

**Monthly salary** (`S`, in a month of `D` days):

- Days in the month the helper was employed: `E` (fewer when they joined or
  left mid-month). Base pay = `S × E / D`.
- Week offs are paid and never count as absences.
- Leave taken `A` = absent days + ½ × half days, on working days only.
- Unpaid days = `max(0, A − paid leaves)`. Deduction = `S / D × unpaid days`.
- Extras = number of extra days × extra-visit rate (default `S / D`).
- Total = base − deduction + extras + bonuses − advance and loan deductions.
- Rounded to whole rupees once, at the end (half up).

**Per visit** (`R` per visit): visits = scheduled working days − absent days
− ½ × half days + extra days; pay = `R × visits`.

**Deliveries**: for each day the item is active, not paused and scheduled
(or overridden), quantity × the price in force that day. A monthly price is
prorated by active days when the item starts, stops or is paused for the
whole of some days.

**Advances and loans** come back on a fixed schedule from their first month
(the month given, or the next): an advance in full, a loan in instalments
until repaid. **Bonuses** and one-off **deductions** count in their month.

**Pay changes** apply from the first day of their month, never back in time.
A month that has been paid is locked: its slip is kept as it was sent.

## Technical choices

| Part | Choice | Why |
| --- | --- | --- |
| Server | Rust, Axum 0.8, Tokio | Same as Fennoly and Pennoly |
| Database | SQLite (WAL) via SQLx | A household's data is tiny; one file |
| Money | integer paise (`i64`) | Exact sums; rupee rounding once, at the end |
| Web | SvelteKit + Svelte 5, Tailwind 4, Lucide | Same as the sister apps |
| PWA | @vite-pwa/sveltekit, IndexedDB outbox | Installable, usable offline |
| WhatsApp | `https://wa.me/<number>?text=…` and the Web Share API | No WhatsApp API account; the user presses Send |
| Auth | Argon2 passwords, hashed session tokens, lockouts | As in the sister apps |
| Deploy | One Docker image, data in `/data` (`dennoly.db`) | Portainer-friendly |

## Out of scope (for now)

Helpers signing in themselves, statutory payroll (PF, ESI, TDS), bank
payouts from the app, vendor-side apps, reminders by SMS. They can come later
if families ask.
