// =============================================================================
//    Copyright (c) 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================
//! Serde encoding and canonical decoding of exact measurements.

use std::borrow::Cow;

use serde::Deserialize;
use serde::Deserializer;
use serde::Serialize;
use serde::Serializer;
use serde::de::Error;
use serde::ser::SerializeStruct;

use crate::MeasurementError;
use crate::Unit;
use crate::measure::ExactLimits;
use crate::measure::ExactMeasurement;
use crate::measure::ExactValue;

/// Decoded string fields, borrowed when the deserializer supports borrowing.
#[derive(Deserialize)]
#[serde(rename = "ExactMeasurement")]
struct ExactMeasurementWire<'a> {
    /// Stable quantity identifier.
    #[serde(borrow)]
    quantity: Cow<'a, str>,
    /// Canonical integer or reduced fraction.
    #[serde(borrow)]
    value: Cow<'a, str>,
    /// Stable canonical unit symbol.
    #[serde(borrow)]
    unit: Cow<'a, str>,
}

impl<U: Unit> ExactMeasurement<U> {
    /// Decodes a typed record and enforces canonical text and caller's limits.
    ///
    /// # Type Parameters
    ///
    /// * `D` - Deserializer that provides the exact wire record.
    ///
    /// # Parameters
    ///
    /// * `deserializer` - Source of the three string fields `quantity`, `value`
    ///   and `unit`.
    /// * `limits` - Byte limit for each decoded field and bit limits for the
    ///   reduced rational. The deserializer may allocate strings before their
    ///   decoded lengths are checked. Enforce raw payload limits separately.
    ///
    /// # Errors
    ///
    /// Returns a deserialization error for malformed fields, noncanonical
    /// symbols or values, a quantity mismatch, or a budget violation.
    pub fn deserialize_with_limits<'de, D: Deserializer<'de>>(
        deserializer: D,
        limits: ExactLimits,
    ) -> Result<Self, D::Error> {
        let wire = ExactMeasurementWire::deserialize(deserializer)?;
        limits.check_input(&wire.quantity).map_err(D::Error::custom)?;
        limits.check_input(&wire.unit).map_err(D::Error::custom)?;
        limits.check_input(&wire.value).map_err(D::Error::custom)?;
        if wire.quantity != U::QUANTITY {
            return Err(D::Error::custom(MeasurementError::QuantityMismatch {
                expected: U::QUANTITY.to_owned(),
                actual: wire.quantity.into_owned(),
            }));
        }
        let unit = U::parse_strict(&wire.unit).map_err(D::Error::custom)?;
        if wire.unit != unit.symbol() {
            return Err(D::Error::custom(MeasurementError::NonCanonicalUnit {
                quantity: U::QUANTITY.to_owned(),
                unit: wire.unit.into_owned(),
                canonical: unit.symbol().to_owned(),
            }));
        }
        let value = ExactValue::parse_canonical(&wire.value, limits).map_err(D::Error::custom)?;
        Ok(Self::new(value, unit))
    }
}

impl<U: Unit> Serialize for ExactMeasurement<U> {
    /// Serializes the quantity, canonical rational, and canonical unit as
    /// strings.
    ///
    /// # Type Parameters
    ///
    /// * `S` - Serializer for the destination format.
    ///
    /// # Parameters
    ///
    /// * `serializer` - Destination for the typed exact record.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut wire = serializer.serialize_struct("ExactMeasurement", 3)?;
        wire.serialize_field("quantity", U::QUANTITY)?;
        wire.serialize_field("value", &self.value().to_string())?;
        wire.serialize_field("unit", self.unit().symbol())?;
        wire.end()
    }
}

impl<'de, U: Unit> Deserialize<'de> for ExactMeasurement<U> {
    /// Decodes canonical exact records using unbounded rational budgets.
    ///
    /// # Type Parameters
    ///
    /// * `D` - Deserializer for the source format.
    ///
    /// # Parameters
    ///
    /// * `deserializer` - Source of the typed exact record.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::deserialize_with_limits(deserializer, ExactLimits::default())
    }
}
