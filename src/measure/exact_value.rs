// =============================================================================
//    Copyright (c) 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================
//! Normalized arbitrary-precision rational values and their text grammar.

use std::fmt;
use std::str::FromStr;

use num_bigint_04::BigInt;
use num_rational::BigRational;

use super::ExactError;
use super::ExactLimits;

/// An arbitrary-precision rational number in lowest terms.
///
/// The denominator is strictly positive and zero is always represented as
/// `0/1`. The canonical text omits the denominator when it is one.
///
/// # Examples
///
/// ```
/// use qubit_measure::ExactValue;
///
/// let value: ExactValue = "-6/-8".parse()?;
/// assert_eq!(value.to_string(), "3/4");
/// assert_eq!(value, ".75".parse()?);
/// # Ok::<(), qubit_measure::ExactError>(())
/// ```
#[must_use]
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ExactValue(
    /// The reduced rational with a strictly positive denominator.
    BigRational,
);

impl ExactValue {
    /// Takes ownership of a numerator and denominator and reduces them.
    ///
    /// # Parameters
    ///
    /// * `numerator` - The signed numerator.
    /// * `denominator` - The signed, nonzero denominator.
    ///
    /// # Errors
    ///
    /// Returns [`ExactError::ZeroDenominator`] if `denominator` is zero.
    pub fn new(numerator: BigInt, denominator: BigInt) -> Result<Self, ExactError> {
        Self::from_rational(BigRational::new_raw(numerator, denominator))
    }

    /// Takes ownership of a rational, reducing it and moving any sign to the
    /// numerator. Also accepts values created with [`BigRational::new_raw`].
    ///
    /// # Parameters
    ///
    /// * `value` - The rational to normalize.
    ///
    /// # Errors
    ///
    /// Returns [`ExactError::ZeroDenominator`] if the rational's denominator is
    /// zero.
    pub fn from_rational(value: BigRational) -> Result<Self, ExactError> {
        if value.denom().bits() == 0 {
            return Err(ExactError::ZeroDenominator);
        }
        let (numerator, denominator) = value.into_raw();
        Ok(Self::from_normalized(BigRational::new(numerator, denominator)))
    }

    /// Borrows the reduced rational without cloning its components.
    pub fn as_rational(&self) -> &BigRational {
        &self.0
    }

    /// Consumes the value and returns the reduced rational without cloning.
    pub fn into_rational(self) -> BigRational {
        self.0
    }

    /// Borrows the signed numerator of the reduced rational.
    pub fn numerator(&self) -> &BigInt {
        self.0.numer()
    }

    /// Borrows the strictly positive denominator of the reduced rational.
    pub fn denominator(&self) -> &BigInt {
        self.0.denom()
    }

    /// Parses a signed ASCII integer, finite decimal, or fraction under the
    /// supplied limits. Finite decimals have a dot and at least one digit.
    /// Fractions have two independently signed integers separated by a slash.
    ///
    /// A leading `+` is accepted where a sign is allowed. Whitespace,
    /// exponent notation, and digit separators are rejected.
    ///
    /// # Parameters
    ///
    /// * `text` - The complete literal.
    /// * `limits` - The inclusive input byte and reduced component bit limits.
    ///
    /// # Errors
    ///
    /// Returns a limit error if the input is too long or the reduced value
    /// exceeds either bit limit. Returns [`ExactError::InvalidLiteral`] for
    /// invalid syntax or [`ExactError::ZeroDenominator`] for a zero
    /// denominator.
    pub fn parse_with_limits(text: &str, limits: ExactLimits) -> Result<Self, ExactError> {
        limits.check_input(text)?;
        let value = if let Some((numerator, denominator)) = text.split_once('/') {
            Self::new(parse_integer(numerator)?, parse_integer(denominator)?)?
        } else if let Some((whole, fraction)) = text.split_once('.') {
            parse_decimal(whole, fraction)?
        } else {
            Self::from_normalized(BigRational::from_integer(parse_integer(text)?))
        };
        limits.check_value(value.as_rational())?;
        Ok(value)
    }

    /// Parses a value under the supplied limits and requires its canonical
    /// text, as produced by [`Display`](fmt::Display).
    ///
    /// # Parameters
    ///
    /// * `text` - The complete canonical literal.
    /// * `limits` - The inclusive input byte and reduced component bit limits.
    ///
    /// # Errors
    ///
    /// Returns the same errors as [`Self::parse_with_limits`] or
    /// [`ExactError::NonCanonicalValue`] if the input differs from the
    /// canonical text.
    pub fn parse_canonical(text: &str, limits: ExactLimits) -> Result<Self, ExactError> {
        let value = Self::parse_with_limits(text, limits)?;
        if value.to_string() != text {
            return Err(ExactError::NonCanonicalValue);
        }
        Ok(value)
    }

    /// Wraps a rational already in lowest terms with a positive denominator.
    ///
    /// # Parameters
    ///
    /// * `value` - A normalized rational with a positive denominator.
    pub(super) fn from_normalized(value: BigRational) -> Self {
        Self(value)
    }
}

impl fmt::Display for ExactValue {
    /// Writes an integer or a reduced `numerator/denominator` pair.
    ///
    /// # Parameters
    ///
    /// * `formatter` - Destination for the canonical number.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, formatter)
    }
}

impl FromStr for ExactValue {
    /// Error returned for malformed rational literals.
    type Err = ExactError;

    /// Parses a rational literal with the default, unrestricted limits.
    ///
    /// # Parameters
    ///
    /// * `text` - The complete rational literal.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::parse_with_limits(text, ExactLimits::default())
    }
}

/// Parses an optionally signed integer using only ASCII digits.
///
/// # Parameters
///
/// * `text` - The candidate signed integer.
fn parse_integer(text: &str) -> Result<BigInt, ExactError> {
    let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(ExactError::InvalidLiteral);
    }
    text.parse().map_err(|_| ExactError::InvalidLiteral)
}

/// Parses a decimal whose two parts have already been split at the dot.
///
/// # Parameters
///
/// * `whole` - Optional sign and digits before the dot.
/// * `fraction` - Digits after the dot.
fn parse_decimal(whole: &str, fraction: &str) -> Result<ExactValue, ExactError> {
    let digits = whole.strip_prefix(['+', '-']).unwrap_or(whole);
    if (digits.is_empty() && fraction.is_empty())
        || !digits.bytes().chain(fraction.bytes()).all(|byte| byte.is_ascii_digit())
    {
        return Err(ExactError::InvalidLiteral);
    }

    let whole_digits = digits.trim_start_matches('0');
    let fraction = fraction.trim_end_matches('0');
    if whole_digits.is_empty() && fraction.is_empty() {
        return Ok(ExactValue::from_normalized(BigRational::from_integer(BigInt::ZERO)));
    }

    let magnitude = format!("{whole_digits}{fraction}");
    let numerator = parse_integer(&magnitude)?;
    let numerator = if whole.starts_with('-') { -numerator } else { numerator };
    ExactValue::new(numerator, power_of_ten(fraction.len()))
}

/// Raises ten to the decimal scale without narrowing the byte count to `u32`.
///
/// # Parameters
///
/// * `exponent` - Number of decimal places in the finite literal.
fn power_of_ten(mut exponent: usize) -> BigInt {
    let mut power = BigInt::from(10);
    let mut result = BigInt::from(1);
    while exponent != 0 {
        if !exponent.is_multiple_of(2) {
            result *= &power;
        }
        exponent /= 2;
        if exponent != 0 {
            power = &power * &power;
        }
    }
    result
}
