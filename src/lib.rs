//! Certificate that keeps three erasure claims from collapsing into one verdict.
//!
//! `forget-cert` 0.1.0 already returns `ErasedLogical`, `ErasedCryptographic`,
//! `NotErased`, or `Forged` for a chain-bound deletion. That verdict is not
//! output suppression, and it is not elimination of a data point's influence
//! on a model. This crate takes the forget-cert receipt, a declared erasure
//! class, and, only when influence elimination is claimed, a named external
//! check. It returns one of five class verdicts and leaves the forget-cert
//! verdict unchanged.
//!
//! The crate does not run RULER. The crate does not decide GDPR Article 17.
//! A real influence metric stays `CouldNotLook` until the named check supplies
//! its own inputs and denominator.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod class;
mod fixture;

pub use class::{
    verify_class, ClassClaim, ClassRuling, ClassVerdict, ErasureClass, NamedCheck,
    SuppressionReceipt, ACTOR,
};
pub use continuity_cert::{Identity, IdentityId};
pub use fixture::{
    complete_influence_check, crypto_fixture, incomplete_influence_check, logical_fixture,
    suppression_receipt, unerasable_logical_receipt, ChainFixture,
};
pub use forget_cert::{ErasureReceipt, ErasureStore, ErasureVerdict};
pub use honest_core::{Refusal, Verdict};
pub use receipt_ledger::{digest_hex, Receipt};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
