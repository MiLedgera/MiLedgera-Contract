# MiLedgera Contract — Implementation Plan

Every checklist task below is meant to be tracked as its own GitHub issue
(see [CONTRIBUTING.md](../CONTRIBUTING.md)).

Sibling repos referenced below:
- Frontend — https://github.com/MiLedgera/MiLedgera-Frontend
- Backend — https://github.com/MiLedgera/MiLedgera-Backend

## Phase 1 — Foundation (done)

- [x] Soroban workspace with the `payguard` contract
- [x] Admin and attestor roles set in the constructor, with transfer/rotation
- [x] Contract flag registry (`flag_contract`, `unflag_contract`, `get_flag`)
- [x] Write-once check attestations (`attest`, `get_attestation`)
- [x] Typed errors and `#[contractevent]` events for every state change
- [x] Unit tests and CI (fmt, clippy, test, WASM build)

## Phase 2 — Registry Hardening

**Goal:** Make the flag registry safe to manage and cheap to query.

**Tasks:**
- [ ] Add a two-step admin transfer (`propose_admin` / `accept_admin`)
- [ ] Add a `pause` / `unpause` switch that blocks writes but not reads
- [ ] Add an optional expiry ledger to flags, ignored by `get_flag` once passed
- [ ] Add `get_flags(targets: Vec<Address>)` for batch lookups
- [ ] Add a reason-code enum alongside the free-text reason (drainer, phishing, unverified, ...)
- [ ] Add multiple flag curators managed by the admin
- [ ] Record which curator set each flag
- [ ] Add an `upgrade(wasm_hash)` function restricted to the admin
- [ ] Add a contract `version()` getter

## Phase 3 — Attestation Extensions

**Goal:** Make attestations useful as delivery proofs.

**Tasks:**
- [ ] Store the checked contract and method hash alongside each attestation
- [ ] Add a `confirm_delivery(check_id, tx_hash)` function callable by the attestor
- [ ] Add a delivery status (`Pending` / `Confirmed` / `Failed`) to attestations
- [ ] Emit a `DeliveryConfirmed` event
- [ ] Allow multiple attestors, each tracked in the attestation
- [ ] Add `get_attestations(check_ids: Vec<BytesN<32>>)` for batch lookups

## Phase 4 — Tooling & Docs

**Goal:** Make the contract easy to deploy, integrate, and audit.

**Tasks:**
- [ ] Add a testnet deploy script under `scripts/`
- [ ] Add a CI job that deploys to testnet on tagged releases
- [ ] Generate TypeScript bindings with `stellar contract bindings typescript` and document their use
- [ ] Add property-based tests for flag and attestation invariants
- [ ] Add a resource/budget report for each public function
- [ ] Document storage keys, TTL policy, and their cost in `docs/STORAGE.md`
- [ ] Write a threat model covering admin/attestor key compromise in `docs/SECURITY.md`
