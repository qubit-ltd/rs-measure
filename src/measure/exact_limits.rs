// =============================================================================
//    Copyright (c) 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================
//! Resource limits for exact rational values.

use num_rational::BigRational;

use super::ExactError;

/// Inclusive limits on exact-value input and the reduced rational result.
///
/// The input limit counts UTF-8 bytes. The numerator and denominator limits
/// count magnitude bits after reduction, including zero bits for a zero
/// numerator and one bit for a denominator of one. The default applies no
/// practical limit.
///
/// # Examples
///
/// ```
/// use qubit_measure::ExactError;
/// use qubit_measure::ExactLimits;
/// use qubit_measure::ExactValue;
///
/// let limits = ExactLimits::new(32, 8, 8);
/// assert_eq!(ExactValue::parse_with_limits("510/2", limits)?.to_string(), "255");
/// assert!(matches!(
///     ExactValue::parse_with_limits("256", limits),
///     Err(ExactError::NumeratorTooWide { limit: 8, actual: 9 })
/// ));
/// # Ok::<(), ExactError>(())
/// ```
#[must_use]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ExactLimits {
    /// Largest accepted input length in UTF-8 bytes.
    max_input_bytes: usize,

    /// Largest accepted magnitude of the reduced numerator in bits.
    max_numerator_bits: u64,

    /// Largest accepted magnitude of the reduced denominator in bits.
    max_denominator_bits: u64,
}

impl ExactLimits {
    /// Sets the inclusive limits. A zero limit is valid for any dimension.
    ///
    /// # Parameters
    ///
    /// - `max_input_bytes`: The maximum length of the source in UTF-8 bytes.
    /// - `max_numerator_bits`: The maximum magnitude bits of the reduced
    ///   numerator.
    /// - `max_denominator_bits`: The maximum magnitude bits of the reduced
    ///   denominator.
    pub const fn new(max_input_bytes: usize, max_numerator_bits: u64, max_denominator_bits: u64) -> Self {
        Self {
            max_input_bytes,
            max_numerator_bits,
            max_denominator_bits,
        }
    }

    /// Enforces the source byte limit before parsing or allocating.
    ///
    /// # Parameters
    ///
    /// * `text` - The UTF-8 string whose byte length is checked.
    pub(super) fn check_input(&self, text: &str) -> Result<(), ExactError> {
        let actual = text.len();
        if actual > self.max_input_bytes {
            return Err(ExactError::InputTooLong {
                limit: self.max_input_bytes,
                actual,
            });
        }
        Ok(())
    }

    /// Enforces the bit limits on an already reduced rational.
    ///
    /// # Parameters
    ///
    /// * `value` - The reduced rational whose numerator and denominator are
    ///   checked.
    pub(super) fn check_value(&self, value: &BigRational) -> Result<(), ExactError> {
        let numerator_bits = value.numer().bits();
        if numerator_bits > self.max_numerator_bits {
            return Err(ExactError::NumeratorTooWide {
                limit: self.max_numerator_bits,
                actual: numerator_bits,
            });
        }
        let denominator_bits = value.denom().bits();
        if denominator_bits > self.max_denominator_bits {
            return Err(ExactError::DenominatorTooWide {
                limit: self.max_denominator_bits,
                actual: denominator_bits,
            });
        }
        Ok(())
    }
}

impl Default for ExactLimits {
    /// Uses the maximum representable limit for every dimension.
    fn default() -> Self {
        Self::new(usize::MAX, u64::MAX, u64::MAX)
    }
}
