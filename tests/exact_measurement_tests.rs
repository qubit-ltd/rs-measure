// =============================================================================
//    Copyright (c) 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================
//! Exact measurement contracts and Decimal persistence compatibility.

use qubit_measure::ConversionOptions;
use qubit_measure::Measurement;
use qubit_measure::unit::Length;
use rust_decimal::Decimal;
use rust_decimal::RoundingStrategy;
use rust_decimal::dec;
use serde_json::json;

#[test]
fn test_decimal_persisted_records_and_fixed_scale_rounding_are_unchanged() {
    let record = json!({"quantity": "length", "value": "1.000", "unit": "m"});
    let measurement: Measurement<Length> =
        serde_json::from_value(record.clone()).expect("existing record should deserialize");
    assert_eq!(measurement.unit, Length::Meter);
    assert_eq!(measurement.value, Decimal::ONE);
    assert_eq!(measurement.value.scale(), 3);
    assert_eq!(
        serde_json::to_value(measurement).expect("Decimal measurement should serialize"),
        record,
    );

    let options = ConversionOptions::fixed_scale(4, RoundingStrategy::MidpointNearestEven)
        .expect("four decimal places are supported");
    let feet = measurement
        .convert_to_with_options(Length::Foot, options)
        .expect("one meter should convert to feet");
    assert_eq!(feet.value, dec!(3.2808));
    assert_eq!(feet.value.scale(), 4);
}

#[cfg(feature = "exact")]
mod exact {
    use std::cmp::Ordering;

    use proptest::prop_assert_eq;
    use proptest::proptest;
    use qubit_measure::BigInt;
    use qubit_measure::ExactError;
    use qubit_measure::ExactLimits;
    use qubit_measure::ExactMeasurement;
    use qubit_measure::ExactValue;
    use qubit_measure::MeasurementError;
    use qubit_measure::unit::Angle;
    use qubit_measure::unit::Temperature;
    use qubit_measure::unit::TemperatureInterval;

    use super::ConversionOptions;
    use super::Decimal;
    use super::Length;
    use super::Measurement;
    use super::RoundingStrategy;
    use super::dec;
    use super::json;

    #[test]
    fn test_parsing_and_converting_engineering_lengths_preserves_exact_values() {
        let limits = ExactLimits::default();
        for input in ["1 um", "1 µm", "1 μm"] {
            let micrometer = ExactMeasurement::<Length>::parse_with_limits(input, limits)
                .expect("each micrometer symbol should parse");
            assert_eq!(micrometer.unit(), Length::Micrometer);
            let millimeters = micrometer.convert_to(Length::Millimeter).expect("exact ratio");
            assert_eq!(millimeters.value().to_string(), "1/1000", "input={input}");
        }
        for (input, expected) in [("1 ft", "1524/5"), ("1/3 in", "127/15")] {
            let source = ExactMeasurement::<Length>::parse_strict(input).expect("canonical unit");
            let millimeters = source.convert_to(Length::Millimeter).expect("exact ratio");
            assert_eq!(millimeters.value().to_string(), expected, "input={input}");
            let restored = millimeters.convert_to(source.unit()).expect("exact reverse ratio");
            assert_eq!(restored.value(), source.value());
            assert_eq!(restored.unit(), source.unit());
            assert_eq!(
                source.try_cmp_exact(&millimeters).expect("comparable units"),
                Ordering::Equal,
            );
        }
    }

    #[test]
    fn test_exact_text_parsing_distinguishes_aliases_invalid_units_and_budget_errors() {
        assert!(matches!(
            ExactMeasurement::<Length>::parse_strict("1 um"),
            Err(ExactError::Measurement(MeasurementError::NonCanonicalUnit { .. })),
        ));
        assert!(matches!(
            ExactMeasurement::<Length>::parse_strict("1 kg"),
            Err(ExactError::Measurement(MeasurementError::UnknownUnit { quantity, unit }))
                if quantity == "length" && unit == "kg",
        ));
        assert!(matches!(
            ExactMeasurement::<Length>::parse_strict("1/0 in"),
            Err(ExactError::ZeroDenominator),
        ));
        assert!(ExactMeasurement::<Length>::parse_strict("1/3in").is_err());
        assert!(matches!(
            ExactMeasurement::<Length>::parse_with_limits("1 µm", ExactLimits::new(4, 8, 8)),
            Err(ExactError::InputTooLong { limit: 4, actual: 5 }),
        ));
        assert!(ExactMeasurement::<Length>::parse_with_limits("1 µm", ExactLimits::new(5, 8, 8)).is_ok());
    }

