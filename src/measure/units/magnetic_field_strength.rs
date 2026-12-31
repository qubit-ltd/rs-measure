// =============================================================================
//    Copyright (c) 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================
//! Units for persisted magnetic field strength measurements.

#[cfg(feature = "uom")]
use uom::si::f64::MagneticFieldStrength as UomMagneticFieldStrength;
#[cfg(feature = "uom")]
use uom::si::magnetic_field_strength::ampere_per_meter;

use crate::UnitDefinitionPrecision;
use crate::define_unit_family;
#[cfg(feature = "uom")]
use crate::impl_uom_unit;

define_unit_family! {
    /// Units for persisted magnetic field strength measurements.
    ///
    /// # Examples
    ///
    /// ```
    /// use qubit_measure::unit::MagneticFieldStrength;
    /// use qubit_measure::unit::Unit;
    ///
    /// let unit = MagneticFieldStrength::AmperePerMeter;
    /// assert_eq!(unit.symbol(), "A/m");
    /// ```
    pub enum MagneticFieldStrength for "magnetic_field_strength" {
        /// Ampere per meter (`A/m`).
        AmperePerMeter => { symbol: "A/m"; definition: crate::consts::magnetic_field_strength::AMPERE_PER_METER; }
        /// Ampere per centimeter (`A/cm`).
        AmperePerCentimeter => { symbol: "A/cm"; definition: crate::consts::magnetic_field_strength::AMPERE_PER_CENTIMETER; }
        /// Oersted (`Oe`).
        Oersted => { symbol: "Oe"; definition: crate::consts::magnetic_field_strength::OERSTED; precision: UnitDefinitionPrecision::Approximate; }
    }
}

#[cfg(feature = "uom")]
impl_uom_unit! {
    MagneticFieldStrength, UomMagneticFieldStrength {
        base: ampere_per_meter;
    }
}
