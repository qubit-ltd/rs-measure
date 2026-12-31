// =============================================================================
//    Copyright (c) 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================
//! Errors produced by the optional arbitrary-precision measurement API.

use thiserror::Error;

use crate::MeasurementError;

/// A failure to parse, convert, or persist an exact measurement value.
///
/// # Examples
///
/// ```
/// use qubit_measure::{ExactError, ExactValue};
///
/// assert_eq!("1/0".parse::<ExactValue>(), Err(ExactError::ZeroDenominator));
/// ```
#[must_use]
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ExactError {
    /// The value does not follow the supported integer, decimal, or fraction
    /// grammar.
    #[error("invalid rational literal")]
    InvalidLiteral,

    /// A fraction has a zero denominator.
    #[error("rational denominator is zero")]
    ZeroDenominator,

    /// The input differs from the canonical representation of the same value.
    #[error("rational value is not written in canonical form")]
    NonCanonicalValue,

    /// A text input exceeds the caller's byte budget.
    #[error("exact input has {actual} bytes, exceeding the limit of {limit}")]
    InputTooLong {
        /// Inclusive maximum UTF-8 byte count.
        limit: usize,
        /// Observed UTF-8 byte count.
        actual: usize,
    },

    /// The reduced numerator magnitude exceeds its bit budget.
    #[error("reduced numerator uses {actual} bits, exceeding the limit of {limit}")]
    NumeratorTooWide {
        /// Inclusive maximum bit count, excluding the sign.
        limit: u64,
        /// Observed bit count, excluding the sign.
        actual: u64,
    },

    /// The reduced denominator exceeds its bit budget.
    #[error("reduced denominator uses {actual} bits, exceeding the limit of {limit}")]
    DenominatorTooWide {
        /// Inclusive maximum bit count.
        limit: u64,
        /// Observed bit count.
        actual: u64,
    },

    /// Exact conversion is unavailable for the given pair of units.
    #[error("conversion from {source_unit} to {target_unit} uses an approximate unit definition")]
    ApproximateConversion {
        /// Canonical symbol of the source unit.
        source_unit: &'static str,
        /// Canonical symbol of the target unit.
        target_unit: &'static str,
    },

    /// The value lies within Decimal's magnitude range but requires rounding.
    #[error("rational value cannot be represented exactly as Decimal")]
    InexactDecimal,

    /// An existing unit, persistence metadata, or Decimal boundary error.
    #[error(transparent)]
    Measurement(
        /// The failure reported by the existing measurement API.
        #[from]
        MeasurementError,
    ),
}
