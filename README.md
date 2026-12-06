# MiLedgera — Contract

The Soroban smart contract behind **PayGuard**, which checks token approvals,
calldata, and payments *before* a Web3 buyer agent signs.

## Part of MiLedgera

MiLedgera is split across three repositories:

| Repo | Role |
|---|---|
| [Frontend](https://github.com/MiLedgera/MiLedgera-Frontend) | The UI where a user or agent submits a pending transaction and reviews PayGuard's verdict |
| [Backend](https://github.com/MiLedgera/MiLedgera-Backend) | Evaluates submitted transactions, produces the verdict, risk score, and evidence |
| **Contract** (this repo) | Soroban contract PayGuard reads from and anchors verdicts to on Stellar |

## What the contract does

The `payguard` contract keeps two pieces of on-chain state:

- **Contract flags.** An admin-curated registry of contract addresses that
  PayGuard treats as risky (`Warn`) or forbidden (`Block`), each with a short
  reason. Anyone can read a flag, so wallets and other agents can use the
  same registry without going through PayGuard's backend.
- **Check attestations.** After the backend evaluates a transaction, it can
  anchor the verdict (`Allow` / `Warn` / `Block`) and risk score on-chain,
  keyed by a 32-byte check ID. An attestation is written once and never
  overwritten, so it is a tamper-evident record that a check happened and
  what it concluded.

### Interface

| Function | Auth | Description |
|---|---|---|
| `__constructor(admin, attestor)` | — | Sets the admin and attestor at deploy time |
| `admin()` / `attestor()` | — | Read the current roles |
| `set_admin(new_admin)` | admin | Transfer the admin role |
| `set_attestor(new_attestor)` | admin | Rotate the attestor key |
| `flag_contract(target, level, reason)` | admin | Flag or re-flag a contract (`reason`: 1-256 bytes) |
| `unflag_contract(target)` | admin | Clear a flag |
| `get_flag(target)` | — | `Option<Flag>` |
| `attest(check_id, verdict, risk_score)` | attestor | Record a verdict once per check ID (`risk_score` ≤ 100) |
| `get_attestation(check_id)` | — | `Option<Attestation>` |

Errors: `AlreadyAttested = 1`, `RiskScoreOutOfRange = 2`, `InvalidReason = 3`,
`NotFlagged = 4`.

Events: `AdminChanged`, `AttestorChanged`, `ContractFlagged`,
`ContractUnflagged`, `CheckAttested`.

## Why it benefits the Soroban/Stellar ecosystem

- **A shared, public risk registry.** Flags live on-chain, so any wallet,
  dApp, or agent on Stellar can query them directly.
- **Verifiable checks.** Attestations let a buyer agent prove a payment was
  checked before it was signed, which matters once agents act without a
  human in the loop.
- **A small, readable reference contract.** Roles, typed errors,
  `#[contractevent]` events, TTL management, and a full test suite in one
  contract give new Soroban developers a working example to learn from.

## Getting started

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (stable; the toolchain and
  `wasm32v1-none` target are pinned in [`rust-toolchain.toml`](rust-toolchain.toml))
- [Stellar CLI](https://developers.stellar.org/docs/tools/cli/install-cli)

### Test

```bash
cargo test
```

### Build

```bash
stellar contract build
```

The optimized WASM is written to
`target/wasm32v1-none/release/payguard.wasm`.

### Deploy to testnet

```bash
stellar keys generate --global admin --network testnet --fund

stellar contract deploy \
  --wasm target/wasm32v1-none/release/payguard.wasm \
  --source admin \
  --network testnet \
  -- \
  --admin admin \
  --attestor <BACKEND_ATTESTOR_ADDRESS>
```

Put the resulting contract ID in the frontend's
`NEXT_PUBLIC_PAYGUARD_CONTRACT_ID`.

## Project structure

```
contracts/
  payguard/
    src/
      lib.rs      # contract, types, errors, events
      test.rs     # unit tests
docs/
  PLAN.md         # phased implementation plan
```

## More

- [docs/PLAN.md](docs/PLAN.md) — implementation plan
- [CONTRIBUTING.md](CONTRIBUTING.md) — how to contribute
- [AGENTS.md](AGENTS.md) — rules for AI coding agents working in this repo

## License

MIT — see [LICENSE](LICENSE).
