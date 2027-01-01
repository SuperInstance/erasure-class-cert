# arXiv:2605.27569v3

Label: [verified-by-fetch], not re-measured
Fetched: 2027-01-01
URL: https://arxiv.org/abs/2605.27569v3
Version on the fetched page: arXiv:2605.27569v3 [cs.AI], 19 Aug 2026
Authors named on the page: Georgina Cosma and Axel Finke
Title: RULER: Representation-Level Verification of Machine Unlearning
License line on the page: CC BY 4.0

This crate does not run RULER. The figures below are the authors'
reported results. They were not re-measured here.

## What the abstract says

The abstract says current protocols verify machine unlearning at the
output level through membership inference, retain accuracy, and
forget-set accuracy, and that a model can satisfy all three whilst still
encoding forgotten records in its intermediate representations.

The abstract says four approximate unlearning methods all pass
output-level evaluation, and that under a linear mixed-effects model M2
detects significant residuals in 10 of 12 conditions (p<0.05), with all
four methods significant at the highest forget fraction.

Denominator stated by the paper: 12 method-fraction conditions. The
10/12 figure is the authors' result.

## What the limitation note says

The fetched HTML limitation note says:

> The metrics are technical verification tools rather than legal compliance tests under GDPR Article 17; they characterise representational residuals, not regulatory adequacy.

## How this crate uses the paper

The paper is the reason an output-level pass is not treated as influence
elimination, and the reason a real influence metric stays CouldNotLook
until a named check supplies its own inputs and denominator. Naming
RULER as that check would still not make this crate run RULER.
