// =============================================================================
//    Copyright (c) 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================
//! Exact conversion between units whose definitions guarantee a rational
//! result.

use num_rational::BigRational;

use crate::measure::ExactError;
use crate::measure::Unit;
use crate::measure::UnitDefinitionPrecision;
use crate::measure::decimal_conversion::convert_rational_between_definitions;

/// Converts a rational quantity using only exact unit relationships.
///
/// # Type Parameters
///
/// * `U` - Unit family shared by the source and target.
///
/// # Parameters
///
/// * `value` - Rational value expressed in the source unit.
/// * `source` - Unit of the input value.
/// * `target` - Requested output unit.
///
/// # Returns
///
/// The exact rational in the requested unit.
///
/// # Errors
///
/// Returns [`ExactError::ApproximateConversion`] for a conversion that would
/// depend on approximate coefficients, or propagates a unit definition error.
pub(super) fn convert_exact<U: Unit>(value: &BigRational, source: U, target: U) -> Result<BigRational, ExactError> {
    if source == target {
        return Ok(value.clone());
    }

    match (source.definition_precision(), target.definition_precision()) {
        (UnitDefinitionPrecision::Exact, UnitDefinitionPrecision::Exact) => {}
        (
            UnitDefinitionPrecision::SharedApproximateScale(source_factor),
            UnitDefinitionPrecision::SharedApproximateScale(target_factor),
        ) if !source_factor.is_empty() && source_factor == target_factor => {}
        _ => {
            return Err(ExactError::ApproximateConversion {
                source_unit: source.symbol(),
                target_unit: target.symbol(),
            });
        }
    }

    Ok(convert_rational_between_definitions(
        value,
        source.definition()?,
        target.definition()?,
    ))
}
