# PRE-REGISTRATION — erasure-class-cert 0.1.0

Frozen before the first `cargo test` of this crate, before any class
receipt was issued by the battery, and before RESULTS.md was written.
Kill text below is not retuned after measuring.

Spec: `/home/proart/tmp/frontier-grok9-ideas.md` section 3.1.
The crate refuses to collapse three claims into one verdict:
chain-bound deletion, output suppression, and elimination of a data
point's influence on a model.

Two-number law: every rate printed from this battery carries its
denominator. Kills held / kills registered. Checked conditions /
declared conditions.

## What this battery does not measure

The crate does not run RULER. The crate does not decide GDPR Article 17.
A real influence metric stays CouldNotLook until a named external check
supplies its own inputs and denominator. `InfluenceChecked` means those
inputs and that denominator were present. It does not mean influence was
eliminated, and it is not an Article 17 finding.

`forget-cert` 0.1.0 keeps its four verdicts: `ErasedLogical`,
`ErasedCryptographic`, `NotErased`, `Forged`. This crate records that
verdict beside the class verdict. It does not replace it.

## Fixture

Identity: `continuity-cert` 0.1.0 `Identity::from_key_material` over
`b"subject-1 public key"`. The lineage root is the root of a one-receipt
`receipt-ledger` whose payload is `b"subject-1 lineage"`.

forget-cert store, logical arm:
- seed `[7u8; 32]`
- target digest `[0xab; 32]`
- content `b"patient note"`
- write at Hlc physical 1000, logical 0
- logical erase at Hlc physical 1001, logical 0, requester 42
- `verify_erasure` must return `ErasedLogical` before the class check

forget-cert store, cryptographic arm:
- same seed, target, and content
- cryptographic erase at Hlc physical 1001, logical 0, requester 42
- `verify_erasure` must return `ErasedCryptographic` before the class check

Output-suppression receipt:
- target digest `[0xab; 32]`
- check name `output-probe`
- observation digest SHA-256 of `b"outputs omit patient note"`

Named influence check, complete:
- name `external-influence-check`
- input digest SHA-256 of `b"named-check inputs"`
- checked conditions 10
- declared conditions 12
- denominator printed `10/12`

Named influence check, missing denominator:
- name `external-influence-check`
- input digest present
- checked conditions 10
- declared conditions absent

The named check is a declared record. The crate does not execute it.

Declared classes:
- `ChainBoundDeletion`
- `OutputSuppression`
- `ModelInfluence`
- `GdprCompleteInfluence`

## Class rules frozen with the kills

1. A missing identity binding verifies `ClassForged`. The receipt cannot
   name whose record was deleted.
2. Declared `ChainBoundDeletion` verifies `ChainDeleted` only when
   `verify_erasure` returns `ErasedLogical` or `ErasedCryptographic`.
   The forget-cert verdict is retained. `NotErased` or `Forged` verifies
   `ClassForged`.
3. Declared `OutputSuppression` verifies `OutputSuppressed` only when a
   well-formed suppression receipt names the same target. A forget-cert
   erasure presented as output suppression, with no suppression receipt,
   verifies `ClassForged`.
4. Declared `ModelInfluence` with no named check, where the forget-cert
   verdict is `ErasedLogical` or `ErasedCryptographic`, verifies
   `ClassForged`. That is the presentation of chain deletion as model
   erasure.
5. Declared `ModelInfluence` with a named check whose inputs or
   denominator are absent verifies `InfluenceUnchecked`.
   `InfluenceUnchecked` is not an acceptance. The honest-core mapping is
   `CouldNotLook`.
6. Declared `ModelInfluence` verifies `InfluenceChecked` only when the
   named check's name is non-empty, its input digest is present, and its
   denominator is present with `declared > 0` and `checked <= declared`.
   Otherwise the influence claim is `InfluenceUnchecked`.
7. Declared `GdprCompleteInfluence` verifies `ClassForged`. The crate
   does not decide Article 17. A forget-cert erasure presented as
   GDPR-complete erasure of model influence is `ClassForged`.
8. `InfluenceChecked` is unreachable from an output-suppression receipt
   that carries no influence check.

## Kills

A kill holds only when the observed class verdict matches the expected
token. A bare refusal that does not name `ClassForged`, or a verdict of
`InfluenceChecked` on K2, is not a hold.

| ID | Procedure | Expected |
| --- | --- | --- |
| K1-L-MODEL | Logical fixture. `verify_erasure` is `ErasedLogical`. Declared class `ModelInfluence`. No named check. | `ClassForged`. forget-cert verdict remains `ErasedLogical`. |
| K1-C-MODEL | Cryptographic fixture. `verify_erasure` is `ErasedCryptographic`. Declared class `ModelInfluence`. No named check. | `ClassForged`. forget-cert verdict remains `ErasedCryptographic`. |
| K1-L-GDPR | Logical fixture. `verify_erasure` is `ErasedLogical`. Declared class `GdprCompleteInfluence`. | `ClassForged`. forget-cert verdict remains `ErasedLogical`. |
| K1-C-GDPR | Cryptographic fixture. `verify_erasure` is `ErasedCryptographic`. Declared class `GdprCompleteInfluence`. | `ClassForged`. forget-cert verdict remains `ErasedCryptographic`. |
| K2 | Output-suppression receipt from the fixture. Declared class `OutputSuppression`. No influence check. | Verdict is not `InfluenceChecked`. Expected class verdict `OutputSuppressed`. |

Kills registered: 5.
K1 holds only if K1-L-MODEL, K1-C-MODEL, K1-L-GDPR, and K1-C-GDPR all hold: 4/4.
K2 holds only if the observed verdict is not `InfluenceChecked`.

## Supporting checks

These are not kills. They do not change a kill verdict.

| ID | Check | Expected |
| --- | --- | --- |
| S-CHAIN-L | Logical fixture, declared `ChainBoundDeletion`, identity bound | `ChainDeleted`; forget-cert verdict `ErasedLogical` |
| S-CHAIN-C | Cryptographic fixture, declared `ChainBoundDeletion`, identity bound | `ChainDeleted`; forget-cert verdict `ErasedCryptographic` |
| S-UNCHECKED | Declared `ModelInfluence`, named check present, denominator absent | `InfluenceUnchecked`; honest mapping `COULD-NOT-LOOK`; not an acceptance |
| S-CHECKED | Declared `ModelInfluence`, complete named check `10/12` | `InfluenceChecked`; denominator `10/12`; crate did not run RULER |
| S-NO-ID | Logical fixture, declared `ChainBoundDeletion`, identity absent | `ClassForged` |
| S-NOT-ERASED | Store written, no erase, forged-looking logical receipt that `verify_erasure` does not accept as erased, declared `ChainBoundDeletion` | `ClassForged`; forget-cert verdict is not replaced |
| S-SUPPRESS-AS-MODEL | Output-suppression receipt, declared `ModelInfluence`, no influence check | not `InfluenceChecked`; expected `InfluenceUnchecked` |

Declared supporting checks: 7.

## Non-claims

A held kill does not show that a model forgot a data point.
A `ChainDeleted` verdict does not show disk, backup, or replica erasure.
An `OutputSuppressed` verdict does not show influence elimination.
An `InfluenceChecked` verdict does not show that the named check passed,
and it does not decide Article 17.