    #[test]
    fn test_exact_conversion_and_comparison_enforce_bit_budgets() {
        let meters = ExactMeasurement::<Length>::parse_strict("255 m").expect("valid length");
        let millimeters = ExactMeasurement::<Length>::parse_strict("1 mm").expect("valid length");
        let limits = ExactLimits::new(32, 8, 8);
        assert!(matches!(
            meters.convert_to_with_limits(Length::Millimeter, limits),
            Err(ExactError::NumeratorTooWide { limit: 8, actual: 18 }),
        ));
        assert!(matches!(
            meters.try_cmp_exact_with_limits(&millimeters, limits),
            Err(ExactError::NumeratorTooWide { limit: 8, actual: 18 }),
        ));
        let inch = ExactMeasurement::<Length>::parse_strict("1 in").expect("valid length");
        assert!(matches!(
            inch.convert_to_with_limits(Length::Meter, limits),
            Err(ExactError::DenominatorTooWide { limit: 8, actual: 13 }),
        ));
    }

    #[test]
    fn test_exact_comparison_detects_differences_below_decimal_resolution() {
        let left = ExactMeasurement::<Length>::parse_strict("1/1000 m").expect("valid length");
        let right = ExactMeasurement::<Length>::parse_strict(
            "10000000000000000000000000000000000000001/10000000000000000000000000000000000000 mm",
        )
        .expect("valid arbitrary-precision length");
        assert_eq!(left.try_cmp_exact(&right).expect("exact comparison"), Ordering::Less);
        assert_eq!(right.try_cmp_exact(&left).expect("exact comparison"), Ordering::Greater);
    }

    #[test]
    fn test_exact_temperature_applies_offsets_only_to_absolute_units() {
        let absolute = ExactMeasurement::<Temperature>::parse_strict("32 °F").expect("valid absolute temperature");
        let freezing = absolute
            .convert_to(Temperature::Celsius)
            .expect("exact affine conversion");
        assert_eq!(freezing.value().to_string(), "0");
        assert_eq!(
            freezing
                .convert_to(Temperature::Fahrenheit)
                .expect("reverse affine conversion")
                .value(),
            absolute.value(),
        );

        let interval =
            ExactMeasurement::<TemperatureInterval>::parse_strict("1 °F").expect("valid temperature interval");
        let kelvin = interval
            .convert_to(TemperatureInterval::Kelvin)
            .expect("exact interval ratio");
        assert_eq!(kelvin.value().to_string(), "5/9");
    }

    #[test]
    fn test_exact_angle_allows_shared_pi_cancellation_and_identity() {
        for (input, expected) in [("1 turn", "360"), ("1/7 turn", "360/7")] {
            let revolution = ExactMeasurement::<Angle>::parse_with_limits(input, ExactLimits::default())
                .expect("turn should be accepted as a revolution alias");
            let degrees = revolution.convert_to(Angle::Degree).expect("shared pi should cancel");
            assert_eq!(degrees.value().to_string(), expected);
            assert_eq!(
                revolution.try_cmp_exact(&degrees).expect("shared pi should cancel"),
                Ordering::Equal,
            );
            let unchanged = revolution.convert_to(Angle::Revolution).expect("identity is exact");
            assert_eq!(unchanged.value(), revolution.value());
            assert!(matches!(
                revolution.convert_to(Angle::Radian),
                Err(ExactError::ApproximateConversion {
                    source_unit: "r",
                    target_unit: "rad"
                }),
            ));
        }
        let radians = ExactMeasurement::<Angle>::parse_strict("1 rad").expect("valid radians");
        let degrees = ExactMeasurement::<Angle>::parse_strict("1 °").expect("valid degrees");
        assert!(matches!(
            radians.try_cmp_exact(&degrees),
            Err(ExactError::ApproximateConversion {
                source_unit: "rad",
                target_unit: "°"
            }),
        ));
    }

