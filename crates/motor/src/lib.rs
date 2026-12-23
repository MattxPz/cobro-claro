#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::float_arithmetic
    )
)]

mod calculo;
mod calendario;
mod compartido;
mod correccion;
mod costo;
mod decimal;
mod entrada;
mod error;
mod fecha;
mod historial;
mod modelo;
mod moneda;
mod panorama;
mod pausas;

pub use calculo::{
    MAX_DIAS_ANTICIPACION, avisos_pendientes, cobros_entre, proximo_cobro, pruebas_por_terminar,
    totales_del_mes,
};
pub use calendario::{
    cambiar_ritmo, deducir_ciclos, mover_cobro, opciones_de_ajuste, siguientes_con_ciclo,
    siguientes_fechas, ultimo_cobro,
};
pub use compartido::{
    dividir_cobro, marcar_pagado, pagos_pendientes, registrar_pago, registrar_reparto, saldos,
};
pub use correccion::corregir_primer_cobro;
pub use costo::{MAX_DIAS_TASA_RECIENTE, antiguedad_tasa, costo_real};
pub use decimal::Decimal;
pub use entrada::{importe, leer_decimal, leer_monto, leer_porcentaje};
pub use error::ErrorMotor;
pub use fecha::Fecha;
pub use historial::{
    corregir_precio, desgloses_de_aumento, guardar_tasas_de_cobro, registrar_cambio_de_precio,
    variaciones_de_precio,
};
pub use modelo::{
    AjusteDeCobro, AntiguedadTasa, Aviso, AvisoProgramado, BaseCargo, Calendario, CambioDeFecha,
    Cargo, CargoCalculado, CargoIncluido, Ciclo, ClaseCargo, Cobro, CobroCompartido, CobroConCosto,
    CobroDeCalendario, CobroSinDividir, Contexto, CorreccionDeFecha, CostoReal, DatosMoneda,
    DesgloseAumento, DesglosesAumento, DiaDeCobros, Division, DivisionPendiente, Estado,
    GastoCategoria, GastoSuscripcion, Inclusion, MesDeCobros, MontoFijo, OpcionDeAjuste,
    PagoPendiente, Parte, PartePorcentaje, Participante, Pausa, PrecioVigente, PruebaPorTerminar,
    Reparto, ResultadoCosto, ResumenGastos, Saldo, SolicitudCosto, Suscripcion,
    SuscripcionConCargos, Tasa, TasasDeCobro, TotalEstimado, TotalMoneda, VariacionPrecio,
    VariacionesPrecio,
};
pub use moneda::Moneda;
pub use panorama::{
    MAX_AVISOS_PROGRAMADOS, agenda, avisos_programados, cobros_para_calendario, dividir_pendientes,
    poner_al_dia, precio_actual, proximo_con_costo, proximo_dia, resumen_de_gastos,
    validar_suscripciones,
};
pub use pausas::{fechas_al_reanudar, pausar, reanudar, reconocer_pausa};
