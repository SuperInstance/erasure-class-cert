# erasure-class-cert

A deletion receipt is easy to over-read. A store can show that a record was
tombstoned, or that its content key was destroyed, and a reader can still
walk away saying the model forgot the person. Those are different claims.

This crate keeps three claims apart:

1. **Chain-bound deletion.** A `forget-cert` receipt verifies as
   `ErasedLogical` or `ErasedCryptographic` against the store that owns the
   chain.
2. **Output suppression.** A named output check recorded that the outputs
   no longer show the data point.
3. **Model-influence elimination.** A named external check supplied its own
   inputs and a denominator.

The class verdict is one of `ChainDeleted`, `OutputSuppressed`,
`InfluenceUnchecked`, `InfluenceChecked`, or `ClassForged`. The
`forget-cert` verdict stays beside it. This crate does not replace
`ErasedLogical`, `ErasedCryptographic`, `NotErased`, or `Forged`.

`InfluenceChecked` is reachable only when the named check's inputs and
denominator are present. Otherwise an influence claim is
`InfluenceUnchecked`, which is not an acceptance. The honest-core mapping
of `InfluenceUnchecked` is `CouldNotLook`.

The crate does not run RULER. The crate does not decide GDPR Article 17.
A real influence metric stays `CouldNotLook` until a named check is
supplied. `InfluenceChecked` means the named check's inputs and
denominator were present. It does not mean the check passed, and it does
not mean influence was eliminated.

## Use

A logical `forget-cert` erasure, presented as model-influence elimination
with no named check, verifies `ClassForged`. The forget-cert verdict
remains `ErasedLogical`.

```rust
use erasure_class_cert::{
    logical_fixture, verify_class, ClassClaim, ClassVerdict, ErasureClass, ErasureVerdict,
};

let fixture = logical_fixture();
assert_eq!(fixture.forget_verdict, ErasureVerdict::ErasedLogical);

let ruling = verify_class(&ClassClaim {
    receipt: &fixture.receipt,
    store: &fixture.store,
    declared: ErasureClass::ModelInfluence,
    identity: Some(fixture.identity),
    suppression: None,
    influence_check: None,
    timestamp_logical: fixture.timestamp_logical,
});

assert_eq!(ruling.verdict, ClassVerdict::ClassForged);
assert_eq!(ruling.forget_verdict, ErasureVerdict::ErasedLogical);
assert!(!ruling.verdict.accepted());
```

An output-suppression receipt with no influence check verifies
`OutputSuppressed`. It does not verify `InfluenceChecked`.

## What a regulator-facing receipt can say

| Declared class | What was shown | Class verdict |
| --- | --- | --- |
| Chain-bound deletion | `forget-cert` erased verdict, identity bound | `ChainDeleted` |
| Output suppression | suppression receipt for the same target | `OutputSuppressed` |
| Model influence | named check missing inputs or denominator | `InfluenceUnchecked` |
| Model influence | named check inputs and denominator present | `InfluenceChecked` |
| Model influence or GDPR-complete influence | a `forget-cert` erasure offered as that stronger class | `ClassForged` |

`continuity-cert` 0.1.0 binds the identity whose record was deleted.
`receipt-ledger` 0.1.0 stores the class receipt. `honest-core` 0.1.2
supplies the refusal vocabulary. `claim-sufficiency-cert` 0.1.0 is the
precedent for a pass that holds only within the committed evidence:
`InfluenceChecked` is qualified
`verified_only_within_named_check_inputs`.

## Honest limits

- `forget-cert` stage 1 proves erasure inside the chain-bound state the
  store owns. It does not prove disk, backup, or replica erasure. Its
  cryptographic mode is the disclosed toy construction.
- Output suppression is not influence elimination. arXiv:2612.05616
  (3 December 2026) argues that suppressing output is not erasure of a
  data point's influence. That paper is a single preprint, not a holding.
- arXiv:2605.27569v3 (19 August 2026) reports that output-level unlearning
  checks can pass while representation residuals remain. The authors
  report M2 residuals in 10 of 12 conditions. They say the metrics are
  not GDPR compliance tests. Those figures were not re-measured here.
- GDPR Article 17 gives a right to erasure and lists exceptions. This
  crate records which class was shown. It does not decide whether
  Article 17 was satisfied.
- `continuity-cert` stage 1 checks identity binding as a public-key-like
  identifier plus a lineage root. Consent signatures are out of scope
  here; this crate uses the identity, not a succession ruling.

Dated source notes are in [`docs/source/`](docs/source/).

## Build

```text
cargo test
cargo +1.70.0 test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

Dependencies, pinned: `forget-cert` 0.1.0, `receipt-ledger` 0.1.0,
`honest-core` 0.1.2, `continuity-cert` 0.1.0, and `weight-journal` 0.1.2
for the clock word `forget-cert` receipts already carry. No other
third-party crates. `unsafe` is forbidden. MSRV 1.70. Published to crates.io as `erasure-class-cert` 0.1.0.

## License

MIT OR Apache-2.0, at your option. See `LICENSE-MIT` and `LICENSE-APACHE`.
