use std::fmt;
use std::str::FromStr;

use jiff::Span;
use jiff::civil::Date;
use serde::{Deserialize, Serialize};

use crate::ErrorMotor;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
#[cfg_attr(feature = "typescript", derive(tsify::Tsify), tsify(type = "string"))]
pub struct Fecha(Date);

impl Fecha {
    pub fn nueva(anio: i16, mes: i8, dia: i8) -> Result<Self, ErrorMotor> {
        Date::new(anio, mes, dia)
            .map(Self)
            .map_err(|_| ErrorMotor::FechaInvalida {
                texto: format!("{anio:04}-{mes:02}-{dia:02}"),
            })
    }

    pub(crate) fn minima() -> Self {
        Self(Date::MIN)
    }

    pub(crate) fn maxima() -> Self {
        Self(Date::MAX)
    }

    pub(crate) fn fin_de_mes(self) -> Self {
        Self(self.0.last_of_month())
    }

    pub(crate) fn anio_y_mes(self) -> (i16, i8) {
        (self.0.year(), self.0.month())
    }

    pub(crate) fn inicio_de_mes(self) -> Self {
        Self(self.0.first_of_month())
    }

    pub(crate) fn dia(self) -> i8 {
        self.0.day()
    }

    pub(crate) fn con_dia(self, dia: i8) -> Option<Self> {
        Date::new(self.0.year(), self.0.month(), dia).ok().map(Self)
    }

    pub(crate) fn sumar_dias(self, dias: i64) -> Option<Self> {
        let lapso = Span::new().try_days(dias).ok()?;
        self.0.checked_add(lapso).ok().map(Self)
    }

    pub(crate) fn sumar_meses(self, meses: i64) -> Option<Self> {
        let lapso = Span::new().try_months(meses).ok()?;
        self.0.checked_add(lapso).ok().map(Self)
    }

    pub(crate) fn dias_hasta(self, otra: Self) -> i64 {
        self.0.duration_until(otra.0).as_hours() / 24
    }

    pub(crate) fn meses_de_calendario_hasta(self, otra: Self) -> i64 {
        let anios = i64::from(otra.0.year()) - i64::from(self.0.year());
        anios * 12 + i64::from(otra.0.month()) - i64::from(self.0.month())
    }
}

impl FromStr for Fecha {
    type Err = ErrorMotor;

    fn from_str(texto: &str) -> Result<Self, Self::Err> {
        texto
            .parse::<Date>()
            .ok()
            .filter(|fecha| fecha.to_string() == texto)
            .map(Self)
            .ok_or_else(|| ErrorMotor::FechaInvalida {
                texto: texto.to_owned(),
            })
    }
}

impl fmt::Display for Fecha {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl TryFrom<String> for Fecha {
    type Error = ErrorMotor;

    fn try_from(texto: String) -> Result<Self, Self::Error> {
        texto.parse()
    }
}

impl From<Fecha> for String {
    fn from(fecha: Fecha) -> Self {
        fecha.to_string()
    }
}
