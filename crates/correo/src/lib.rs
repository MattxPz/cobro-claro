#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

mod base;
mod claves;
mod configuracion;
mod horario;
mod mensajes;
mod paginas;
mod proveedor;
mod registros;
mod rutas;
mod tarea;
mod textos;
mod validacion;

use worker::{Context, Env, Request, Response, Result, ScheduleContext, ScheduledEvent, event};

use crate::base::Base;
use crate::configuracion::Configuracion;

#[event(fetch)]
async fn fetch(peticion: Request, env: Env, contexto: Context) -> Result<Response> {
    rutas::atender(peticion, env, contexto).await
}

#[event(scheduled)]
async fn scheduled(evento: ScheduledEvent, env: Env, _contexto: ScheduleContext) {
    let (Some(configuracion), Ok(base)) = (Configuracion::leer(&env), env.d1("BASE")) else {
        registros::falla("configuracion");
        return;
    };
    let ahora = evento.schedule() as i64;
    match tarea::ejecutar(&configuracion, &Base::nueva(base), ahora).await {
        Ok(resumen) => registros::tarea(&resumen),
        Err(_) => registros::falla("tarea"),
    }
}
