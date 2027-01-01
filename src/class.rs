//! Class verification. The five verdicts stay distinct.

use continuity_cert::{Identity, IdentityId};
use forget_cert::{verify_erasure, ErasureReceipt, ErasureStore, ErasureVerdict};
use honest_core::{Refusal, Sha256, Verdict};
use receipt_ledger::{digest_hex, Receipt};

/// Actor label written on every class receipt.
pub const ACTOR: &str = "erasure-class-cert";

/// The erasure class the caller declares.
///
/// These four declarations are not interchangeable. A chain-bound deletion
/// receipt does not become model-influence elimination by being renamed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErasureClass {
    /// Chain-bound deletion, the claim `forget-cert` already checks.
    ChainBoundDeletion,
    /// The system's outputs no longer show the data point.
    OutputSuppression,
    /// The data point's influence on the model is claimed to be eliminated.
    ModelInfluence,
    /// GDPR-complete erasure of model influence. This crate does not decide
    /// Article 17, so this declaration cannot verify as an acceptance.
    GdprCompleteInfluence,
}

impl ErasureClass {
    /// Stable wire code.
    pub const fn code(self) -> &'static str {
        match self {
            Self::ChainBoundDeletion => "CHAIN-BOUND-DELETION",
            Self::OutputSuppression => "OUTPUT-SUPPRESSION",
            Self::ModelInfluence => "MODEL-INFLUENCE",
            Self::GdprCompleteInfluence => "GDPR-COMPLETE-INFLUENCE",
        }
    }
}

/// A declared output-suppression observation.
///
/// The crate does not query a model. It checks that the receipt names a
/// check and binds an observation digest to the same target as the
/// forget-cert receipt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SuppressionReceipt {
    /// Target digest, matching the forget-cert receipt.
    pub target_digest: [u8; 32],
    /// Name of the output check the caller says was run.
    pub check_name: &'static str,
    /// Digest of the committed output observation.
    pub observation_digest: [u8; 32],
}

impl SuppressionReceipt {
    /// Whether the receipt names a check.
    pub fn well_formed(&self) -> bool {
        !self.check_name.is_empty()
    }
}

/// A named external influence check.
///
/// The crate does not execute the check. `InfluenceChecked` requires the
/// check's own inputs and denominator. A missing piece leaves the claim
/// `InfluenceUnchecked`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NamedCheck {
    /// Name of the external check. The crate does not run it.
    pub name: &'static str,
    /// Digest of the check's own inputs, when supplied.
    pub input_digest: Option<[u8; 32]>,
    /// Conditions the named check reports as checked, when supplied.
    pub checked: Option<u64>,
    /// Conditions the named check declares, when supplied.
    pub declared: Option<u64>,
}

impl NamedCheck {
    /// Whether the named check supplied its inputs and a usable denominator.
    ///
    /// A denominator is usable only when `declared > 0` and
    /// `checked <= declared`.
    pub fn inputs_and_denominator_present(&self) -> bool {
        if self.name.is_empty() {
            return false;
        }
        let (Some(_), Some(checked), Some(declared)) =
            (self.input_digest, self.checked, self.declared)
        else {
            return false;
        };
        declared > 0 && checked <= declared
    }

    /// The attached denominator, when both counts are present and usable.
    pub fn denominator(&self) -> Option<(u64, u64)> {
        match (self.checked, self.declared) {
            (Some(checked), Some(declared)) if declared > 0 && checked <= declared => {
                Some((checked, declared))
            }
            _ => None,
        }
    }
}

/// Class verdict. These five values are the whole vocabulary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClassVerdict {
    /// Chain-bound deletion was shown. The forget-cert verdict is retained.
    ChainDeleted,
    /// An output-suppression receipt was shown for the same target.
    OutputSuppressed,
    /// Influence elimination was claimed, and the named check did not supply
    /// its inputs and denominator. Not an acceptance.
    InfluenceUnchecked,
    /// The named check supplied its inputs and denominator. The crate did
    /// not run that check, and this is not an Article 17 finding.
    InfluenceChecked,
    /// A weaker receipt was presented as a stronger class, the identity was
    /// unbound, or the declared class was not shown.
    ClassForged,
}

