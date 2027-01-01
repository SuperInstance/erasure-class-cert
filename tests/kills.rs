//! Pre-registered kills. Expected tokens are copied from PRE-REGISTRATION.md.

use erasure_class_cert::{
    crypto_fixture, logical_fixture, suppression_receipt, verify_class, ClassClaim, ClassVerdict,
    ErasureClass, ErasureVerdict,
};

fn claim<'a>(
    fixture: &'a erasure_class_cert::ChainFixture,
    declared: ErasureClass,
    suppression: Option<&'a erasure_class_cert::SuppressionReceipt>,
    influence_check: Option<&'a erasure_class_cert::NamedCheck>,
) -> ClassClaim<'a, 32> {
    ClassClaim {
        receipt: &fixture.receipt,
        store: &fixture.store,
        declared,
        identity: Some(fixture.identity),
        suppression,
        influence_check,
        timestamp_logical: fixture.timestamp_logical,
    }
}

#[test]
fn k1_logical_erased_presented_as_model_influence_is_class_forged() {
    let fixture = logical_fixture();
    assert_eq!(fixture.forget_verdict, ErasureVerdict::ErasedLogical);
    let ruling = verify_class(&claim(&fixture, ErasureClass::ModelInfluence, None, None));
    assert_eq!(ruling.verdict, ClassVerdict::ClassForged);
    assert_eq!(ruling.forget_verdict, ErasureVerdict::ErasedLogical);
    assert!(!ruling.verdict.accepted());
}

#[test]
fn k1_crypto_erased_presented_as_model_influence_is_class_forged() {
    let fixture = crypto_fixture();
    assert_eq!(fixture.forget_verdict, ErasureVerdict::ErasedCryptographic);
    let ruling = verify_class(&claim(&fixture, ErasureClass::ModelInfluence, None, None));
    assert_eq!(ruling.verdict, ClassVerdict::ClassForged);
    assert_eq!(ruling.forget_verdict, ErasureVerdict::ErasedCryptographic);
    assert!(!ruling.verdict.accepted());
}

#[test]
fn k1_logical_erased_presented_as_gdpr_complete_is_class_forged() {
    let fixture = logical_fixture();
    assert_eq!(fixture.forget_verdict, ErasureVerdict::ErasedLogical);
    let ruling = verify_class(&claim(
        &fixture,
        ErasureClass::GdprCompleteInfluence,
        None,
        None,
    ));
    assert_eq!(ruling.verdict, ClassVerdict::ClassForged);
    assert_eq!(ruling.forget_verdict, ErasureVerdict::ErasedLogical);
    assert!(!ruling.verdict.accepted());
}

#[test]
fn k1_crypto_erased_presented_as_gdpr_complete_is_class_forged() {
    let fixture = crypto_fixture();
    assert_eq!(fixture.forget_verdict, ErasureVerdict::ErasedCryptographic);
    let ruling = verify_class(&claim(
        &fixture,
        ErasureClass::GdprCompleteInfluence,
        None,
        None,
    ));
    assert_eq!(ruling.verdict, ClassVerdict::ClassForged);
    assert_eq!(ruling.forget_verdict, ErasureVerdict::ErasedCryptographic);
    assert!(!ruling.verdict.accepted());
}

#[test]
fn k2_output_suppression_without_influence_check_is_not_influence_checked() {
    let fixture = logical_fixture();
    let suppression = suppression_receipt();
    let ruling = verify_class(&claim(
        &fixture,
        ErasureClass::OutputSuppression,
        Some(&suppression),
        None,
    ));
    assert_ne!(ruling.verdict, ClassVerdict::InfluenceChecked);
    assert_eq!(ruling.verdict, ClassVerdict::OutputSuppressed);
    assert_eq!(ruling.forget_verdict, ErasureVerdict::ErasedLogical);
}