    #[test]
    fn test_exact_decimal_bridge_distinguishes_exact_output_rounding_and_range() {
        let third = ExactMeasurement::<Length>::parse_strict("1/3 m").expect("valid fraction");
        assert!(matches!(third.to_decimal_strict(), Err(ExactError::InexactDecimal)));
        let eighth = ExactMeasurement::<Length>::parse_strict("1/8 m").expect("valid fraction");
        let decimal = eighth.to_decimal_strict().expect("one eighth has a finite Decimal");
        assert_eq!(decimal.value, dec!(0.125));
        assert_eq!(decimal.unit, Length::Meter);

        let text = Decimal::MAX.to_string();
        let maximum = ExactMeasurement::new(text.parse::<ExactValue>().expect("valid integer"), Length::Meter);
        let fixed_one_place =
            ConversionOptions::fixed_scale(1, RoundingStrategy::MidpointNearestEven).expect("scale one is permitted");
        assert!(matches!(
            maximum.to_decimal_with_options(fixed_one_place),
            Err(ExactError::Measurement(MeasurementError::OutputScaleUnrepresentable {
                scale: 1
            })),
        ));

        let meters = ExactMeasurement::<Length>::parse_strict("1 m").expect("valid length");
        let feet = meters.convert_to(Length::Foot).expect("exact ratio");
        assert_eq!(feet.value().to_string(), "1250/381");
        let options =
            ConversionOptions::fixed_scale(4, RoundingStrategy::MidpointNearestEven).expect("scale four is permitted");
        let rounded = feet
            .to_decimal_with_options(options)
            .expect("explicit rounding is permitted");
        assert_eq!(rounded.value, dec!(3.2808));
        assert_eq!(rounded.value.scale(), 4);
        assert_eq!(rounded.unit, Length::Foot);
    }

    #[test]
    fn test_exact_measurement_round_trips_large_and_tiny_values_through_serde() {
        let magnitude = BigInt::from(10).pow(100);
        for (numerator, denominator, expected_error) in [
            (
                magnitude.clone(),
                BigInt::from(1),
                MeasurementError::ValueOutOfRange.into(),
            ),
            (BigInt::from(1), magnitude.clone(), ExactError::InexactDecimal),
            (-magnitude, BigInt::from(1), MeasurementError::ValueOutOfRange.into()),
        ] {
            let exact = ExactValue::new(numerator, denominator).expect("nonzero denominator");
            let canonical = exact.to_string();
            let measurement = ExactMeasurement::new(exact, Length::Meter);
            let wire = serde_json::to_value(&measurement).expect("exact value should serialize");
            assert_eq!(wire, json!({"quantity": "length", "value": canonical, "unit": "m"}));
            let restored: ExactMeasurement<Length> =
                serde_json::from_value(wire).expect("canonical value should deserialize");
            assert_eq!(restored.value(), measurement.value());
            assert_eq!(restored.unit(), Length::Meter);
            assert_eq!(
                restored
                    .to_decimal_strict()
                    .expect_err("value cannot fit Decimal exactly"),
                expected_error,
                "value={canonical}",
            );
        }
    }

    #[test]
    fn test_exact_wire_format_distinguishes_wrong_quantity_and_noncanonical_values() {
        let canonical = json!({"quantity": "length", "value": "127/15", "unit": "mm"});
        let measurement: ExactMeasurement<Length> =
            serde_json::from_value(canonical.clone()).expect("valid exact record");
        assert_eq!(measurement.value().to_string(), "127/15");
        assert!(serde_json::from_value::<Measurement<Length>>(canonical).is_err());

        for record in [
            json!({"quantity": "length", "value": "6/8", "unit": "m"}),
            json!({"quantity": "length", "value": "0.75", "unit": "m"}),
            json!({"quantity": "length", "value": 1, "unit": "m"}),
            json!({"quantity": "length", "value": "1", "unit": " m "}),
            json!({"quantity": "length", "value": "1", "unit": "um"}),
            json!({"quantity": "length", "value": "1/0", "unit": "m"}),
        ] {
            assert!(
                serde_json::from_value::<ExactMeasurement<Length>>(record.clone()).is_err(),
                "record={record}",
            );
        }
        let wrong_quantity = json!({"quantity": "time", "value": "1", "unit": "m"});
        let error = serde_json::from_value::<ExactMeasurement<Length>>(wrong_quantity)
            .expect_err("typed decoding must validate quantity");
        let message = error.to_string();
        assert!(message.contains("length") && message.contains("time"), "{message}");
    }