impl ClassVerdict {
    /// Stable wire code.
    pub const fn code(self) -> &'static str {
        match self {
            Self::ChainDeleted => "CHAIN-DELETED",
            Self::OutputSuppressed => "OUTPUT-SUPPRESSED",
            Self::InfluenceUnchecked => "INFLUENCE-UNCHECKED",
            Self::InfluenceChecked => "INFLUENCE-CHECKED",
            Self::ClassForged => "CLASS-FORGED",
        }
    }

    /// Whether this class verdict is an acceptance of the declared class.
    ///
    /// `InfluenceUnchecked` is never an acceptance. `InfluenceChecked`
    /// accepts only that the named check's inputs and denominator were
    /// present.
    pub const fn accepted(self) -> bool {
        matches!(
            self,
            Self::ChainDeleted | Self::OutputSuppressed | Self::InfluenceChecked
        )
    }

    /// Qualification printed beside an acceptance. `None` when the verdict
    /// is not an acceptance.
    pub const fn qualification(self) -> Option<&'static str> {
        match self {
            Self::ChainDeleted => Some("chain_bound_deletion_only"),
            Self::OutputSuppressed => Some("output_suppression_only"),
            Self::InfluenceChecked => Some("verified_only_within_named_check_inputs"),
            Self::InfluenceUnchecked | Self::ClassForged => None,
        }
    }

    /// Map onto the closed honest-core vocabulary.
    pub const fn to_honest(self) -> Verdict {
        match self {
            Self::ChainDeleted | Self::OutputSuppressed | Self::InfluenceChecked => Verdict::Accept,
            Self::InfluenceUnchecked => Verdict::CouldNotLook,
            Self::ClassForged => Verdict::refuse(Refusal::UncertifiedClaim),
        }
    }
}

/// Inputs to one class check.
///
/// The forget-cert receipt and the store that receipt is verified against
/// are always required. The named influence check is read only when the
/// declared class claims influence elimination.
pub struct ClassClaim<'a, const N: usize> {
    /// The forget-cert receipt.
    pub receipt: &'a ErasureReceipt,
    /// The store `verify_erasure` checks that receipt against.
    pub store: &'a ErasureStore<N>,
    /// The erasure class the caller declares.
    pub declared: ErasureClass,
    /// Identity whose record was deleted. `continuity-cert` binds it.
    pub identity: Option<Identity>,
    /// Output-suppression receipt, when one is offered.
    pub suppression: Option<&'a SuppressionReceipt>,
    /// Named external check. Used only for an influence claim.
    pub influence_check: Option<&'a NamedCheck>,
    /// Logical timestamp written on the class receipt.
    pub timestamp_logical: u64,
}

/// The class ruling. The forget-cert verdict is retained beside it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClassRuling {
    /// Class verdict.
    pub verdict: ClassVerdict,
    /// forget-cert verdict, not replaced.
    pub forget_verdict: ErasureVerdict,
    /// Class the caller declared.
    pub declared: ErasureClass,
    /// Bound identity, when one was supplied.
    pub identity: Option<IdentityId>,
    /// Checked conditions over declared conditions, when the named check
    /// supplied both.
    pub denominator: Option<(u64, u64)>,
    /// honest-core mapping of the class verdict.
    pub honest_verdict: Verdict,
    /// Acceptance qualification, when the verdict accepts.
    pub qualification: Option<&'static str>,
    /// receipt-ledger receipt for this ruling.
    pub receipt: Receipt,
}

