# Security Policy

PayGuard exists to stop unsafe transactions from being signed, so we take
vulnerabilities in it seriously.

## Reporting a vulnerability

Please **do not open a public issue** for security problems. Instead, report
them privately through GitHub:
[MiLedgera-Contract/security/advisories/new](https://github.com/MiLedgera/MiLedgera-Contract/security/advisories/new).

Include what you found, how to reproduce it, and the impact you expect. We
aim to acknowledge reports within 72 hours and will keep you updated until a
fix is released.

## Scope

Anything that could make PayGuard return a wrong verdict (for example an
ALLOW for a transaction that should be blocked), leak data, or let someone
other than the admin/attestor change on-chain state is in scope.
