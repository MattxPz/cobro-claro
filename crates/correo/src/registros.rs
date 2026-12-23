use serde_json::json;
use worker::{console_error, console_log};

use crate::proveedor::Resultado;
use crate::tarea::Resumen;

pub fn falla(donde: &'static str) {
    console_error!("{}", json!({ "falla": donde }));
}

pub fn confirmacion(resultado: Option<Resultado>) {
    let resultado = match resultado {
        Some(Resultado::Enviado) => "enviada",
        Some(Resultado::Dudoso | Resultado::Ocupado) => "por_reintentar",
        Some(Resultado::SinCuota) => "sin_cupo",
        Some(Resultado::SinPermiso) => "sin_permiso",
        Some(Resultado::Invalido) => "rechazada",
        None => "falla",
    };
    console_log!("{}", json!({ "confirmacion": resultado }));
}

pub fn tarea(resumen: &Resumen) {
    console_log!("{}", json!({ "tarea": resumen }));
}
