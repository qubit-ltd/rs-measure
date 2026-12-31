// =============================================================================
//    Copyright (c) 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================
//! Units for persisted angle measurements.

#[cfg(feature = "uom")]
use uom::si::angle::radian;
#[cfg(feature = "uom")]
use uom::si::f64::Angle as UomAngle;

use crate::UnitDefinitionPrecision;
use crate::define_unit_family;
#[cfg(feature = "uom")]
use crate::impl_uom_unit;

define_unit_family! {
    /// Units for persisted angle measurements.
    ///
    /// # Examples
    ///
    /// ```
    /// use qubit_measure::unit::Angle;
    ///
    /// let degree: Angle = "°".parse().expect("the degree symbol is valid");
    /// assert_eq!(degree.to_string(), "°");
    /// ```
    pub enum Angle for "angle" {
        /// Radian (`rad`).
        Radian => { symbol: "rad"; definition: crate::consts::angle::RADIAN; }
        /// Degree (`°`).
        Degree => { symbol: "°"; definition: crate::consts::angle::DEGREE; precision: UnitDefinitionPrecision::SharedApproximateScale("pi"); aliases: ["deg"]; }
        /// Revolution (`r`).
        Revolution => { symbol: "r"; definition: crate::consts::angle::REVOLUTION; precision: UnitDefinitionPrecision::SharedApproximateScale("pi"); aliases: ["rev", "turn"]; }
        /// Arcminute (`′`).
        Minute => { symbol: "′"; definition: crate::consts::angle::MINUTE; precision: UnitDefinitionPrecision::SharedApproximateScale("pi"); aliases: ["arcmin"]; }
        /// Arcsecond (`″`).
        Second => { symbol: "″"; definition: crate::consts::angle::SECOND; precision: UnitDefinitionPrecision::SharedApproximateScale("pi"); aliases: ["arcsec"]; }
    }
}

#[cfg(feature = "uom")]
impl_uom_unit! {
    Angle, UomAngle {
        base: radian;
    }
}
