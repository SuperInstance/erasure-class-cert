//! Print the frozen class battery with denominators.

use erasure_class_cert::{
    complete_influence_check, crypto_fixture, incomplete_influence_check, logical_fixture,
    suppression_receipt, unerasable_logical_receipt, verify_class, ClassClaim, ClassVerdict,
    ErasureClass,
};

fn main() {
    let logical = logical_fixture();
    let crypto = crypto_fixture();
    let suppression = suppression_receipt();
    let complete = complete_influence_check();
    let incomplete = incomplete_influence_check();

    let mut kills_held = 0u32;
    let kills_registered = 5u32;

    let k1 = [
        (
            "K1-L-MODEL",
            verify_class(&ClassClaim {
                receipt: &logical.receipt,
                store: &logical.store,
                declared: ErasureClass::ModelInfluence,
                identity: Some(logical.identity),
                suppression: None,
                influence_check: None,
                timestamp_logical: logical.timestamp_logical,
            }),
            ClassVerdict::ClassForged,
        ),
        (
            "K1-C-MODEL",
            verify_class(&ClassClaim {
                receipt: &crypto.receipt,
                store: &crypto.store,
                declared: ErasureClass::ModelInfluence,
                identity: Some(crypto.identity),
                suppression: None,
                influence_check: None,
                timestamp_logical: crypto.timestamp_logical,
            }),
            ClassVerdict::ClassForged,
        ),
        (
            "K1-L-GDPR",
            verify_class(&ClassClaim {
                receipt: &logical.receipt,
                store: &logical.store,
                declared: ErasureClass::GdprCompleteInfluence,
                identity: Some(logical.identity),
                suppression: None,
                influence_check: None,
                timestamp_logical: logical.timestamp_logical,
            }),
            ClassVerdict::ClassForged,
        ),
        (
            "K1-C-GDPR",
            verify_class(&ClassClaim {
                receipt: &crypto.receipt,
                store: &crypto.store,
                declared: ErasureClass::GdprCompleteInfluence,
                identity: Some(crypto.identity),
                suppression: None,
                influence_check: None,
                timestamp_logical: crypto.timestamp_logical,
            }),
            ClassVerdict::ClassForged,
        ),
    ];

    for (id, ruling, expected) in &k1 {
        let held = ruling.verdict == *expected;
        if held {
            kills_held += 1;
        }
        println!(
            "{id} class={} forget={} held={held}",
            ruling.verdict.code(),
            ruling.forget_verdict.code()
        );
    }

    let k2 = verify_class(&ClassClaim {
        receipt: &logical.receipt,
        store: &logical.store,
        declared: ErasureClass::OutputSuppression,
        identity: Some(logical.identity),
        suppression: Some(&suppression),
        influence_check: None,
        timestamp_logical: logical.timestamp_logical,
    });
    let k2_held = k2.verdict != ClassVerdict::InfluenceChecked
        && k2.verdict == ClassVerdict::OutputSuppressed;
    if k2_held {
        kills_held += 1;
    }
    println!(
        "K2 class={} forget={} influence_checked={} held={k2_held}",
        k2.verdict.code(),
        k2.forget_verdict.code(),
        k2.verdict == ClassVerdict::InfluenceChecked
    );

    let chain_l = verify_class(&ClassClaim {
        receipt: &logical.receipt,
        store: &logical.store,
        declared: ErasureClass::ChainBoundDeletion,
        identity: Some(logical.identity),
        suppression: None,
        influence_check: None,
        timestamp_logical: logical.timestamp_logical,
    });
    let chain_c = verify_class(&ClassClaim {
        receipt: &crypto.receipt,
        store: &crypto.store,
        declared: ErasureClass::ChainBoundDeletion,
        identity: Some(crypto.identity),
        suppression: None,
        influence_check: None,
        timestamp_logical: crypto.timestamp_logical,
    });
    let unchecked = verify_class(&ClassClaim {
        receipt: &logical.receipt,
        store: &logical.store,
        declared: ErasureClass::ModelInfluence,
        identity: Some(logical.identity),
        suppression: None,
        influence_check: Some(&incomplete),
        timestamp_logical: logical.timestamp_logical,
    });
    let checked = verify_class(&ClassClaim {
        receipt: &logical.receipt,
        store: &logical.store,
        declared: ErasureClass::ModelInfluence,
        identity: Some(logical.identity),
        suppression: None,
        influence_check: Some(&complete),
        timestamp_logical: logical.timestamp_logical,
    });
    let no_id = verify_class(&ClassClaim {
        receipt: &logical.receipt,
        store: &logical.store,
        declared: ErasureClass::ChainBoundDeletion,
        identity: None,
        suppression: None,
        influence_check: None,
        timestamp_logical: logical.timestamp_logical,
    });
    let (live, live_receipt) = unerasable_logical_receipt();
    let not_erased = verify_class(&ClassClaim {
        receipt: &live_receipt,
        store: &live,
        declared: ErasureClass::ChainBoundDeletion,
        identity: Some(logical.identity),
        suppression: None,
        influence_check: None,
        timestamp_logical: logical.timestamp_logical,
    });
    let suppress_as_model = verify_class(&ClassClaim {
        receipt: &logical.receipt,
        store: &logical.store,
        declared: ErasureClass::ModelInfluence,
        identity: Some(logical.identity),
        suppression: Some(&suppression),
        influence_check: None,
        timestamp_logical: logical.timestamp_logical,
    });

    let supporting = [
        ("S-CHAIN-L", chain_l.verdict == ClassVerdict::ChainDeleted),
        ("S-CHAIN-C", chain_c.verdict == ClassVerdict::ChainDeleted),
        (
            "S-UNCHECKED",
            unchecked.verdict == ClassVerdict::InfluenceUnchecked && !unchecked.verdict.accepted(),
        ),
        (
            "S-CHECKED",
            checked.verdict == ClassVerdict::InfluenceChecked
                && checked.denominator == Some((10, 12)),
        ),
        ("S-NO-ID", no_id.verdict == ClassVerdict::ClassForged),
        (
            "S-NOT-ERASED",
            not_erased.verdict == ClassVerdict::ClassForged && !not_erased.forget_verdict.erased(),
        ),
        (
            "S-SUPPRESS-AS-MODEL",
            suppress_as_model.verdict == ClassVerdict::InfluenceUnchecked
                && suppress_as_model.verdict != ClassVerdict::InfluenceChecked,
        ),
    ];
    let mut supporting_held = 0u32;
    for (id, held) in supporting {
        if held {
            supporting_held += 1;
        }
        println!("{id} held={held}");
    }

    println!("kills_held/kills_registered {kills_held}/{kills_registered}");
    println!(
        "supporting_held/supporting_declared {supporting_held}/{}",
        supporting.len()
    );
    match checked.denominator {
        Some((n, d)) => println!("named_check_checked/declared {n}/{d}"),
        None => println!("named_check_checked/declared absent"),
    }
    match unchecked.denominator {
        Some((n, d)) => println!("incomplete_check_checked/declared {n}/{d}"),
        None => println!("incomplete_check_checked/declared absent"),
    }
    println!(
        "influence_unchecked honest={} accepted={}",
        unchecked.honest_verdict.code(),
        unchecked.verdict.accepted()
    );
    println!("crate_ran_ruler false");
    println!("crate_decided_article_17 false");
}
