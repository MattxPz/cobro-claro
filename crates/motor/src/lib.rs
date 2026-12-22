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
mod error;
mod fecha;
mod modelo;
mod moneda;

pub use calculo::{
    MAX_DIAS_ANTICIPACION, avisos_pendientes, cobros_entre, proximo_cobro, pruebas_por_terminar,
    totales_del_mes,
};
pub use error::ErrorMotor;
pub use fecha::Fecha;
pub use modelo::{
    Aviso, Ciclo, Cobro, DatosMoneda, Estado, PruebaPorTerminar, Suscripcion, TotalMoneda,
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
