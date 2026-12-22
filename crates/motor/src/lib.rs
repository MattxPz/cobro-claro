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
mod compartido;
mod costo;
mod decimal;
mod error;
mod fecha;
mod historial;
mod modelo;
mod moneda;

pub use calculo::{
    MAX_DIAS_ANTICIPACION, avisos_pendientes, cobros_entre, proximo_cobro, pruebas_por_terminar,
    totales_del_mes,
};
pub use compartido::{
    dividir_cobro, marcar_pagado, pagos_pendientes, registrar_pago, registrar_reparto, saldos,
};
pub use costo::{MAX_DIAS_TASA_RECIENTE, antiguedad_tasa, costo_real};
pub use decimal::Decimal;
pub use error::ErrorMotor;
pub use fecha::Fecha;
pub use historial::{
    corregir_precio, desgloses_de_aumento, guardar_tasas_de_cobro, registrar_cambio_de_precio,
    variaciones_de_precio,
};
pub use modelo::{
    AntiguedadTasa, Aviso, BaseCargo, Cargo, CargoCalculado, CargoIncluido, Ciclo, ClaseCargo,
    Cobro, CobroCompartido, CostoReal, DatosMoneda, DesgloseAumento, DesglosesAumento, Division,
    Estado, Inclusion, MontoFijo, PagoPendiente, Parte, PartePorcentaje, Participante,
    PrecioVigente, PruebaPorTerminar, Reparto, Saldo, SolicitudCosto, Suscripcion, Tasa,
    TasasDeCobro, TotalMoneda, VariacionPrecio, VariacionesPrecio,
};
pub use moneda::Moneda;

pub fn saludo() -> String {
    String::from("El motor de Cobro Claro está funcionando.")
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn saludo_devuelve_el_texto_esperado() {
        assert_eq!(saludo(), "El motor de Cobro Claro está funcionando.");
    }
}
