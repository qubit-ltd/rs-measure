// =============================================================================
//    Copyright (c) 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================
//! Rational conversion arithmetic and the Decimal representation boundary.

use std::cmp::Ordering;

use num_bigint_04::BigInt;
use num_rational::BigRational;
use rust_decimal::Decimal;
use rust_decimal::RoundingStrategy;

use crate::measure::ConversionOptions;
#[cfg(feature = "exact")]
use crate::measure::ExactError;
use crate::measure::MeasurementError;
use crate::measure::UnitDefinition;
use crate::measure::internal::ConversionMode;

/// Converts a value between validated unit definitions without using floats.
///
/// # Parameters
///
/// * `value` - Decimal value expressed by `source`.
/// * `source` - Definition of the input unit.
/// * `target` - Definition of the requested output unit.
/// * `options` - Final scale and rounding configuration.
///
/// # Returns
///
/// The converted Decimal value expressed by `target`.
///
/// # Errors
///
/// Returns [`MeasurementError::ValueOutOfRange`] if the converted value is
/// outside the Decimal representation. Returns
/// [`MeasurementError::OutputScaleUnrepresentable`] if the value fits Decimal
/// but cannot retain the requested output scale.
pub(crate) fn convert_decimal(
    value: Decimal,
    source: UnitDefinition,
    target: UnitDefinition,
    options: ConversionOptions,
) -> Result<Decimal, MeasurementError> {
    if source == target || definitions_are_mathematically_equivalent(source, target) {
        return apply_output_scale(value, options);
    }

    let exact = convert_decimal_to_rational(value, source, target);
    rational_to_decimal_with_options(&exact, options)
}

/// Converts a rational to Decimal under an explicit output policy.
///
/// # Parameters
///
/// * `value` - Exact rational to convert.
/// * `options` - Output scale and rounding strategy.
///
/// # Returns
///
/// The Decimal value produced by the selected output policy.
///
/// # Errors
///
/// Returns [`MeasurementError::ValueOutOfRange`] when the rational exceeds the
/// Decimal range and [`MeasurementError::OutputScaleUnrepresentable`] when
/// the requested fixed scale cannot be retained.
pub(super) fn rational_to_decimal_with_options(
    value: &BigRational,
    options: ConversionOptions,
) -> Result<Decimal, MeasurementError> {
    if !fits_decimal_range(value) {
        return Err(MeasurementError::ValueOutOfRange);
    }

    match options.mode() {
        ConversionMode::MaximumPrecision => maximum_precision_decimal(value).ok_or(MeasurementError::ValueOutOfRange),
        ConversionMode::FixedScale { scale, rounding } => {
            fixed_scale_decimal(value, scale, rounding).ok_or(MeasurementError::OutputScaleUnrepresentable { scale })
        }
    }
}

/// Converts a rational to Decimal without rounding.
///
/// # Parameters
///
/// * `value` - Exact rational to convert.
///
/// # Returns
///
/// A Decimal with the same numerical value, using the smallest possible scale.
///
/// # Errors
///
/// Returns [`MeasurementError::ValueOutOfRange`] via [`ExactError`] when the
/// rational exceeds the Decimal range, or [`ExactError::InexactDecimal`] when
/// no Decimal represents it exactly.
#[cfg(feature = "exact")]
pub(super) fn rational_to_decimal_strict(value: &BigRational) -> Result<Decimal, ExactError> {
    if !fits_decimal_range(value) {
        return Err(MeasurementError::ValueOutOfRange.into());
    }
    let zero = BigInt::from(0_u8);
    let mut scale = Decimal::MAX_SCALE;
    let scaled_numerator = value.numer() * BigInt::from(10_u8).pow(scale);
    let denominator = value.denom();
    if &scaled_numerator % denominator != zero {
        return Err(ExactError::InexactDecimal);
    }

    let mut mantissa = scaled_numerator / denominator;
    while scale > 0 && &mantissa % 10_u8 == zero {
        mantissa /= 10_u8;
        scale -= 1;
    }
    decimal_from_mantissa(mantissa, scale).ok_or(ExactError::InexactDecimal)
}

