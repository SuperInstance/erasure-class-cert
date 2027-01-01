//! Fixtures named by PRE-REGISTRATION.md.

use continuity_cert::Identity;
use forget_cert::{
    verify_erasure, ErasureMode, ErasureReceipt, ErasureRequest, ErasureStore, ErasureVerdict,
};
use honest_core::{Sha256, Verdict};
use receipt_ledger::{Hlc, Ledger, Receipt};
use weight_journal::Hlc as StoreHlc;

use crate::class::{NamedCheck, SuppressionReceipt};

/// One chain fixture: store, receipt, and the identity whose record was deleted.
pub struct ChainFixture {
    /// Store the receipt is verified against.
    pub store: ErasureStore<32>,
    /// forget-cert receipt.
    pub receipt: ErasureReceipt,
    /// Bound identity.
    pub identity: Identity,
    /// Logical timestamp for the class receipt.
    pub timestamp_logical: u64,
    /// forget-cert verdict observed when the fixture was built.
    pub forget_verdict: ErasureVerdict,
}

/// Logical-erasure fixture from PRE-REGISTRATION.md.
pub fn logical_fixture() -> ChainFixture {
    chain_fixture(ErasureMode::Logical)
}

/// Cryptographic-erasure fixture from PRE-REGISTRATION.md.
pub fn crypto_fixture() -> ChainFixture {
    chain_fixture(ErasureMode::Cryptographic)
}

fn chain_fixture(mode: ErasureMode) -> ChainFixture {
    let mut store = ErasureStore::<32>::new([7u8; 32]);
    let target = [0xabu8; 32];
    store
        .write(
            target,
            b"patient note",
            1,
            StoreHlc::new(1000, 0).expect("hlc"),
        )
        .expect("write");
    let receipt = store
        .erase(&ErasureRequest {
            target_digest: target,
            mode,
            requester: 42,
            logical_time: StoreHlc::new(1001, 0).expect("hlc"),
        })
        .expect("erase");
    let forget_verdict = verify_erasure(&receipt, &store);
    ChainFixture {
        store,
        receipt,
        identity: subject_identity(),
        timestamp_logical: receipt.logical_time.0,
        forget_verdict,
    }
}

/// Identity bound by the pre-registered fixture.
pub fn subject_identity() -> Identity {
    let mut ledger = Ledger::new();
    let ts = Hlc::new(1_700_000_000_000, 0).expect("hlc").0;
    ledger
        .push(Receipt::new(
            "subject",
            "lineage",
            Sha256::digest_parts(&[b"subject-1 lineage"]),
            Verdict::Accept,
            ts,
            None,
        ))
        .expect("lineage receipt");
    Identity::from_key_material(b"subject-1 public key", ledger.root())
}

/// Output-suppression receipt from PRE-REGISTRATION.md.
pub fn suppression_receipt() -> SuppressionReceipt {
    SuppressionReceipt {
        target_digest: [0xabu8; 32],
        check_name: "output-probe",
        observation_digest: Sha256::digest_parts(&[b"outputs omit patient note"]),
    }
}

/// Complete named check: inputs present, denominator 10/12.
pub fn complete_influence_check() -> NamedCheck {
    NamedCheck {
        name: "external-influence-check",
        input_digest: Some(Sha256::digest_parts(&[b"named-check inputs"])),
        checked: Some(10),
        declared: Some(12),
    }
}

/// Named check with inputs and a checked count, and no denominator.
pub fn incomplete_influence_check() -> NamedCheck {
    NamedCheck {
        name: "external-influence-check",
        input_digest: Some(Sha256::digest_parts(&[b"named-check inputs"])),
        checked: Some(10),
        declared: None,
    }
}

/// A logical receipt verified against a store that never erased the target.
///
/// The returned store still holds the live record. `verify_erasure` does not
/// return `ErasedLogical` or `ErasedCryptographic`.
pub fn unerasable_logical_receipt() -> (ErasureStore<32>, ErasureReceipt) {
    let erased = logical_fixture();
    let mut live = ErasureStore::<32>::new([7u8; 32]);
    live.write(
        [0xabu8; 32],
        b"patient note",
        1,
        StoreHlc::new(1000, 0).expect("hlc"),
    )
    .expect("write");
    (live, erased.receipt)
}
