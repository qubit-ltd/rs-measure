// =============================================================================
//    Copyright (c) 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================
//! Precision metadata for stored unit definitions.

/// Describes the precision of a unit's stored conversion definition.
///
/// # Examples
///
/// ```
/// use qubit_measure::unit::Angle;
/// use qubit_measure::{Unit, UnitDefinitionPrecision};
///
/// assert_eq!(Angle::Radian.definition_precision(), UnitDefinitionPrecision::Exact);
/// assert_eq!(
///     Angle::Degree.definition_precision(),
///     Angle::Revolution.definition_precision(),
/// );
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum UnitDefinitionPrecision {
    /// The stored scale and offset are exact.
    #[default]
    Exact,
    /// The stored definition includes an approximation that cannot be
    /// cancelled using the available metadata.
    Approximate,
    /// The scale contains a shared approximate multiplier and the offset is
    /// exact.
    ///
    /// Within one unit family, units with the same nonempty identifier must
    /// contain the same stored multiplier in place of the same exact
    /// physical factor. The ratio of their stored scales is then exact.
    SharedApproximateScale(
        /// Identifier shared by the units using this exact physical factor.
        &'static str,
    ),
}