/// Tests whether two unit definitions apply the same affine conversion.
///
/// # Parameters
///
/// * `source` - First validated unit definition.
/// * `target` - Second validated unit definition.
///
/// # Returns
///
/// `true` when both definitions have the same offset and mathematically equal
/// conversion factors, even if their stored Decimal ratio terms differ.
fn definitions_are_mathematically_equivalent(source: UnitDefinition, target: UnitDefinition) -> bool {
    if source.offset() != target.offset() {
        return false;
    }
    let source_factor = source.factor();
    let target_factor = target.factor();
    decimal_as_rational(source_factor.numerator()) * decimal_as_rational(target_factor.denominator())
        == decimal_as_rational(target_factor.numerator()) * decimal_as_rational(source_factor.denominator())
}

/// Converts a Decimal value exactly between validated unit definitions.
///
/// # Parameters
///
/// * `value` - Decimal value expressed by `source`.
/// * `source` - Definition of the input unit.
/// * `target` - Definition of the requested output unit.
///
/// # Returns
///
/// The exact rational value expressed by `target`, without applying a Decimal
/// representation boundary or rounding policy.
pub(crate) fn convert_decimal_to_rational(
    value: Decimal,
    source: UnitDefinition,
    target: UnitDefinition,
) -> BigRational {
    convert_rational_between_definitions(&decimal_as_rational(value), source, target)
}

/// Applies two stored affine definitions to a rational value.
///
/// # Parameters
///
/// * `value` - Rational value expressed in the source unit.
/// * `source` - Definition of the input unit.
/// * `target` - Definition of the output unit.
///
/// # Returns
///
/// The converted rational using the stored coefficients without rounding.
pub(super) fn convert_rational_between_definitions(
    value: &BigRational,
    source: UnitDefinition,
    target: UnitDefinition,
) -> BigRational {
    let source_factor = source.factor();
    let target_factor = target.factor();
    let ratio = decimal_as_rational(source_factor.numerator()) * decimal_as_rational(target_factor.denominator())
        / decimal_as_rational(source_factor.denominator())
        / decimal_as_rational(target_factor.numerator());
    (value + decimal_as_rational(source.offset())) * ratio - decimal_as_rational(target.offset())
}

/// Compares two Decimal values through exact unit conversion.
///
/// # Parameters
///
/// * `left_value` - Decimal value expressed by `left_definition`.
/// * `left_definition` - Validated definition of the left unit.
/// * `right_value` - Decimal value expressed by `right_definition`.
/// * `right_definition` - Validated definition of the right unit.
///
/// # Returns
///
/// The physical ordering of the two values without Decimal rounding or
/// floating-point conversion.
#[inline]
pub(super) fn compare_decimal_values(
    left_value: Decimal,
    left_definition: UnitDefinition,
    right_value: Decimal,
    right_definition: UnitDefinition,
) -> Ordering {
    let left_in_right_units = convert_decimal_to_rational(left_value, left_definition, right_definition);
    left_in_right_units.cmp(&decimal_as_rational(right_value))
}

/// Converts a Decimal to its exact rational representation.
///
/// # Parameters
///
/// * `value` - Decimal value to represent without rounding.
///
/// # Returns
///
/// The signed mantissa divided by the power of ten selected by its scale.
#[inline]
pub(super) fn decimal_as_rational(value: Decimal) -> BigRational {
    BigRational::new(BigInt::from(value.mantissa()), BigInt::from(10_u8).pow(value.scale()))
}

/// Tests whether an exact rational lies within Decimal's closed value range.
///
/// # Parameters
///
/// * `value` - Exact rational value to check before Decimal conversion.
///
/// # Returns
///
/// `true` when `value` is within Decimal's inclusive minimum and maximum.
///
/// This check must precede Decimal rounding so an out-of-range rational cannot
/// round back to Decimal::MIN or Decimal::MAX.
fn fits_decimal_range(value: &BigRational) -> bool {
    let minimum = decimal_as_rational(Decimal::MIN);
    let maximum = decimal_as_rational(Decimal::MAX);
    value >= &minimum && value <= &maximum
}

/// Converts an exact rational to the most precise representable Decimal.
///
/// # Parameters
///
/// * `value` - Exact rational value to convert.
///
/// # Returns
///
/// The nearest-even Decimal at the greatest representable scale, or `None`
/// when even its integral magnitude exceeds Decimal's range.
fn maximum_precision_decimal(value: &BigRational) -> Option<Decimal> {
    for scale in (0..=Decimal::MAX_SCALE).rev() {
        let mantissa = round_rational(value, scale, RoundingStrategy::MidpointNearestEven);
        if let Some(decimal) = decimal_from_mantissa(mantissa, scale) {
            return Some(decimal.normalize());
        }
    }
    None
}

