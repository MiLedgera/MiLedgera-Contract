# AGENTS.md

Instructions for AI coding agents contributing to this repo.

## Repo context

- **Stack:** Rust, [soroban-sdk](https://docs.rs/soroban-sdk) 28, Stellar CLI.
  See [README.md](README.md) for the contract interface and
  [docs/PLAN.md](docs/PLAN.md) for the phased roadmap.
- **Test:** `cargo test`.
- **Build:** `stellar contract build` (plain `cargo build` for the host
  target is not a deployable artifact).
- **Lint:** `cargo fmt --all --check` and
  `cargo clippy --all-targets -- -D warnings`.
- **Important paths:**
  - `contracts/payguard/src/lib.rs` — contract, types, errors, events
  - `contracts/payguard/src/test.rs` — unit tests
  - `docs/PLAN.md` — the source of truth for what issues exist and why

## Rules

- Address each issue in its own commit.
- The PR description must include `Closes #<issue>` for every issue the PR addresses.
- Commit messages are single-line only, imperative mood.
- Do not add a `Co-authored-by` line to any commit.
- Keep the implementation minimal and focused on the issue at hand — do
  not bundle unrelated fixes or refactors into the same PR.
- Never renumber or reorder existing `Error` variants or `#[contracttype]`
  enum discriminants; they are part of the on-chain interface.
- Run `cargo test` and report the real result. Don't invent test results.
- Read the surrounding code before writing. Integrate cleanly with the
  existing structure rather than introducing parallel patterns.
- Avoid over-engineering. Don't add abstractions, config options, or
  error handling for cases the issue doesn't call for.
- **Do not commit or push implementation notes, plan files, or scratch
  markdown** (e.g. `IMPLEMENTATION.md`, `NOTES.md`, `TODO.md`,
  `*.plan.md`). Keep those local only — they're gitignored for a reason.
