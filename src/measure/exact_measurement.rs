// =============================================================================
//    Copyright (c) 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================
//! Typed measurements with normalized rational values.

use std::cmp::Ordering;
use std::fmt;
use std::str::FromStr;

use crate::ConversionOptions;
use crate::Measurement;
use crate::MeasurementError;
use crate::Unit;
use crate::measure::ExactError;
use crate::measure::ExactLimits;
use crate::measure::ExactValue;
use crate::measure::decimal_conversion::decimal_as_rational;
use crate::measure::decimal_conversion::rational_to_decimal_strict;
use crate::measure::decimal_conversion::rational_to_decimal_with_options;
use crate::measure::exact_conversion::convert_exact;

/// An arbitrary-precision value expressed in one unit of a quantity.
///
/// Enable the `exact` Cargo feature to use this type. Its Serde representation
/// uses `quantity`, `value`, and `unit` string fields, with a canonical
/// rational in `value`. Decode exact records as `ExactMeasurement<U>`.
///
/// Equality compares the stored value and unit. Use [`Self::try_cmp_exact`]
/// to compare physical values across units.
///
/// # Type Parameters
///
/// * `U` - The quantity's unit family. For instance, absolute temperatures and
///   temperature intervals have distinct unit families.
///
/// # Examples
///
/// ```
/// use qubit_measure::{ExactMeasurement, unit::Length};
///
/// let inches = ExactMeasurement::<Length>::parse_strict("1/3 in")?;
/// let millimeters = inches.convert_to(Length::Millimeter)?;
/// assert_eq!(millimeters.to_string(), "127/15 mm");
/// assert_eq!(millimeters.convert_to(Length::Inch)?, inches);
/// # Ok::<(), qubit_measure::ExactError>(())
/// ```
#[must_use]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactMeasurement<U: Unit> {
    /// The rational value expressed in `unit`.
    value: ExactValue,
    /// The unit that defines the interpretation and persisted symbol.
    unit: U,
}

impl<U: Unit> ExactMeasurement<U> {
    /// Associates a normalized rational value with a unit.
    ///
    /// # Parameters
    ///
    /// * `value` - Rational value expressed in the supplied unit.
    /// * `unit` - Unit to retain for display and persistence.
    pub const fn new(value: ExactValue, unit: U) -> Self {
        Self { value, unit }
    }

    /// Lifts a Decimal measurement without rounding, retaining its unit.
    ///
    /// Rational values preserve numeric equality and normalize trailing zeros.
    ///
    /// # Parameters
    ///
    /// * `measurement` - Decimal value and its unit.
    pub fn from_decimal(measurement: Measurement<U>) -> Self {
        let value = ExactValue::from_normalized(decimal_as_rational(measurement.value));
        Self::new(value, measurement.unit)
    }

    /// Borrows the normalized value in the stored unit.
    #[must_use]
    pub const fn value(&self) -> &ExactValue {
        &self.value
    }

    /// Returns the unit that the stored rational value is expressed in.
    #[must_use]
    pub const fn unit(&self) -> U {
        self.unit
    }

    /// Parses a rational value and a canonical unit symbol separated by
    /// whitespace.
    ///
    /// # Parameters
    ///
    /// * `input` - Measurement text, such as `1/3 in`.
    ///
    /// # Errors
    ///
    /// Returns an error for an invalid value, a missing unit, or a unit alias.
    pub fn parse_strict(input: &str) -> Result<Self, ExactError> {
        Self::parse_strict_with_limits(input, ExactLimits::default())
    }

    /// Parses a whitespace-separated measurement and accepts unit aliases.
    ///
    /// # Parameters
    ///
    /// * `input` - Measurement text, such as `1/3 um`.
    ///
    /// # Errors
    ///
    /// Returns an error for an invalid value or an unknown or missing unit.
    pub fn parse_lenient(input: &str) -> Result<Self, ExactError> {
        Self::parse_with_limits(input, ExactLimits::default())
    }

    /// Parses a measurement with caller-defined budgets and canonical unit
    /// spelling.
    ///
    /// # Parameters
    ///
    /// * `input` - Measurement text, with a whitespace-separated unit.
    /// * `limits` - Budget for the full input and the normalized rational
    ///   parts.
    ///
    /// # Errors
    ///
    /// Returns an error for invalid text, a noncanonical unit, or an exceeded
    /// budget.
    pub fn parse_strict_with_limits(input: &str, limits: ExactLimits) -> Result<Self, ExactError> {
        Self::parse_using(input, limits, U::parse_strict)
    }

    /// Parses a measurement with caller-defined budgets and accepts unit
    /// aliases.
    ///
    /// # Parameters
    ///
    /// * `input` - Measurement text, with a whitespace-separated unit.
    /// * `limits` - Budget for the full input and the normalized rational
    ///   parts.
    ///
    /// # Errors
    ///
    /// Returns an error for invalid text, an unknown unit, or an exceeded
    /// budget.
    pub fn parse_with_limits(input: &str, limits: ExactLimits) -> Result<Self, ExactError> {
        Self::parse_using(input, limits, U::parse_lenient)
    }

