//! Integer minor units and ISO 4217 currency codes. No floating point, no
//! formatting (AGENTS.md §6/§8).

use serde::{Deserialize, Serialize};

use crate::shared::error::AppError;

/// A valid ISO 4217 alphabetic code (three uppercase ASCII letters).
///
/// The checked-in list covers actively used codes; membership is validated on
/// parse so a bad code never reaches storage.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Currency(String);

impl Currency {
    /// Parse and validate an ISO 4217 alpha-3 code.
    ///
    /// # Errors
    /// Returns [`AppError::Validation`] when the code is unknown.
    pub fn parse(code: &str) -> crate::shared::error::Result<Self> {
        let code = code.trim().to_uppercase();
        if ACTIVE_CODES.contains(&code.as_str()) {
            Ok(Self(code))
        } else {
            Err(AppError::validation(
                "currency must be a valid ISO 4217 code",
            ))
        }
    }

    /// The three-letter code.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Currency {
    type Error = AppError;

    fn try_from(value: String) -> crate::shared::error::Result<Self> {
        Self::parse(&value)
    }
}

impl From<Currency> for String {
    fn from(value: Currency) -> Self {
        value.0
    }
}

/// An amount in minor units (e.g. cents) with its currency.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Money {
    /// Non-negative amount in minor units.
    pub amount_minor: i64,
    /// ISO 4217 code.
    pub currency: Currency,
}

impl Money {
    /// Create an amount, rejecting negatives.
    ///
    /// # Errors
    /// Returns [`AppError::Validation`] for a negative amount.
    pub fn new(amount_minor: i64, currency: Currency) -> crate::shared::error::Result<Self> {
        if amount_minor < 0 {
            return Err(AppError::validation("amount must be non-negative"));
        }
        Ok(Self {
            amount_minor,
            currency,
        })
    }
}

/// Actively used ISO 4217 alphabetic codes.
const ACTIVE_CODES: &[&str] = &[
    "AED", "AFN", "ALL", "AMD", "ANG", "AOA", "ARS", "AUD", "AWG", "AZN", "BAM", "BBD", "BDT",
    "BGN", "BHD", "BIF", "BMD", "BND", "BOB", "BOV", "BRL", "BSD", "BTN", "BWP", "BYN", "BZD",
    "CAD", "CDF", "CHE", "CHF", "CHW", "CLF", "CLP", "CNY", "COP", "COU", "CRC", "CUC", "CUP",
    "CVE", "CZK", "DJF", "DKK", "DOP", "DZD", "EGP", "ERN", "ETB", "EUR", "FJD", "FKP", "GBP",
    "GEL", "GHS", "GIP", "GMD", "GNF", "GTQ", "GYD", "HKD", "HNL", "HTG", "HUF", "IDR", "ILS",
    "INR", "IQD", "IRR", "ISK", "JMD", "JOD", "JPY", "KES", "KGS", "KHR", "KMF", "KPW", "KRW",
    "KWD", "KYD", "KZT", "LAK", "LBP", "LKR", "LRD", "LSL", "LYD", "MAD", "MDL", "MGA", "MKD",
    "MMK", "MNT", "MOP", "MRU", "MUR", "MVR", "MWK", "MXN", "MXV", "MYR", "MZN", "NAD", "NGN",
    "NIO", "NOK", "NPR", "NZD", "OMR", "PAB", "PEN", "PGK", "PHP", "PKR", "PLN", "PYG", "QAR",
    "RON", "RSD", "RUB", "RWF", "SAR", "SBD", "SCR", "SDG", "SEK", "SGD", "SHP", "SLE", "SOS",
    "SRD", "SSP", "STN", "SVC", "SYP", "SZL", "THB", "TJS", "TMT", "TND", "TOP", "TRY", "TTD",
    "TWD", "TZS", "UAH", "UGX", "USD", "USN", "UYI", "UYU", "UYW", "UZS", "VED", "VES", "VND",
    "VUV", "WST", "XAF", "XCD", "XDR", "XOF", "XPF", "XSU", "XUA", "XXX", "YER", "ZAR", "ZMW",
    "ZWG",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_codes_case_insensitively() {
        assert_eq!(Currency::parse("usd").unwrap().as_str(), "USD");
        assert_eq!(Currency::parse("EUR").unwrap().as_str(), "EUR");
    }

    #[test]
    fn rejects_unknown_and_malformed_codes() {
        assert!(Currency::parse("ZZZ").is_err());
        assert!(Currency::parse("US").is_err());
        assert!(Currency::parse("US12").is_err());
    }

    #[test]
    fn money_rejects_negative_amounts() {
        let usd = Currency::parse("USD").unwrap();
        assert!(Money::new(-1, usd.clone()).is_err());
        assert!(Money::new(0, usd).is_ok());
    }

    #[test]
    fn currency_round_trips_through_serde() {
        let json = serde_json::to_string(&Currency::parse("GBP").unwrap()).unwrap();
        assert_eq!(json, "\"GBP\"");
        let back: Currency = serde_json::from_str(&json).unwrap();
        assert_eq!(back.as_str(), "GBP");
    }
}
