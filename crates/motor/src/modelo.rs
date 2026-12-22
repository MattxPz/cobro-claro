use serde::{Deserialize, Serialize};

use crate::{Fecha, Moneda};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
#[cfg_attr(feature = "typescript", derive(tsify::Tsify))]
pub enum Ciclo {
    Semanal,
    Mensual,
    Anual,
    CadaNDias { dias: u32 },
    CadaNMeses { meses: u32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "typescript", derive(tsify::Tsify))]
pub enum Estado {
    Activa,
    Pausada,
    Cancelada,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "typescript",
    derive(tsify::Tsify),
    tsify(large_number_types_as_bigints)
)]
pub struct Suscripcion {
    pub id: String,
    pub nombre: String,
    pub categoria: String,
    pub precio: i64,
    pub moneda: Moneda,
    pub ciclo: Ciclo,
    pub primer_cobro: Fecha,
    pub empezo_como_prueba: bool,
    pub estado: Estado,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", tsify(optional))]
    pub enlace_cancelacion: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "typescript",
    derive(tsify::Tsify),
    tsify(large_number_types_as_bigints)
)]
pub struct Cobro {
    pub suscripcion_id: String,
    pub fecha: Fecha,
    pub monto: i64,
    pub moneda: Moneda,
    pub fin_de_prueba: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "typescript",
    derive(tsify::Tsify),
    tsify(large_number_types_as_bigints)
)]
pub struct PruebaPorTerminar {
    pub suscripcion_id: String,
    pub fecha_fin: Fecha,
    pub dias_restantes: u32,
    pub monto: i64,
    pub moneda: Moneda,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "typescript",
    derive(tsify::Tsify),
    tsify(large_number_types_as_bigints)
)]
pub struct Aviso {
    pub id: String,
    pub suscripcion_id: String,
    pub fecha_cobro: Fecha,
    pub fecha_aviso: Fecha,
    pub dias_anticipacion: u32,
    pub dias_restantes: u32,
    pub monto: i64,
    pub moneda: Moneda,
    pub fin_de_prueba: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "typescript",
    derive(tsify::Tsify),
    tsify(large_number_types_as_bigints)
)]
pub struct TotalMoneda {
    pub moneda: Moneda,
    pub cobrado: i64,
    pub prorrateado: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify::Tsify))]
pub struct DatosMoneda {
    pub codigo: Moneda,
    pub decimales: u8,
}
