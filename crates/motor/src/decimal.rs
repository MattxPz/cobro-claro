use std::fmt;
use std::str::FromStr;

use num_rational::BigRational;
use serde::{Deserialize, Serialize};

use crate::ErrorMotor;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
#[cfg_attr(feature = "typescript", derive(tsify::Tsify), tsify(type = "string"))]
pub struct Decimal(rust_decimal::Decimal);

impl Decimal {
    pub fn es_cero(self) -> bool {
        self.0.is_zero()
    }

    pub fn es_negativo(self) -> bool {
        self.0.is_sign_negative()
    }

    pub(crate) fn fraccion(self) -> BigRational {
        BigRational::new(self.0.mantissa().into(), 10_i128.pow(self.0.scale()).into())
    }
}

impl FromStr for Decimal {
    type Err = ErrorMotor;

    fn from_str(texto: &str) -> Result<Self, Self::Err> {
        rust_decimal::Decimal::from_str_exact(texto)
            .ok()
            .filter(|decimal| decimal.to_string() == texto)
            .map(Self)
            .ok_or_else(|| ErrorMotor::DecimalInvalido {
                texto: texto.to_owned(),
            })
    }
}

impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl TryFrom<String> for Decimal {
    type Error = ErrorMotor;

    fn try_from(texto: String) -> Result<Self, Self::Error> {
        texto.parse()
    }
}

impl From<Decimal> for String {
    fn from(decimal: Decimal) -> Self {
        decimal.to_string()
    }
}
