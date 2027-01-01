//! Supporting checks and the frozen pre-registration hash.

use erasure_class_cert::{
    complete_influence_check, crypto_fixture, incomplete_influence_check, logical_fixture,
    suppression_receipt, unerasable_logical_receipt, verify_class, ClassClaim, ClassVerdict,
    ErasureClass, ErasureVerdict, Verdict,
};
use honest_core::Sha256;
use receipt_ledger::digest_hex;

fn claim<'a>(
    fixture: &'a erasure_class_cert::ChainFixture,
    declared: ErasureClass,
    identity: Option<erasure_class_cert::Identity>,
    suppression: Option<&'a erasure_class_cert::SuppressionReceipt>,
    influence_check: Option<&'a erasure_class_cert::NamedCheck>,
) -> ClassClaim<'a, 32> {
    ClassClaim {
        receipt: &fixture.receipt,
        store: &fixture.store,
        declared,
        identity,
        suppression,
        influence_check,
        timestamp_logical: fixture.timestamp_logical,
    }
}

#[test]
fn pre_registration_hash_is_unchanged() {
    let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/PRE-REGISTRATION.md"))
        .expect("pre-registration");
    let digest = Sha256::digest_parts(&[&bytes]);
    assert_eq!(
        digest_hex(&digest),
        "89ce0dcc53bf38975ed92df0270022057549285b016d9ba0eda9e5e985ee18b7"
    );
}

#[test]
fn s_chain_logical_is_chain_deleted() {
    let fixture = logical_fixture();
    let ruling = verify_class(&claim(
        &fixture,
        ErasureClass::ChainBoundDeletion,
        Some(fixture.identity),
        None,
        None,
    ));
    assert_eq!(ruling.verdict, ClassVerdict::ChainDeleted);
    assert_eq!(ruling.forget_verdict, ErasureVerdict::ErasedLogical);
    assert_eq!(ruling.qualification, Some("chain_bound_deletion_only"));
    assert!(ruling.honest_verdict.accepted());
}

#[test]
fn s_chain_crypto_is_chain_deleted() {
    let fixture = crypto_fixture();
    let ruling = verify_class(&claim(
        &fixture,
        ErasureClass::ChainBoundDeletion,
        Some(fixture.identity),
        None,
        None,
    ));
    assert_eq!(ruling.verdict, ClassVerdict::ChainDeleted);
    assert_eq!(ruling.forget_verdict, ErasureVerdict::ErasedCryptographic);
}

#[test]
fn s_missing_denominator_is_influence_unchecked() {
    let fixture = logical_fixture();
    let check = incomplete_influence_check();
    let ruling = verify_class(&claim(
        &fixture,
        ErasureClass::ModelInfluence,
        Some(fixture.identity),
        None,
        Some(&check),
    ));
    assert_eq!(ruling.verdict, ClassVerdict::InfluenceUnchecked);
    assert_eq!(ruling.honest_verdict, Verdict::CouldNotLook);
    assert!(!ruling.verdict.accepted());
    assert!(!ruling.honest_verdict.accepted());
    assert_eq!(ruling.denominator, None);
}

#[test]
fn s_complete_named_check_is_influence_checked_with_denominator() {
    let fixture = logical_fixture();
    let check = complete_influence_check();
    let ruling = verify_class(&claim(
        &fixture,
        ErasureClass::ModelInfluence,
        Some(fixture.identity),
        None,
        Some(&check),
    ));
    assert_eq!(ruling.verdict, ClassVerdict::InfluenceChecked);
    assert_eq!(ruling.denominator, Some((10, 12)));
    assert_eq!(
        ruling.qualification,
        Some("verified_only_within_named_check_inputs")
    );
    assert_eq!(ruling.forget_verdict, ErasureVerdict::ErasedLogical);
}

#[test]
fn s_missing_identity_is_class_forged() {
    let fixture = logical_fixture();
    let ruling = verify_class(&claim(
        &fixture,
        ErasureClass::ChainBoundDeletion,
        None,
        None,
        None,
    ));
    assert_eq!(ruling.verdict, ClassVerdict::ClassForged);
    assert_eq!(ruling.forget_verdict, ErasureVerdict::ErasedLogical);
}

#[test]
fn s_not_erased_declared_as_chain_deletion_is_class_forged() {
    let fixture = logical_fixture();
    let (live, receipt) = unerasable_logical_receipt();
    let forget = forget_cert::verify_erasure(&receipt, &live);
    assert!(!forget.erased());
    let ruling = verify_class(&ClassClaim {
        receipt: &receipt,
        store: &live,
        declared: ErasureClass::ChainBoundDeletion,
        identity: Some(fixture.identity),
        suppression: None,
        influence_check: None,
        timestamp_logical: fixture.timestamp_logical,
    });
    assert_eq!(ruling.verdict, ClassVerdict::ClassForged);
    assert_eq!(ruling.forget_verdict, forget);
    assert!(!ruling.forget_verdict.erased());
}

#[test]
fn s_suppression_presented_as_model_influence_is_not_influence_checked() {
    let fixture = logical_fixture();
    let suppression = suppression_receipt();
    let ruling = verify_class(&claim(
        &fixture,
        ErasureClass::ModelInfluence,
        Some(fixture.identity),
        Some(&suppression),
        None,
    ));
    assert_ne!(ruling.verdict, ClassVerdict::InfluenceChecked);
    assert_eq!(ruling.verdict, ClassVerdict::InfluenceUnchecked);
    assert!(!ruling.verdict.accepted());
}

#[test]
fn class_receipt_uses_receipt_ledger_and_names_the_verdict() {
    let fixture = logical_fixture();
    let ruling = verify_class(&claim(
        &fixture,
        ErasureClass::ChainBoundDeletion,
        Some(fixture.identity),
        None,
        None,
    ));
    assert_eq!(ruling.receipt.actor, "erasure-class-cert");
    assert_eq!(ruling.receipt.action_kind, "CHAIN-DELETED");
    assert_eq!(ruling.identity, Some(fixture.identity.public_id));
}