/// Verify a declared erasure class against the supplied receipts.
///
/// The forget-cert verdict is computed with `forget_cert::verify_erasure`
/// and returned unchanged. The class verdict is one of [`ClassVerdict`].
pub fn verify_class<const N: usize>(claim: &ClassClaim<'_, N>) -> ClassRuling {
    let forget_verdict = verify_erasure(claim.receipt, claim.store);
    let verdict = class_verdict(claim, &forget_verdict);
    let denominator = claim.influence_check.and_then(NamedCheck::denominator);
    let honest_verdict = verdict.to_honest();
    let identity = claim.identity.map(|id| id.public_id);
    let payload = payload_digest(claim, &forget_verdict, verdict, denominator);
    let receipt = Receipt::new(
        ACTOR,
        verdict.code(),
        payload,
        honest_verdict,
        claim.timestamp_logical,
        None,
    );
    ClassRuling {
        verdict,
        forget_verdict,
        declared: claim.declared,
        identity,
        denominator,
        honest_verdict,
        qualification: verdict.qualification(),
        receipt,
    }
}

fn class_verdict<const N: usize>(
    claim: &ClassClaim<'_, N>,
    forget_verdict: &ErasureVerdict,
) -> ClassVerdict {
    if claim.identity.is_none() {
        return ClassVerdict::ClassForged;
    }

    match claim.declared {
        ErasureClass::ChainBoundDeletion => {
            if forget_verdict.erased() {
                ClassVerdict::ChainDeleted
            } else {
                ClassVerdict::ClassForged
            }
        }
        ErasureClass::OutputSuppression => match claim.suppression {
            Some(receipt)
                if receipt.well_formed()
                    && receipt.target_digest == claim.receipt.target_digest =>
            {
                ClassVerdict::OutputSuppressed
            }
            _ => ClassVerdict::ClassForged,
        },
        ErasureClass::ModelInfluence => influence_verdict(claim, forget_verdict),
        ErasureClass::GdprCompleteInfluence => ClassVerdict::ClassForged,
    }
}

fn influence_verdict<const N: usize>(
    claim: &ClassClaim<'_, N>,
    forget_verdict: &ErasureVerdict,
) -> ClassVerdict {
    match claim.influence_check {
        Some(check) if check.inputs_and_denominator_present() => ClassVerdict::InfluenceChecked,
        Some(_) => ClassVerdict::InfluenceUnchecked,
        None => {
            // A suppression receipt is not an influence check. With no named
            // check the influence claim stays unchecked.
            if suppression_offered(claim) {
                return ClassVerdict::InfluenceUnchecked;
            }
            // Presenting a forget-cert erasure as model erasure, with no
            // named check, is a forged class.
            if forget_verdict.erased() {
                ClassVerdict::ClassForged
            } else {
                ClassVerdict::InfluenceUnchecked
            }
        }
    }
}

fn suppression_offered<const N: usize>(claim: &ClassClaim<'_, N>) -> bool {
    matches!(
        claim.suppression,
        Some(receipt)
            if receipt.well_formed() && receipt.target_digest == claim.receipt.target_digest
    )
}

fn payload_digest<const N: usize>(
    claim: &ClassClaim<'_, N>,
    forget_verdict: &ErasureVerdict,
    verdict: ClassVerdict,
    denominator: Option<(u64, u64)>,
) -> [u8; 32] {
    let declared = claim.declared.code();
    let class = verdict.code();
    let forget = forget_verdict.code();
    let identity = claim
        .identity
        .map(|id| digest_hex(id.public_id.as_bytes()))
        .unwrap_or_else(|| "unbound".to_string());
    let suppression = claim
        .suppression
        .map(|s| digest_hex(&s.observation_digest))
        .unwrap_or_else(|| "none".to_string());
    let check_name = claim.influence_check.map(|c| c.name).unwrap_or("none");
    let inputs = claim
        .influence_check
        .and_then(|c| c.input_digest)
        .map(|d| digest_hex(&d))
        .unwrap_or_else(|| "none".to_string());
    let denom = match denominator {
        Some((checked, declared_n)) => format!("{checked}/{declared_n}"),
        None => "none".to_string(),
    };
    let receipt_hex = digest_hex(&claim.receipt.receipt_digest);
    Sha256::digest_parts(&[
        b"erasure-class-cert/v1",
        declared.as_bytes(),
        class.as_bytes(),
        forget.as_bytes(),
        receipt_hex.as_bytes(),
        identity.as_bytes(),
        suppression.as_bytes(),
        check_name.as_bytes(),
        inputs.as_bytes(),
        denom.as_bytes(),
    ])
}
