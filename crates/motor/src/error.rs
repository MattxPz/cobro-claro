use std::fmt;

use serde::{Deserialize, Serialize};

use crate::{Fecha, Moneda};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
#[cfg_attr(feature = "typescript", derive(tsify::Tsify))]
pub enum ErrorMotor {
    EntradaInvalida {
        detalle: String,
    },
    FechaInvalida {
        texto: String,
    },
    FechaFueraDeRango,
    RangoInvalido,
    MesInvalido {
        anio: i16,
        mes: i8,
    },
    CicloInvalido {
        suscripcion_id: String,
    },
    PrecioNegativo {
        suscripcion_id: String,
    },
    IdDuplicado {
        suscripcion_id: String,
    },
    AnticipacionInvalida {
        dias: u32,
    },
    Desbordamiento {
        moneda: Moneda,
    },
    DecimalInvalido {
        texto: String,
    },
    MontoNegativo,
    TasaAusente {
        moneda: Moneda,
    },
    TasaInvalida {
        moneda: Moneda,
    },
    TasaDuplicada {
        moneda: Moneda,
    },
    PorcentajeAusente {
        cargo_id: String,
    },
    PorcentajeInvalido {
        cargo_id: String,
    },
    CargoDuplicado {
        cargo_id: String,
    },
    CargoDesconocido {
        cargo_id: String,
    },
    CargoIncluidoIncompatible {
        cargo_id: String,
    },
    SinPrecioInicial {
        suscripcion_id: String,
    },
    PreciosDesordenados {
        suscripcion_id: String,
    },
    PrecioInexistente {
        desde: Fecha,
    },
    PrecioYaRegistrado {
        desde: Fecha,
    },
    CobroInexistente {
        fecha: Fecha,
    },
    CobroFuturo {
        fecha: Fecha,
    },
    ParticipanteDuplicado {
        participante_id: String,
    },
    ParticipanteDesconocido {
        participante_id: String,
    },
    PagadorSinParte {
        participante_id: String,
    },
    PagadorConMontoFijo {
        participante_id: String,
    },
    ParteInvalida {
        participante_id: String,
    },
    PorcentajesNoSumanCien,
    MontosSuperanCobro,
    MonedaDistinta {
        esperada: Moneda,
        recibida: Moneda,
    },
    PagoInvalido,
    CobroNoReciente {
        fecha: Fecha,
    },
    CobroSinCambio {
        fecha: Fecha,
    },
    ReanudacionInvalida {
        fecha: Fecha,
    },
    PausaInvalida {
        suscripcion_id: String,
    },
    AjusteInvalido,
    CalendarioInvalido {
        suscripcion_id: String,
    },
    DecimalesDeMas {
        moneda: Moneda,
    },
    PagoExcesivo {
        participante_id: String,
    },
    CobroDuplicado {
        suscripcion_id: String,
        fecha: Fecha,
    },
    CobroCompartidoInvalido {
        suscripcion_id: String,
        fecha: Fecha,
    },
}

impl fmt::Display for ErrorMotor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self, f)
    }
}

impl std::error::Error for ErrorMotor {}