/// Converts an exact rational to a Decimal with one requested scale.
///
/// # Parameters
///
/// * `value` - Exact rational value to round.
/// * `scale` - Exact output scale.
/// * `rounding` - Strategy applied at the output boundary.
///
/// # Returns
///
/// The rounded Decimal retaining `scale`, or `None` when its mantissa exceeds
/// Decimal's range.
#[inline(always)]
fn fixed_scale_decimal(value: &BigRational, scale: u32, rounding: RoundingStrategy) -> Option<Decimal> {
    decimal_from_mantissa(round_rational(value, scale, rounding), scale)
}

/// Rounds an exact rational to an integer mantissa at one Decimal scale.
///
/// # Parameters
///
/// * `value` - Exact rational value to round.
/// * `scale` - Decimal scale applied before integer rounding.
/// * `strategy` - Direction and midpoint policy.
///
/// # Returns
///
/// The signed rounded mantissa, without applying Decimal's 96-bit limit.
#[allow(deprecated)]
fn round_rational(value: &BigRational, scale: u32, strategy: RoundingStrategy) -> BigInt {
    let zero = BigInt::from(0_u8);
    let scaled_numerator = value.numer() * BigInt::from(10_u8).pow(scale);
    let denominator = value.denom();
    let quotient = &scaled_numerator / denominator;
    let remainder = &scaled_numerator % denominator;
    let negative = scaled_numerator < zero;
    let remainder_magnitude = if remainder < zero { -remainder } else { remainder };
    let midpoint_ordering = (&remainder_magnitude * 2_u8).cmp(denominator);
    let has_fraction = remainder_magnitude != zero;
    let quotient_is_odd = (&quotient % 2_u8) != zero;
    let direction = if negative { -1_i8 } else { 1_i8 };
    let increment = match strategy {
        RoundingStrategy::MidpointNearestEven | RoundingStrategy::BankersRounding => {
            midpoint_ordering == Ordering::Greater || (midpoint_ordering == Ordering::Equal && quotient_is_odd)
        }
        RoundingStrategy::MidpointAwayFromZero | RoundingStrategy::RoundHalfUp => midpoint_ordering != Ordering::Less,
        RoundingStrategy::MidpointTowardZero | RoundingStrategy::RoundHalfDown => {
            midpoint_ordering == Ordering::Greater
        }
        RoundingStrategy::ToZero | RoundingStrategy::RoundDown => false,
        RoundingStrategy::AwayFromZero | RoundingStrategy::RoundUp => has_fraction,
        RoundingStrategy::ToNegativeInfinity => negative && has_fraction,
        RoundingStrategy::ToPositiveInfinity => !negative && has_fraction,
    };
    quotient + BigInt::from(if increment { direction } else { 0 })
}

/// Constructs a Decimal from a rounded arbitrary-precision mantissa.
///
/// # Parameters
///
/// * `mantissa` - Signed integer mantissa to validate.
/// * `scale` - Decimal scale associated with `mantissa`.
///
/// # Returns
///
/// The Decimal when the absolute mantissa fits 96 bits, or `None` otherwise.
fn decimal_from_mantissa(mantissa: BigInt, scale: u32) -> Option<Decimal> {
    let zero = BigInt::from(0_u8);
    let magnitude = if mantissa < zero {
        -mantissa.clone()
    } else {
        mantissa.clone()
    };
    if magnitude > BigInt::from((1_u128 << 96) - 1) {
        return None;
    }
    Decimal::try_from_i128_with_scale(i128::try_from(mantissa).ok()?, scale).ok()
}

/// Applies explicit final rounding and retains exactly the requested scale.
///
/// # Parameters
///
/// * `value` - Converted Decimal before final output rounding.
/// * `options` - Optional output scale and rounding strategy.
///
/// # Returns
///
/// The unchanged value for maximum precision, or a value with exactly the
/// requested scale.
///
/// # Errors
///
/// Returns [`MeasurementError::OutputScaleUnrepresentable`] when Decimal cannot
/// retain the requested scale.
#[inline]
fn apply_output_scale(mut value: Decimal, options: ConversionOptions) -> Result<Decimal, MeasurementError> {
    let (scale, rounding) = match options.mode() {
        ConversionMode::MaximumPrecision => return Ok(value),
        ConversionMode::FixedScale { scale, rounding } => (scale, rounding),
    };
    value = value.round_dp_with_strategy(scale, rounding);
    value.rescale(scale);
    if value.scale() != scale {
        return Err(MeasurementError::OutputScaleUnrepresentable { scale });
    }
    Ok(value)
}
