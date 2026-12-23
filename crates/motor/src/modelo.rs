use serde::{Deserialize, Serialize};

use crate::{Decimal, ErrorMotor, Fecha, Moneda};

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "typescript",
    derive(tsify::Tsify),
    tsify(large_number_types_as_bigints)
)]
pub struct PrecioVigente {
    pub desde: Fecha,
    pub monto: i64,
    pub moneda: Moneda,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify::Tsify))]
pub struct TasasDeCobro {
    pub fecha: Fecha,
    pub tasas: Vec<Tasa>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify::Tsify))]
pub struct Participante {
    pub id: String,
    pub nombre: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify::Tsify))]
pub struct PartePorcentaje {
    pub participante_id: String,
    pub porcentaje: Decimal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "typescript",
    derive(tsify::Tsify),
    tsify(large_number_types_as_bigints)
)]
pub struct MontoFijo {
    pub participante_id: String,
    pub monto: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
#[cfg_attr(
    feature = "typescript",
    derive(tsify::Tsify),
    tsify(large_number_types_as_bigints)
)]
pub enum Division {
    PartesIguales {
        participantes: Vec<String>,
    },
    Porcentajes {
        partes: Vec<PartePorcentaje>,
    },
    MontosFijos {
        moneda: Moneda,
        montos: Vec<MontoFijo>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "typescript",
    derive(tsify::Tsify),
    tsify(large_number_types_as_bigints)
)]
pub struct Reparto {
    pub desde: Fecha,
    pub pagador: String,
    pub division: Division,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify::Tsify))]
pub struct Calendario {
    pub desde: Fecha,
    pub ancla: Fecha,
    pub ciclo: Ciclo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify::Tsify))]
pub struct Pausa {
    pub desde: Fecha,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", tsify(optional))]
    pub hasta: Option<Fecha>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify::Tsify))]
pub struct CambioDeFecha {
    pub antes: Fecha,
    pub despues: Fecha,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "typescript",
    derive(tsify::Tsify),
    tsify(large_number_types_as_bigints)
)]
pub struct CorreccionDeFecha {
    pub suscripcion: Suscripcion,
    pub fechas: Vec<CambioDeFecha>,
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
    pub precios: Vec<PrecioVigente>,
    pub ciclo: Ciclo,
    pub primer_cobro: Fecha,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "typescript", tsify(optional))]
    pub calendarios: Vec<Calendario>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "typescript", tsify(optional))]
    pub pausas: Vec<Pausa>,
    pub empezo_como_prueba: bool,
    pub estado: Estado,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", tsify(optional))]
    pub enlace_cancelacion: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "typescript", tsify(optional))]
    pub tasas_de_cobros: Vec<TasasDeCobro>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "typescript", tsify(optional))]
    pub participantes: Vec<Participante>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "typescript", tsify(optional))]
    pub repartos: Vec<Reparto>,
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
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "typescript", tsify(optional))]
    pub tasas: Vec<Tasa>,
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "estado", rename_all = "snake_case")]
#[cfg_attr(
    feature = "typescript",
    derive(tsify::Tsify),
    tsify(large_number_types_as_bigints)
)]
pub enum VariacionPrecio {
    SinDatos,
    NoComparables {
        anterior: PrecioVigente,
        actual: PrecioVigente,
    },
    Comparable {
        anterior: PrecioVigente,
        actual: PrecioVigente,
        diferencia: i64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "typescript", tsify(optional))]
        porcentaje: Option<Decimal>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "typescript",
    derive(tsify::Tsify),
    tsify(large_number_types_as_bigints)
)]
pub struct VariacionesPrecio {
    pub desde_anterior: VariacionPrecio,
    pub ultimos_12_meses: VariacionPrecio,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "estado", rename_all = "snake_case")]