    /// Converts to another unit in the same quantity without rounding.
    ///
    /// # Parameters
    ///
    /// * `target` - Unit of the returned value.
    ///
    /// # Errors
    ///
    /// Returns an error when a required definition is invalid or approximate.
    pub fn convert_to(&self, target: U) -> Result<Self, ExactError> {
        self.convert_to_with_limits(target, ExactLimits::default())
    }

    /// Converts exactly and checks budgets on the source and reduced result.
    ///
    /// # Parameters
    ///
    /// * `target` - Unit of the returned value.
    /// * `limits` - Bit limits for each rational part. The text byte limit
    ///   applies only to parsing and decoding.
    ///
    /// # Errors
    ///
    /// Returns an error when a definition is invalid or approximate, or a bit
    /// limit is exceeded.
    pub fn convert_to_with_limits(&self, target: U, limits: ExactLimits) -> Result<Self, ExactError> {
        limits.check_value(self.value.as_rational())?;
        let converted = convert_exact(self.value.as_rational(), self.unit, target)?;
        limits.check_value(&converted)?;
        Ok(Self::new(ExactValue::from_normalized(converted), target))
    }

    /// Compares physical values by expressing both in the right operand's unit.
    ///
    /// # Parameters
    ///
    /// * `other` - Right-hand operand of this comparison.
    ///
    /// # Errors
    ///
    /// Returns an error when the required conversion cannot be proven exact.
    pub fn try_cmp_exact(&self, other: &Self) -> Result<Ordering, ExactError> {
        self.try_cmp_exact_with_limits(other, ExactLimits::default())
    }

    /// Compares physical values and checks budgets on both inputs and the
    /// conversion.
    ///
    /// # Parameters
    ///
    /// * `other` - Right-hand operand and comparison unit.
    /// * `limits` - Bit limits for the rational parts of both operands and the
    ///   converted left-hand operand.
    ///
    /// # Errors
    ///
    /// Returns an error if conversion cannot be proven exact or exceeds a
    /// limit.
    pub fn try_cmp_exact_with_limits(&self, other: &Self, limits: ExactLimits) -> Result<Ordering, ExactError> {
        limits.check_value(other.value.as_rational())?;
        if self.unit == other.unit {
            limits.check_value(self.value.as_rational())?;
            return Ok(self.value.cmp(&other.value));
        }
        let converted = self.convert_to_with_limits(other.unit, limits)?;
        Ok(converted.value.cmp(&other.value))
    }

    /// Produces a Decimal measurement only if its value can be retained
    /// exactly.
    ///
    /// # Errors
    ///
    /// Returns [`ExactError::InexactDecimal`] if rounding would be required,
    /// or [`MeasurementError::ValueOutOfRange`] wrapped in [`ExactError`] if
    /// the value exceeds Decimal's magnitude range.
    pub fn to_decimal_strict(&self) -> Result<Measurement<U>, ExactError> {
        let value = rational_to_decimal_strict(self.value.as_rational())?;
        Ok(Measurement::new(value, self.unit))
    }

    /// Produces a Decimal measurement using an explicitly selected output
    /// policy.
    ///
    /// # Parameters
    ///
    /// * `options` - Decimal precision or fixed scale and rounding strategy.
    ///
    /// # Errors
    ///
    /// Returns the existing Decimal range or scale error wrapped in
    /// [`ExactError`].
    pub fn to_decimal_with_options(&self, options: ConversionOptions) -> Result<Measurement<U>, ExactError> {
        let value = rational_to_decimal_with_options(self.value.as_rational(), options)?;
        Ok(Measurement::new(value, self.unit))
    }

    /// Splits the bounded input at the first whitespace character.
    ///
    /// The remainder is passed as a whole to the unit parser to support custom
    /// unit symbols containing spaces.
    ///
    /// # Parameters
    ///
    /// * `input` - Whitespace-separated measurement text.
    /// * `limits` - Byte and reduced value budgets.
    /// * `parse_unit` - Function selecting the canonical or alias-aware unit
    ///   grammar.
    fn parse_using(
        input: &str,
        limits: ExactLimits,
        parse_unit: fn(&str) -> Result<U, MeasurementError>,
    ) -> Result<Self, ExactError> {
        limits.check_input(input)?;
        let input = input.trim();
        let split = input
            .find(char::is_whitespace)
            .ok_or(MeasurementError::InvalidMeasurementSyntax)?;
        let unit = parse_unit(input[split..].trim_start())?;
        let value = ExactValue::parse_with_limits(&input[..split], limits)?;
        Ok(Self::new(value, unit))
    }
}

impl<U: Unit> fmt::Display for ExactMeasurement<U> {
    /// Writes the normalized value followed by the canonical unit symbol.
    ///
    /// # Parameters
    ///
    /// * `formatter` - Destination for the measurement text.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} {}", self.value, self.unit.symbol())
    }
}

impl<U: Unit> FromStr for ExactMeasurement<U> {
    /// The error reported for invalid numbers or units.
    type Err = ExactError;

    /// Parses a rational value followed by a canonical unit symbol.
    ///
    /// # Parameters
    ///
    /// * `input` - Whitespace-separated value and canonical unit symbol.
    fn from_str(input: &str) -> Result<Self, Self::Err> {
        Self::parse_strict(input)
    }
}