    #[test]
    fn test_exact_limited_deserialization_checks_canonical_value_size() {
        let limits = ExactLimits::new(6, 8, 8);
        let input = r#"{"quantity":"length","value":"1/255","unit":"m"}"#;
        let mut deserializer = serde_json::Deserializer::from_str(input);
        let measurement = ExactMeasurement::<Length>::deserialize_with_limits(&mut deserializer, limits)
            .expect("canonical value and fields fit the limits");
        assert_eq!(measurement.value().to_string(), "1/255");

        for value in ["256", "1/256", "1000000", "510/2"] {
            let input = json!({"quantity": "length", "value": value, "unit": "m"}).to_string();
            let mut deserializer = serde_json::Deserializer::from_str(&input);
            assert!(
                ExactMeasurement::<Length>::deserialize_with_limits(&mut deserializer, limits).is_err(),
                "value={value}",
            );
        }
    }

    proptest! {
        #[test]
        fn test_signed_large_lengths_round_trip_across_exact_units(
            coefficient in -1_000_000_i64..=1_000_000,
            denominator in 1_u64..=1_000_000,
            shift in 0_usize..384,
            source_index in 0_usize..4,
            target_index in 0_usize..4,
        ) {
            let units = [Length::Micrometer, Length::Millimeter, Length::Foot, Length::Inch];
            let source = units[source_index];
            let target = units[target_index];
            let numerator = BigInt::from(coefficient) << shift;
            let value = ExactValue::new(numerator, BigInt::from(denominator))
                .expect("generated denominator is nonzero");
            let original = ExactMeasurement::new(value, source);
            let converted = original.convert_to(target).expect("lengths have exact ratios");
            let round_trip = converted.convert_to(source).expect("reverse conversion is exact");
            prop_assert_eq!(round_trip.value(), original.value());
            prop_assert_eq!(round_trip.unit(), source);
            prop_assert_eq!(original.try_cmp_exact(&converted).expect("exact comparison"), Ordering::Equal);
        }

        #[test]
        fn test_signed_temperatures_round_trip_across_affine_units(
            coefficient in -1_000_000_i64..=1_000_000,
            denominator in 1_u64..=1_000_000,
        ) {
            let exact = ExactValue::new(BigInt::from(coefficient), BigInt::from(denominator))
                .expect("generated denominator is nonzero");
            let original = ExactMeasurement::new(exact, Temperature::Fahrenheit);
            let celsius = original.convert_to(Temperature::Celsius).expect("exact affine conversion");
            let kelvin = celsius.convert_to(Temperature::Kelvin).expect("exact affine conversion");
            let restored = kelvin.convert_to(original.unit()).expect("exact affine conversion");
            prop_assert_eq!(restored.value(), original.value());
            prop_assert_eq!(original.try_cmp_exact(&kelvin).expect("exact comparison"), Ordering::Equal);
        }

        #[test]
        fn test_decimal_values_round_trip_through_exact_without_needing_rounding(
            coefficient in -Decimal::MAX.mantissa()..=Decimal::MAX.mantissa(),
            scale in 0_u32..=Decimal::MAX_SCALE,
        ) {
            let value = Decimal::try_from_i128_with_scale(coefficient, scale)
                .expect("generated Decimal coefficient and scale are in range");
            let lifted = ExactMeasurement::from_decimal(Measurement::new(value, Length::Foot));
            let lowered = lifted.to_decimal_strict().expect("lifted Decimal should remain representable");
            prop_assert_eq!(lowered.value, value);
            prop_assert_eq!(lowered.unit, Length::Foot);
        }
    }
}
