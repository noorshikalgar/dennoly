# Security policy

Dennoly keeps a household's records and the names, phone numbers and pay of
the people who work for it, so security problems matter. Thank you for helping.

## Reporting a vulnerability

**Please do not open a public issue for a security problem.** Report it
privately instead:

1. Go to the repository's **Security** tab and choose
   **Report a vulnerability** (GitHub private vulnerability reporting), or open
   <https://github.com/noorshikalgar/dennoly/security/advisories/new>.
2. Describe what you found, how to reproduce it (the request, the account
   type, the version), and what an attacker could do with it.

What happens next:

| When | What |
|---|---|
| Within 3 days | You get a reply confirming the report was received. |
| Within 10 days | You hear whether it is confirmed, and how serious it looks. |
| As soon as it is fixed | A release with the fix, and an advisory that credits you (unless you prefer not). |

If a fix takes longer, you will be kept informed. Please give us a reasonable
time to fix the problem before you talk about it publicly; 90 days at most.

## What is in scope

- The Dennoly server (`crates/`) and web app (`web/`) in this repository.
- The published Docker image `ghcr.io/noorshikalgar/dennoly`.
- The example deployment files in `deploy/`.

Especially interesting:

- reading helpers' or vendors' details without an account in the household;
- a member doing what only an admin may;
- signing in without the password, or keeping a session after sign-out or a
  password change;
- reading files on the server, or running code on it;
- changing a paid month's slip without the admin reopening it;
- anything that leaks data through backups, exports or the offline cache.

## Out of scope

- Problems that need someone to already control the server or the admin
  account (an admin can, by design, download backups of the whole database).
- Family members seeing the household's helpers and deliveries: they share
  one household by design.
- Running Dennoly over plain HTTP on an untrusted network (see the threat
  model: use HTTPS or a VPN outside your home).
- Missing rate limits on anything except signing in; denial of service by
  flooding a home server.
- Reports from automated scanners without a demonstrated problem.

## Supported versions

Fixes go into the latest release. Dennoly is young (0.x): please stay on the
newest image.

## How Dennoly is tested

[docs/THREAT-MODEL.md](docs/THREAT-MODEL.md) explains what Dennoly protects,
from whom, and how. [docs/SECURITY-CHECKS.md](docs/SECURITY-CHECKS.md) explains
every attack `scripts/pentest.sh` tries.
