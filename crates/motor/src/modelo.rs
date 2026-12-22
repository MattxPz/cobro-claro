use serde::{Deserialize, Serialize};

use crate::{Decimal, Fecha, Moneda};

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "typescript", derive(tsify::Tsify))]
pub enum ClaseCargo {
    Impuesto,
    Comision,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "typescript", derive(tsify::Tsify))]
pub enum BaseCargo {
    PrecioBase,
    PrecioConImpuestos,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "typescript", derive(tsify::Tsify))]
pub enum Inclusion {
    Precio,
    Tasa,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify::Tsify))]
pub struct Cargo {
    pub id: String,
    pub nombre: String,
    pub clase: ClaseCargo,
    pub base: BaseCargo,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", tsify(optional))]
    pub porcentaje: Option<Decimal>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify::Tsify))]
pub struct CargoIncluido {
    pub cargo_id: String,
    pub porcentaje: Decimal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify::Tsify))]
pub struct Tasa {
    pub moneda: Moneda,
    pub por_dolar: Decimal,
    #[serde(default)]
    #[cfg_attr(feature = "typescript", tsify(optional))]
    pub cargos_incluidos: Vec<CargoIncluido>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "typescript",
    derive(tsify::Tsify),
    tsify(large_number_types_as_bigints)
)]
pub struct SolicitudCosto {
    pub precio: i64,
    pub moneda: Moneda,
    pub moneda_destino: Moneda,
    pub tasas: Vec<Tasa>,
    pub cargos: Vec<Cargo>,
    #[serde(default)]
    #[cfg_attr(feature = "typescript", tsify(optional))]
    pub cargos_incluidos_en_precio: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "typescript",
    derive(tsify::Tsify),
    tsify(large_number_types_as_bigints)
)]
pub struct CargoCalculado {
    pub id: String,
    pub nombre: String,
    pub clase: ClaseCargo,
    pub base: BaseCargo,
    pub porcentaje: Decimal,
    pub monto: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", tsify(optional))]
    pub incluido_en: Option<Inclusion>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "typescript",
    derive(tsify::Tsify),
    tsify(large_number_types_as_bigints)
)]
pub struct CostoReal {
    pub moneda: Moneda,
    pub precio_convertido: i64,
    pub cargos: Vec<CargoCalculado>,
    pub total: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify::Tsify))]
pub struct AntiguedadTasa {
    pub dias: u32,
    pub vieja: bool,
}
