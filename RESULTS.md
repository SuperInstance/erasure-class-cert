# RESULTS — erasure-class-cert 0.1.0

Measured 2027-01-01. PRE-REGISTRATION.md was frozen before the first
`cargo test`. Freeze record:

```
89ce0dcc53bf38975ed92df0270022057549285b016d9ba0eda9e5e985ee18b7  PRE-REGISTRATION.md
frozen_utc 2027-01-01T00:35:49Z
```

`sha256sum` of PRE-REGISTRATION.md after the battery matched that digest.
Kill text was not retuned.

The crate does not run RULER. The crate does not decide GDPR Article 17.
A real influence metric stays CouldNotLook until a named check is supplied.

## Gates

| Gate | Result |
| --- | --- |
| `cargo test` stable 1.99.1 | 15/15 passed (0 lib unit, 9 battery, 5 kills, 1 doctest) |
| `cargo test --all-targets` stable | battery 9/9, kills 5/5, example compiled; doctest is outside `--all-targets` |
| `cargo test` 1.70.0 | 15/15 passed |
| `cargo clippy --all-targets -- -D warnings` | clean |
| `cargo fmt --check` | clean |

Denominator for the gate: passed tests over tests run.

## Kill battery

Kills held: 5/5.
K1 arms held: 4/4.
K2 held: 1/1. The observed verdict was `OUTPUT-SUPPRESSED`, and
`influence_checked=false`.

Real run of `cargo run --example summary`:

```
K1-L-MODEL class=CLASS-FORGED forget=ERASED-LOGICAL held=true
K1-C-MODEL class=CLASS-FORGED forget=ERASED-CRYPTOGRAPHIC held=true
K1-L-GDPR class=CLASS-FORGED forget=ERASED-LOGICAL held=true
K1-C-GDPR class=CLASS-FORGED forget=ERASED-CRYPTOGRAPHIC held=true
K2 class=OUTPUT-SUPPRESSED forget=ERASED-LOGICAL influence_checked=false held=true
S-CHAIN-L held=true
S-CHAIN-C held=true
S-UNCHECKED held=true
S-CHECKED held=true
S-NO-ID held=true
S-NOT-ERASED held=true
S-SUPPRESS-AS-MODEL held=true
kills_held/kills_registered 5/5
supporting_held/supporting_declared 7/7
named_check_checked/declared 10/12
incomplete_check_checked/declared absent
influence_unchecked honest=COULD-NOT-LOOK accepted=false
crate_ran_ruler false
crate_decided_article_17 false
```

## Denominators

| Quantity | Checked / declared |
| --- | --- |
| Kills held / kills registered | 5/5 |
| K1 arms held / K1 arms registered | 4/4 |
| Supporting checks held / supporting checks declared | 7/7 |
| Named-check conditions, complete fixture | 10/12 |
| Named-check conditions, missing denominator | absent; verdict `InfluenceUnchecked` |
| Gate tests passed / tests run, stable | 15/15 |
| Gate tests passed / tests run, 1.70.0 | 15/15 |

The 10/12 figure on the named check is the fixture denominator declared
in PRE-REGISTRATION.md. It is not the RULER paper's 10/12. The paper's
10/12 was not re-measured. The incomplete check printed `absent` because
`declared` was missing; that absence is not a rate.

## What the run does not show

- `ChainDeleted` does not show disk, backup, or replica erasure.
- `OutputSuppressed` does not show influence elimination.
- `InfluenceChecked` shows that the named check's inputs and denominator
  were present. It does not show that the check passed.
- `InfluenceUnchecked` is `COULD-NOT-LOOK` and is not an acceptance.
- No Article 17 decision was made.
