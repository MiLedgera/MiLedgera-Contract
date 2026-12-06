#![no_std]

//! PayGuard on-chain registry.
//!
//! Two pieces of state live here:
//!
//! - **Contract flags** — an admin-curated list of contract addresses that
//!   PayGuard's backend treats as risky (`Warn`) or forbidden (`Block`).
//!   Anyone can read a flag; only the admin can set or clear one.
//! - **Check attestations** — after the backend evaluates a transaction it
//!   can anchor the verdict on-chain, keyed by a 32-byte check ID. This gives
//!   buyer agents a tamper-evident record that a given check was performed
//!   and what it concluded. Only the attestor can write, and an attestation
//!   can never be overwritten.

use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, Address, BytesN, Env,
    String,
};

#[cfg(test)]
mod test;

/// Highest risk score the backend can attest to.
pub const MAX_RISK_SCORE: u32 = 100;

/// Longest reason string accepted on a flag, in bytes.
pub const MAX_REASON_LEN: u32 = 256;

const DAY_IN_LEDGERS: u32 = 17_280;
const INSTANCE_BUMP_AMOUNT: u32 = 7 * DAY_IN_LEDGERS;
const INSTANCE_LIFETIME_THRESHOLD: u32 = INSTANCE_BUMP_AMOUNT - DAY_IN_LEDGERS;
const PERSISTENT_BUMP_AMOUNT: u32 = 30 * DAY_IN_LEDGERS;
const PERSISTENT_LIFETIME_THRESHOLD: u32 = PERSISTENT_BUMP_AMOUNT - DAY_IN_LEDGERS;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    /// An attestation already exists for this check ID.
    AlreadyAttested = 1,
    /// The risk score is above [`MAX_RISK_SCORE`].
    RiskScoreOutOfRange = 2,
    /// The flag reason is empty or longer than [`MAX_REASON_LEN`].
    InvalidReason = 3,
    /// The contract is not flagged, so there is nothing to clear.
    NotFlagged = 4,
}

/// How seriously PayGuard treats a flagged contract.
#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum RiskLevel {
    Warn = 1,
    Block = 2,
}