#[cfg_attr(
    feature = "typescript",
    derive(tsify::Tsify),
    tsify(large_number_types_as_bigints)
)]
pub enum DesgloseAumento {
    SinDatos,
    NoComparables {
        moneda_anterior: Moneda,
        moneda_actual: Moneda,
    },
    Comparable {
        moneda: Moneda,
        cobro_anterior: Fecha,
        cobro_actual: Fecha,
        monto_anterior: i64,
        monto_actual: i64,
        aumento: i64,
        por_servicio: i64,
        por_tipo_de_cambio: i64,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "typescript",
    derive(tsify::Tsify),
    tsify(large_number_types_as_bigints)
)]
pub struct DesglosesAumento {
    pub desde_anterior: DesgloseAumento,
    pub ultimos_12_meses: DesgloseAumento,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "typescript",
    derive(tsify::Tsify),
    tsify(large_number_types_as_bigints)
)]
pub struct Parte {
    pub participante_id: String,
    pub monto: i64,
    pub pagado: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "typescript",
    derive(tsify::Tsify),
    tsify(large_number_types_as_bigints)
)]
pub struct CobroCompartido {
    pub suscripcion_id: String,
    pub fecha: Fecha,
    pub moneda: Moneda,
    pub total: i64,
    pub pagador: String,
    pub partes: Vec<Parte>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "typescript",
    derive(tsify::Tsify),
    tsify(large_number_types_as_bigints)
)]
pub struct PagoPendiente {
    pub participante_id: String,
    pub nombre: String,
    pub servicio: String,
    pub fecha_cobro: Fecha,
    pub moneda: Moneda,
    pub monto: i64,
    pub importe: Decimal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "typescript",
    derive(tsify::Tsify),
    tsify(large_number_types_as_bigints)
)]
pub struct Saldo {
    pub participante_id: String,
    pub moneda: Moneda,
    pub le_deben: i64,
    pub debe: i64,
    pub saldo: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "typescript",
    derive(tsify::Tsify),
    tsify(large_number_types_as_bigints)
)]
pub struct SuscripcionConCargos {
    pub suscripcion: Suscripcion,
    pub cargos_incluidos_en_precio: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "typescript",
    derive(tsify::Tsify),
    tsify(large_number_types_as_bigints)
)]
pub struct Contexto {
    pub hoy: Fecha,
    pub moneda: Moneda,
    pub tasas: Vec<Tasa>,
    pub cargos: Vec<Cargo>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "estado", rename_all = "snake_case")]
#[cfg_attr(
    feature = "typescript",
    derive(tsify::Tsify),
    tsify(large_number_types_as_bigints)
)]
pub enum ResultadoCosto {
    Calculado { costo: CostoReal },
    NoDisponible { error: ErrorMotor },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "typescript",
    derive(tsify::Tsify),
    tsify(large_number_types_as_bigints)
)]
pub struct CobroConCosto {
    pub cobro: Cobro,
    pub resultado: ResultadoCosto,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", tsify(optional))]
    pub subio_desde: Option<PrecioVigente>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "typescript",
    derive(tsify::Tsify),
    tsify(large_number_types_as_bigints)
)]
pub struct TotalEstimado {
    pub total: i64,
    pub cantidad: u32,
    pub sin_costo: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "typescript",
    derive(tsify::Tsify),
    tsify(large_number_types_as_bigints)
)]
pub struct DiaDeCobros {
    pub fecha: Fecha,
    pub dias_restantes: u32,
    pub dias_vacios_antes: u32,
    pub total: TotalEstimado,
    pub cobros: Vec<CobroConCosto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "typescript",
    derive(tsify::Tsify),
    tsify(large_number_types_as_bigints)
)]
pub struct MesDeCobros {
    pub inicio: Fecha,
    pub fin: Fecha,
    pub dias_vacios_al_final: u32,
    pub total: TotalEstimado,
    pub dias: Vec<DiaDeCobros>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "typescript",
    derive(tsify::Tsify),
    tsify(large_number_types_as_bigints)
)]
pub struct GastoSuscripcion {
    pub suscripcion_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", tsify(optional))]
    pub mensual: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "typescript",
    derive(tsify::Tsify),
    tsify(large_number_types_as_bigints)
)]
pub struct GastoCategoria {
    pub categoria: String,
    pub mensual: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", tsify(optional))]
    pub porcentaje: Option<Decimal>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "typescript",
    derive(tsify::Tsify),
    tsify(large_number_types_as_bigints)
)]
pub struct ResumenGastos {
    pub inicio: Fecha,
    pub mes: TotalEstimado,
    pub mensual: TotalEstimado,
    pub categorias: Vec<GastoCategoria>,
    pub suscripciones: Vec<GastoSuscripcion>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "typescript",
    derive(tsify::Tsify),
    tsify(large_number_types_as_bigints)
)]
pub struct CobroSinDividir {
    pub suscripcion_id: String,
    pub fecha: Fecha,
    pub error: ErrorMotor,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "typescript",
    derive(tsify::Tsify),
    tsify(large_number_types_as_bigints)
)]
pub struct DivisionPendiente {
    pub divididos: Vec<CobroCompartido>,
    pub sin_dividir: Vec<CobroSinDividir>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify::Tsify))]
pub struct OpcionDeAjuste {
    pub siguientes: Vec<Fecha>,
    pub ciclo: Ciclo,
    pub como_siempre: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify::Tsify))]
pub struct AjusteDeCobro {
    pub esperado: Fecha,
    pub opciones: Vec<OpcionDeAjuste>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "typescript",
    derive(tsify::Tsify),
    tsify(large_number_types_as_bigints)
)]
pub struct CobroDeCalendario {
    pub identificador: String,
    pub cobro: Cobro,
    pub resultado: ResultadoCosto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "typescript",
    derive(tsify::Tsify),
    tsify(large_number_types_as_bigints)
)]
pub struct AvisoProgramado {
    pub numero: u32,
    pub identificador: String,
    pub fecha_aviso: Fecha,
    pub dias_anticipacion: u32,
    pub cobro: Cobro,
    pub resultado: ResultadoCosto,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", tsify(optional))]
    pub subio_desde: Option<PrecioVigente>,
}
