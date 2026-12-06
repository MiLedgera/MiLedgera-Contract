#![cfg(test)]
extern crate std;

use super::*;
use soroban_sdk::{
    testutils::{Address as _, Events, Ledger},
    Event,
};

struct Setup<'a> {
    env: Env,
    client: PayGuardClient<'a>,
    contract_id: Address,
    admin: Address,
    attestor: Address,
}

fn setup() -> Setup<'static> {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let attestor = Address::generate(&env);
    let contract_id = env.register(PayGuard, (&admin, &attestor));
    let client = PayGuardClient::new(&env, &contract_id);

    Setup {
        env,
        client,
        contract_id,
        admin,
        attestor,
    }
}

fn check_id(env: &Env, byte: u8) -> BytesN<32> {
    BytesN::from_array(env, &[byte; 32])
}

#[test]
fn constructor_sets_roles() {
    let s = setup();
    assert_eq!(s.client.admin(), s.admin);
    assert_eq!(s.client.attestor(), s.attestor);
}

#[test]
fn set_admin_requires_admin_auth() {
    let s = setup();
    let new_admin = Address::generate(&s.env);

    s.client.set_admin(&new_admin);

    assert_eq!(s.env.auths()[0].0, s.admin);
    assert_eq!(s.client.admin(), new_admin);
}

#[test]
fn set_attestor_requires_admin_auth() {
    let s = setup();
    let new_attestor = Address::generate(&s.env);

    s.client.set_attestor(&new_attestor);

    assert_eq!(s.env.auths()[0].0, s.admin);
    assert_eq!(s.client.attestor(), new_attestor);
}

#[test]
#[should_panic]
fn set_admin_without_auth_panics() {
    let env = Env::default();
    let admin = Address::generate(&env);
    let attestor = Address::generate(&env);
    let contract_id = env.register(PayGuard, (&admin, &attestor));
    let client = PayGuardClient::new(&env, &contract_id);

    client.set_admin(&Address::generate(&env));
}

#[test]
fn flag_and_get_flag() {
    let s = setup();
    s.env.ledger().set_timestamp(1_000);
    let target = Address::generate(&s.env);
    let reason = String::from_str(&s.env, "drainer contract");

    assert_eq!(s.client.get_flag(&target), None);

    s.client.flag_contract(&target, &RiskLevel::Block, &reason);

    assert_eq!(s.env.auths()[0].0, s.admin);
    assert_eq!(
        s.client.get_flag(&target),
        Some(Flag {
            level: RiskLevel::Block,
            reason,
            flagged_at: 1_000,
        })
    );
}

#[test]
fn flag_emits_event() {
    let s = setup();
    let target = Address::generate(&s.env);
    let reason = String::from_str(&s.env, "unverified token");

    s.client.flag_contract(&target, &RiskLevel::Warn, &reason);

    assert_eq!(
        s.env.events().all(),
        [ContractFlagged {
            target,
            level: RiskLevel::Warn,
            reason,
        }
        .to_xdr(&s.env, &s.contract_id)]
    );
}

#[test]
fn reflagging_replaces_the_flag() {
    let s = setup();
    let target = Address::generate(&s.env);

    s.client
        .flag_contract(&target, &RiskLevel::Warn, &String::from_str(&s.env, "new"));
    s.client.flag_contract(
        &target,
        &RiskLevel::Block,
        &String::from_str(&s.env, "confirmed scam"),
    );

    assert_eq!(s.client.get_flag(&target).unwrap().level, RiskLevel::Block);
}

#[test]
fn flag_rejects_empty_reason() {
    let s = setup();
    let target = Address::generate(&s.env);

    let result =
        s.client
            .try_flag_contract(&target, &RiskLevel::Warn, &String::from_str(&s.env, ""));

    assert_eq!(result, Err(Ok(Error::InvalidReason)));
}

#[test]
fn flag_rejects_overlong_reason() {
    let s = setup();
    let target = Address::generate(&s.env);
    let long = std::string::String::from("x").repeat(MAX_REASON_LEN as usize + 1);

    let result =
        s.client
            .try_flag_contract(&target, &RiskLevel::Warn, &String::from_str(&s.env, &long));

    assert_eq!(result, Err(Ok(Error::InvalidReason)));
}

#[test]
fn unflag_clears_the_flag() {
    let s = setup();
    let target = Address::generate(&s.env);
    s.client
        .flag_contract(&target, &RiskLevel::Warn, &String::from_str(&s.env, "x"));

    s.client.unflag_contract(&target);

    assert_eq!(s.env.auths()[0].0, s.admin);
    assert_eq!(s.client.get_flag(&target), None);
}

#[test]
fn unflag_unknown_contract_fails() {
    let s = setup();
    let target = Address::generate(&s.env);

    assert_eq!(
        s.client.try_unflag_contract(&target),
        Err(Ok(Error::NotFlagged))
    );
}

#[test]
fn attest_and_get_attestation() {
    let s = setup();
    s.env.ledger().set_timestamp(42);
    let id = check_id(&s.env, 7);

    assert_eq!(s.client.get_attestation(&id), None);

    s.client.attest(&id, &Verdict::Warn, &55);

    assert_eq!(s.env.auths()[0].0, s.attestor);
    assert_eq!(
        s.client.get_attestation(&id),
        Some(Attestation {
            verdict: Verdict::Warn,
            risk_score: 55,
            attested_at: 42,
        })
    );
}

#[test]
fn attest_emits_event() {
    let s = setup();
    let id = check_id(&s.env, 1);

    s.client.attest(&id, &Verdict::Allow, &3);

    assert_eq!(
        s.env.events().all(),
        [CheckAttested {
            check_id: id,
            verdict: Verdict::Allow,
            risk_score: 3,
        }
        .to_xdr(&s.env, &s.contract_id)]
    );
}

#[test]
fn attest_twice_fails() {
    let s = setup();
    let id = check_id(&s.env, 9);
    s.client.attest(&id, &Verdict::Allow, &0);

    assert_eq!(
        s.client.try_attest(&id, &Verdict::Block, &100),
        Err(Ok(Error::AlreadyAttested))
    );
    assert_eq!(
        s.client.get_attestation(&id).unwrap().verdict,
        Verdict::Allow
    );
}

#[test]
fn attest_rejects_out_of_range_score() {
    let s = setup();
    let id = check_id(&s.env, 2);

    assert_eq!(
        s.client
            .try_attest(&id, &Verdict::Block, &(MAX_RISK_SCORE + 1)),
        Err(Ok(Error::RiskScoreOutOfRange))
    );
}

#[test]
fn rotated_attestor_is_the_one_authorized() {
    let s = setup();
    let new_attestor = Address::generate(&s.env);
    s.client.set_attestor(&new_attestor);

    s.client.attest(&check_id(&s.env, 3), &Verdict::Allow, &10);

    assert_eq!(s.env.auths()[0].0, new_attestor);
}