/// The verdict PayGuard returned for a check. Mirrors the frontend's
/// `ALLOW | WARN | BLOCK`.
#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Verdict {
    Allow = 0,
    Warn = 1,
    Block = 2,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Flag {
    pub level: RiskLevel,
    pub reason: String,
    /// Ledger timestamp at which the flag was last set.
    pub flagged_at: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Attestation {
    pub verdict: Verdict,
    pub risk_score: u32,
    /// Ledger timestamp at which the attestation was written.
    pub attested_at: u64,
}

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Admin,
    Attestor,
    Flag(Address),
    Attestation(BytesN<32>),
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AdminChanged {
    pub new_admin: Address,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AttestorChanged {
    pub new_attestor: Address,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContractFlagged {
    #[topic]
    pub target: Address,
    pub level: RiskLevel,
    pub reason: String,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContractUnflagged {
    #[topic]
    pub target: Address,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckAttested {
    #[topic]
    pub check_id: BytesN<32>,
    pub verdict: Verdict,
    pub risk_score: u32,
}

#[contract]
pub struct PayGuard;

#[contractimpl]
impl PayGuard {
    /// Sets the admin (manages flags and roles) and the attestor (writes
    /// check attestations, normally the PayGuard backend's signing key).
    pub fn __constructor(env: Env, admin: Address, attestor: Address) {
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Attestor, &attestor);
    }

    pub fn admin(env: Env) -> Address {
        read_admin(&env)
    }

    pub fn attestor(env: Env) -> Address {
        bump_instance(&env);
        env.storage().instance().get(&DataKey::Attestor).unwrap()
    }

    /// Transfers the admin role. Requires the current admin's auth.
    pub fn set_admin(env: Env, new_admin: Address) {
        read_admin(&env).require_auth();
        env.storage().instance().set(&DataKey::Admin, &new_admin);
        AdminChanged { new_admin }.publish(&env);
    }

    /// Replaces the attestor, e.g. when the backend rotates its key.
    /// Requires the admin's auth.
    pub fn set_attestor(env: Env, new_attestor: Address) {
        read_admin(&env).require_auth();
        env.storage()
            .instance()
            .set(&DataKey::Attestor, &new_attestor);
        AttestorChanged { new_attestor }.publish(&env);
    }

    /// Flags `target` at `level`, replacing any existing flag. Requires the
    /// admin's auth.
    pub fn flag_contract(
        env: Env,
        target: Address,
        level: RiskLevel,
        reason: String,
    ) -> Result<(), Error> {
        read_admin(&env).require_auth();
        if reason.is_empty() || reason.len() > MAX_REASON_LEN {
            return Err(Error::InvalidReason);
        }

        let key = DataKey::Flag(target.clone());
        let flag = Flag {
            level,
            reason: reason.clone(),
            flagged_at: env.ledger().timestamp(),
        };
        env.storage().persistent().set(&key, &flag);
        bump_persistent(&env, &key);

        ContractFlagged {
            target,
            level,
            reason,
        }
        .publish(&env);
        Ok(())
    }

    /// Clears the flag on `target`. Requires the admin's auth.
    pub fn unflag_contract(env: Env, target: Address) -> Result<(), Error> {
        read_admin(&env).require_auth();

        let key = DataKey::Flag(target.clone());
        if !env.storage().persistent().has(&key) {
            return Err(Error::NotFlagged);
        }
        env.storage().persistent().remove(&key);

        ContractUnflagged { target }.publish(&env);
        Ok(())
    }

    /// Returns the flag on `target`, or `None` if it isn't flagged.
    pub fn get_flag(env: Env, target: Address) -> Option<Flag> {
        let key = DataKey::Flag(target);
        let flag = env.storage().persistent().get(&key);
        if flag.is_some() {
            bump_persistent(&env, &key);
        }
        flag
    }

    /// Records the verdict for `check_id`. Requires the attestor's auth.
    /// Each check ID can be attested exactly once.
    pub fn attest(
        env: Env,
        check_id: BytesN<32>,
        verdict: Verdict,
        risk_score: u32,
    ) -> Result<(), Error> {
        let attestor: Address = env.storage().instance().get(&DataKey::Attestor).unwrap();
        attestor.require_auth();
        bump_instance(&env);

        if risk_score > MAX_RISK_SCORE {
            return Err(Error::RiskScoreOutOfRange);
        }

        let key = DataKey::Attestation(check_id.clone());
        if env.storage().persistent().has(&key) {
            return Err(Error::AlreadyAttested);
        }

        let attestation = Attestation {
            verdict,
            risk_score,
            attested_at: env.ledger().timestamp(),
        };
        env.storage().persistent().set(&key, &attestation);
        bump_persistent(&env, &key);

        CheckAttested {
            check_id,
            verdict,
            risk_score,
        }
        .publish(&env);
        Ok(())
    }

    /// Returns the attestation for `check_id`, or `None` if there is none.
    pub fn get_attestation(env: Env, check_id: BytesN<32>) -> Option<Attestation> {
        let key = DataKey::Attestation(check_id);
        let attestation = env.storage().persistent().get(&key);
        if attestation.is_some() {
            bump_persistent(&env, &key);
        }
        attestation
    }
}

fn read_admin(env: &Env) -> Address {
    bump_instance(env);
    env.storage().instance().get(&DataKey::Admin).unwrap()
}

fn bump_instance(env: &Env) {
    env.storage()
        .instance()
        .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);
}

fn bump_persistent(env: &Env, key: &DataKey) {
    env.storage().persistent().extend_ttl(
        key,
        PERSISTENT_LIFETIME_THRESHOLD,
        PERSISTENT_BUMP_AMOUNT,
    );
}
