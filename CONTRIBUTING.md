# Contributing to MiLedgera Contract

Thanks for your interest in contributing to PayGuard's Soroban contract.

## Finding work

- Maintainers create issues from [docs/PLAN.md](docs/PLAN.md) as each phase
  is opened up for contribution.
- Look for issues labeled `good first issue` if you're new to the repo.
- Comment on the issue to ask for assignment before starting work — this
  avoids duplicate effort. Wait for a maintainer to confirm the assignment.
- Don't start work on an issue that's already assigned to someone else.

## Workflow

1. Fork the repo.
2. Create a branch off `main`:
   - `feat/<issue-number>-short-name` for new functionality
   - `fix/<issue-number>-short-name` for bug fixes
3. Make your change, scoped to the linked issue only.
4. Open a PR against `main` using the PR template. Include `Closes #<issue>`.
5. Make sure CI is green before requesting review.

## Commit messages

- Single-line, imperative mood (e.g. `Add flag expiry`, not `Added` or
  `Adding`).
- No `Co-authored-by` lines.
- One commit per issue where practical.

## Code style

- Run `cargo fmt --all` and `cargo clippy --all-targets -- -D warnings`
  before opening a PR; CI checks both.
- Every new public function needs tests in `contracts/payguard/src/test.rs`,
  covering the happy path, auth, and each error it can return.
- Return `Result<_, Error>` with a typed `Error` variant rather than
  panicking, and add new variants to the end of the enum (their numbers are part
  of the contract's public interface).
- Emit an event for every state change, using `#[contractevent]`.
- Keep storage access behind the existing `DataKey` enum and extend TTLs the
  way existing functions do.

## Review

- CI (`cargo fmt`, `cargo clippy`, `cargo test`, and the WASM build) must
  pass before a PR is reviewed.
- Keep PRs scoped to a single issue — smaller PRs get reviewed faster.
- Maintainers may close PRs that are stale, out of scope, or duplicate
  existing work. This isn't personal — it keeps the queue reviewable.

Please be respectful in issues, PRs, and reviews. This is a community
project built by and for people building on Stellar.
