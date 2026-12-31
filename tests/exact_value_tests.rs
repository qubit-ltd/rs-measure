// =============================================================================
//    Copyright (c) 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================
//! Public contracts for exact rational values.

#![cfg(feature = "exact")]

use proptest::prop_assert_eq;
use proptest::proptest;
use qubit_measure::BigInt;
use qubit_measure::BigRational;
use qubit_measure::ExactError;
use qubit_measure::ExactLimits;
use qubit_measure::ExactValue;

#[test]
fn test_exact_value_normalizes_user_literals() {
    for (input, canonical) in [
        ("6/8", "3/4"),
        ("0.75", "3/4"),
        ("-6/-8", "3/4"),
        ("6/-8", "-3/4"),
        ("+.5", "1/2"),
        ("1.", "1"),
        ("-0/-9", "0"),
        ("+001", "1"),
    ] {
        let parsed = input.parse::<ExactValue>().expect("user literal should parse");
        assert_eq!(parsed.to_string(), canonical, "input={input}");
        let strict =
            ExactValue::parse_canonical(canonical, ExactLimits::default()).expect("normalized spelling should parse");
        assert_eq!(parsed, strict, "input={input}");
    }
}

#[test]
fn test_exact_value_distinguishes_invalid_literals_and_zero_denominators() {
    for input in [
        "", ".", "+", "/2", "2/", "1/2/3", "1 /2", "1/ 2", "1.2/3", "1e3", "1_000", " 1", "1 ", "１",
    ] {
        assert!(
            matches!(input.parse::<ExactValue>(), Err(ExactError::InvalidLiteral)),
            "input={input:?}",
        );
    }
    for input in ["1/0", "1/-0", "0/0"] {
        assert!(
            matches!(input.parse::<ExactValue>(), Err(ExactError::ZeroDenominator)),
            "input={input}",
        );
    }
}

#[test]
fn test_exact_value_canonical_reader_rejects_alternative_spellings() {
    for input in ["6/8", "0.75", "-6/-8", "3/-4", "01", "1/1", "-0", "0/3", "+2"] {
        assert!(
            matches!(
                ExactValue::parse_canonical(input, ExactLimits::default()),
                Err(ExactError::NonCanonicalValue),
            ),
            "input={input:?}",
        );
    }
}

#[test]
fn test_exact_value_normalizes_raw_big_rationals_and_rejects_invalid_ratios() {
    let raw = BigRational::new_raw(BigInt::from(42), BigInt::from(-56));
    let exact = ExactValue::from_rational(raw).expect("ratio should normalize");
    assert_eq!(exact.numerator(), &BigInt::from(-3));
    assert_eq!(exact.denominator(), &BigInt::from(4));
    assert_eq!(
        exact.into_rational(),
        BigRational::new(BigInt::from(-3), BigInt::from(4)),
    );

    let zero = ExactValue::new(BigInt::from(0), BigInt::from(-9)).expect("zero is valid");
    assert_eq!(zero.numerator(), &BigInt::from(0));
    assert_eq!(zero.denominator(), &BigInt::from(1));

    for numerator in [0, 5] {
        assert!(matches!(
            ExactValue::new(BigInt::from(numerator), BigInt::from(0)),
            Err(ExactError::ZeroDenominator),
        ));
        let invalid = BigRational::new_raw(BigInt::from(numerator), BigInt::from(0));
        assert!(matches!(
            ExactValue::from_rational(invalid),
            Err(ExactError::ZeroDenominator),
        ));
    }
}

#[test]
fn test_exact_value_checks_bytes_first_and_bits_after_reduction() {
    assert!(matches!(
        ExactValue::parse_with_limits("1/0", ExactLimits::new(2, 8, 8)),
        Err(ExactError::InputTooLong { limit: 2, actual: 3 }),
    ));
    let limits = ExactLimits::new(6, 8, 8);
    for (input, expected) in [("510/2", "255"), ("-255", "-255"), ("1/255", "1/255")] {
        let parsed = ExactValue::parse_with_limits(input, limits).expect("value should fit limits");
        assert_eq!(parsed.to_string(), expected);
    }
    assert!(matches!(
        ExactValue::parse_with_limits("-256/1", limits),
        Err(ExactError::NumeratorTooWide { limit: 8, actual: 9 }),
    ));
    assert!(matches!(
        ExactValue::parse_with_limits("1/256", limits),
        Err(ExactError::DenominatorTooWide { limit: 8, actual: 9 }),
    ));
}

#[test]
fn test_exact_value_accepts_the_engineering_byte_and_bit_budgets() {
    let limits = ExactLimits::new(65_536, 65_536, 65_536);
    let numerator = BigInt::from(1) << 65_535_usize;
    let text = numerator.to_string();
    let parsed = ExactValue::parse_canonical(&text, limits).expect("an exactly 65,536-bit integer fits");
    assert_eq!(parsed.numerator(), &numerator);
    let too_wide = (numerator << 1_usize).to_string();
    assert!(matches!(
        ExactValue::parse_with_limits(&too_wide, limits),
        Err(ExactError::NumeratorTooWide {
            limit: 65_536,
            actual: 65_537
        }),
    ));
}

proptest! {
    #[test]
    fn test_exact_value_round_trips_signed_big_rationals(
        numerator in any_integer(),
        denominator in any_integer(),
        shift in 0_usize..512,
    ) {
        let numerator = BigInt::from(numerator) << shift;
        let denominator = BigInt::from(denominator);
        let exact = ExactValue::new(numerator.clone(), denominator.clone())
            .expect("generated denominator is nonzero");
        let expected = BigRational::new(numerator, denominator);
        let reparsed = ExactValue::parse_canonical(&exact.to_string(), ExactLimits::default())
            .expect("display output must be canonical");
        prop_assert_eq!(exact.as_rational(), &expected);
        prop_assert_eq!(reparsed, exact);
    }
}

fn any_integer() -> impl proptest::strategy::Strategy<Value = i64> {
    proptest::prop_oneof![i64::MIN..=-1, 1_i64..=i64::MAX]
}
