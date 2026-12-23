use std::time::Duration;

use futures_util::future::{Either, select};
use serde::{Deserialize, Serialize};
use worker::wasm_bindgen::JsValue;
use worker::{Delay, Fetch, Headers, Method, Request, RequestInit, Response, Result};

use crate::configuracion::Configuracion;

const DIRECCION: &str = "https://api.resend.com";
const AGENTE: &str = "cobro-claro-correo/1.0";
const ESPERA_MAXIMA: Duration = Duration::from_secs(8);
const PAUSAS: [u64; 2] = [1, 3];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resultado {
    Enviado,
    Dudoso,
    Ocupado,
    SinCuota,
    SinPermiso,
    Invalido,
}

#[derive(Default, Deserialize)]
struct Falla {
    #[serde(default)]
    name: String,
    #[serde(default)]
    message: String,
}

fn clasificar(estado: u16, nombre: &str, mensaje: &str) -> Resultado {
    match (estado, nombre) {
        (200..=299, _) | (409, "invalid_idempotent_request") => Resultado::Enviado,
        (429, "daily_quota_exceeded" | "monthly_quota_exceeded") => Resultado::SinCuota,
        (429, _) => Resultado::Ocupado,
        (401 | 403 | 404 | 405, _) => Resultado::SinPermiso,
        (400, _) if mensaje.contains("API key") => Resultado::SinPermiso,
        (400 | 422, _) => Resultado::Invalido,
        _ => Resultado::Dudoso,
    }
}

async fn intentar(peticion: Request) -> Resultado {
    let respuesta = async {
        let mut respuesta: Response = Fetch::Request(peticion).send().await?;
        let estado = respuesta.status_code();
        let falla = if (200..300).contains(&estado) {
            Falla::default()
        } else {
            respuesta.json().await.unwrap_or_default()
        };
        Ok::<_, worker::Error>(clasificar(estado, &falla.name, &falla.message))
    };
    let espera = Delay::from(ESPERA_MAXIMA);
    match select(Box::pin(respuesta), Box::pin(espera)).await {
        Either::Left((Ok(resultado), _)) => resultado,
        Either::Left((Err(_), _)) | Either::Right(_) => Resultado::Dudoso,
    }
}

pub async fn enviar<T: Serialize>(
    configuracion: &Configuracion,
    ruta: &str,
    llave: &str,
    contenido: &T,
) -> Result<Resultado> {
    let cuerpo = serde_json::to_string(contenido)?;
    let preparar = || {
        let cabeceras = Headers::new();
        cabeceras.set(
            "Authorization",
            &format!("Bearer {}", configuracion.clave_proveedor),
        )?;
        cabeceras.set("Content-Type", "application/json")?;
        cabeceras.set("User-Agent", AGENTE)?;
        cabeceras.set("Idempotency-Key", llave)?;
        let mut opciones = RequestInit::new();
        opciones
            .with_method(Method::Post)
            .with_headers(cabeceras)
            .with_body(Some(JsValue::from_str(&cuerpo)));
        Request::new_with_init(&format!("{DIRECCION}{ruta}"), &opciones)
    };
    let mut resultado = intentar(preparar()?).await;
    for pausa in PAUSAS {
        if !matches!(resultado, Resultado::Dudoso | Resultado::Ocupado) {
            break;
        }
        Delay::from(Duration::from_secs(pausa)).await;
        resultado = match (resultado, intentar(preparar()?).await) {
            (Resultado::Dudoso, Resultado::Ocupado) => Resultado::Dudoso,
            (_, nuevo) => nuevo,
        };
    }
    Ok(resultado)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn distingue_que_se_puede_repetir_sin_riesgo() {
        for (estado, nombre, mensaje, esperado) in [
            (200, "", "", Resultado::Enviado),
            (409, "invalid_idempotent_request", "", Resultado::Enviado),
            (409, "concurrent_idempotent_requests", "", Resultado::Dudoso),
            (429, "rate_limit_exceeded", "", Resultado::Ocupado),
            (429, "daily_quota_exceeded", "", Resultado::SinCuota),
            (429, "monthly_quota_exceeded", "", Resultado::SinCuota),
            (403, "validation_error", "", Resultado::SinPermiso),
            (
                400,
                "validation_error",
                "API key is invalid",
                Resultado::SinPermiso,
            ),
            (422, "validation_error", "", Resultado::Invalido),
            (500, "application_error", "", Resultado::Dudoso),
            (503, "", "", Resultado::Dudoso),
        ] {
            assert_eq!(
                clasificar(estado, nombre, mensaje),
                esperado,
                "{estado} {nombre}"
            );
        }
    }
}
