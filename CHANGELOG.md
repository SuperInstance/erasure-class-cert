# Changelog

## 0.1.0

- Class-check a `forget-cert` receipt against a declared erasure class
  without replacing the four `forget-cert` verdicts.
- Return `ChainDeleted`, `OutputSuppressed`, `InfluenceUnchecked`,
  `InfluenceChecked`, or `ClassForged`.
- Reach `InfluenceChecked` only when a named external check supplies its
  inputs and denominator. Otherwise an influence claim is
  `InfluenceUnchecked`, which is not an acceptance.
- Bind the identity whose record was deleted with `continuity-cert` 0.1.0.
- Emit a `receipt-ledger` 0.1.0 receipt for the class ruling.
- Refuse a `forget-cert` erasure presented as model-influence elimination
  or as GDPR-complete erasure of model influence.
- Unpublished. `publish = false`.
