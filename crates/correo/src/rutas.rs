use std::rc::Rc;

use serde_json::json;
use worker::{Context, Date, Env, Error, Method, Request, Response, Result};

use crate::base::{Alta, Base, Limites, Nueva, Persona, Solicitud};
use crate::claves;
use crate::configuracion::Configuracion;
use crate::horario::dia_utc;
use crate::paginas::{self, Pagina};
use crate::registros;
use crate::tarea::{enviar_confirmacion, huellas_de};
use crate::validacion::{MAX_CUERPO, buzon, leer_lista, leer_registro, origen_de_red};

const POR_CORREO: i64 = 3;
const POR_ORIGEN: i64 = 10;
const CAMBIOS_POR_PERSONA: i64 = 60;

fn falla(codigo: &str, estado: u16) -> Result<Response> {
    Ok(Response::from_json(&json!({ "error": codigo }))?.with_status(estado))
}

fn con_origen(respuesta: Response, origen: Option<&str>) -> Result<Response> {
    let cabeceras = respuesta.headers();
    cabeceras.set("Cache-Control", "no-store")?;
    cabeceras.set("X-Content-Type-Options", "nosniff")?;
    cabeceras.set("Vary", "Origin")?;
    if let Some(origen) = origen {
        cabeceras.set("Access-Control-Allow-Origin", origen)?;
    }
    Ok(respuesta)
}

fn permisos_previos() -> Result<Response> {
    let respuesta = Response::empty()?.with_status(204);
    let cabeceras = respuesta.headers();
    cabeceras.set("Access-Control-Allow-Methods", "GET, POST, PUT, DELETE")?;
    cabeceras.set(
        "Access-Control-Allow-Headers",
        "authorization, content-type",
    )?;
    cabeceras.set("Access-Control-Max-Age", "86400")?;
    Ok(respuesta)
}

pub async fn atender(peticion: Request, env: Env, contexto: Context) -> Result<Response> {
    let ruta = peticion.path();
    match ruta.as_str() {
        "/estilo.css" => paginas::estilo(),
        "/confirmar" | "/baja" => {
            let respuesta = atender_enlace(&peticion, &env, ruta == "/confirmar").await;
            respuesta.or_else(|_| {
                registros::falla("enlace");
                paginas::FALLA.responder()
            })
        }
        "/registro" | "/avisos" | "/estado" => {
            let origen = peticion.headers().get("Origin")?;
            let Some(configuracion) = Configuracion::leer(&env) else {
                registros::falla("configuracion");
                return falla("sin_configurar", 503);
            };
            if origen
                .as_ref()
                .is_some_and(|origen| !configuracion.origenes.contains(origen))
            {
                return falla("origen", 403);
            }
            let respuesta = if peticion.method() == Method::Options {
                permisos_previos()
            } else {
                let servicio = Servicio {
                    base: Base::nueva(env.d1("BASE")?),
                    configuracion: Rc::new(configuracion),
                    ahora: i64::try_from(Date::now().as_millis()).unwrap_or(i64::MAX),
                };
                servicio.atender(peticion, &env, &contexto).await
            };
            con_origen(
                respuesta.or_else(|_| {
                    registros::falla("servicio");
                    falla("temporal", 503)
                })?,
                origen.as_deref(),
            )
        }
        _ => paginas::PERDIDA.responder(),
    }
}

async fn atender_enlace(peticion: &Request, env: &Env, confirmar: bool) -> Result<Response> {
    let clave = peticion
        .url()?
        .query_pairs()
        .find_map(|(nombre, valor)| (nombre == "clave").then(|| valor.into_owned()))
        .filter(|clave| claves::tiene_forma(clave));
    let Some(clave) = clave else {
        return paginas::PERDIDA.responder();
    };
    let pagina: Pagina = match (peticion.method(), confirmar) {
        (Method::Get, true) => paginas::CONFIRMAR,
        (Method::Get, false) => paginas::BAJA,
        (Method::Post, true) => {
            let ahora = i64::try_from(Date::now().as_millis()).unwrap_or(i64::MAX);
            let base = Base::nueva(env.d1("BASE")?);
            if base.confirmar(&claves::huella(&clave), ahora).await? {
                paginas::CONFIRMADO
            } else {
                paginas::VENCIDO
            }
        }
        (Method::Post, false) => {
            let base = Base::nueva(env.d1("BASE")?);
            base.dar_de_baja(&claves::huella(&clave)).await?;
            paginas::DADO_DE_BAJA
        }
        _ => return falla("metodo", 405),
    };
    pagina.responder()
}

struct Servicio {
    base: Base,
    configuracion: Rc<Configuracion>,
    ahora: i64,
}

impl Servicio {
    async fn atender(self, peticion: Request, env: &Env, contexto: &Context) -> Result<Response> {
        let direccion = peticion.headers().get("CF-Connecting-IP")?;
        let origen = self.huella("origen", &origen_de_red(direccion.as_deref()))?;
        if !env
            .rate_limiter("RAFAGA")?
            .limit(origen.clone())
            .await?
            .success
        {
            return falla("demasiadas", 429);
        }
        match (peticion.path().as_str(), peticion.method()) {
            ("/registro", Method::Post) => self.registrar(peticion, contexto, &origen).await,
            ("/registro", Method::Delete) => match self.persona(&peticion).await? {
                Some(persona) => {
                    self.base.borrar(&persona.id).await?;
                    Ok(Response::empty()?.with_status(204))
                }
                None => falla("sin_acceso", 401),
            },
            ("/avisos", Method::Put) => self.cambiar(peticion).await,
            ("/estado", Method::Get) => match self.persona(&peticion).await? {
                Some(persona) => Self::estado(&persona),
                None => falla("sin_acceso", 401),
            },
            _ => falla("metodo", 405),
        }
    }

    fn huella(&self, uso: &str, valor: &str) -> Result<String> {
        claves::derivar(&self.configuracion.secreto, uso, valor).ok_or(Error::BadEncoding)
    }

    fn estado(persona: &Persona) -> Result<Response> {
        Response::from_json(&json!({ "confirmado": persona.confirmada.is_some() }))
    }

    fn clave(peticion: &Request) -> Result<Option<String>> {
        Ok(peticion
            .headers()
            .get("Authorization")?
            .as_deref()
            .and_then(|valor| valor.strip_prefix("Bearer "))
            .filter(|clave| claves::tiene_forma(clave))
            .map(claves::huella))
    }

    async fn persona(&self, peticion: &Request) -> Result<Option<Persona>> {
        match Self::clave(peticion)? {
            Some(clave) => self.base.persona_con_clave(&clave, self.ahora).await,
            None => Ok(None),
        }
    }

    async fn cuerpo(peticion: &mut Request) -> Result<Option<Vec<u8>>> {
        let anunciado = peticion
            .headers()
            .get("Content-Length")?
            .and_then(|valor| valor.parse::<usize>().ok());
        if anunciado.is_none_or(|bytes| bytes > MAX_CUERPO) {
            return Ok(None);
        }
        let cuerpo = peticion.bytes().await?;
        Ok((cuerpo.len() <= MAX_CUERPO).then_some(cuerpo))
    }

    async fn registrar(
        self,
        mut peticion: Request,
        contexto: &Context,
        origen: &str,
    ) -> Result<Response> {
        let Some(cuerpo) = Self::cuerpo(&mut peticion).await? else {
            return falla("tamano", 413);
        };
        let hoy = dia_utc(self.ahora).ok_or(Error::BadEncoding)?;
        let Some(registro) = leer_registro(&cuerpo, hoy) else {
            return falla("invalido", 400);
        };
        let (cuenta, cupo) = self.base.contar_origen(origen, hoy, self.ahora).await?;
        if cuenta > POR_ORIGEN {
            return falla("demasiadas", 429);
        }
        let mut topes = self.configuracion.topes_de_registro();
        if cupo.hoy + cupo.pendientes >= topes.diario
            || cupo.pico >= topes.diario
            || cupo.mes >= topes.mensual
        {
            return falla("sin_cupo", 503);
        }
        topes.diario -= cupo.pendientes;
        let nueva = || claves::nueva().map_err(|_| Error::BadEncoding);
        let (id, clave) = (nueva()?, nueva()?);
        let huellas = huellas_de(&self.configuracion, &id).ok_or(Error::BadEncoding)?;
        let alta = self
            .base
            .registrar(
                &Nueva {
                    id: &id,
                    correo: &registro.correo,
                    clave: &claves::huella(&clave),
                    confirmacion: &huellas.confirmar,
                    baja: &huellas.baja,
                },
                &registro.lista,
                &Limites {
                    buzon: &self.huella("correo", &buzon(&registro.correo))?,
                    por_correo: POR_CORREO,
                    topes,
                },
                hoy,
                self.ahora,
            )
            .await?;
        match alta {
            Alta::SinCupo => return falla("sin_cupo", 503),
            Alta::Retener => {}
            Alta::Enviar => {
                let solicitud = Solicitud {
                    id,
                    correo: registro.correo,
                };
                contexto.wait_until(async move {
                    let resultado = enviar_confirmacion(
                        &self.configuracion,
                        &self.base,
                        &solicitud,
                        self.ahora,
                    )
                    .await;
                    registros::confirmacion(resultado.ok());
                });
            }
        }
        Ok(Response::from_json(&json!({ "clave": clave }))?.with_status(202))
    }

    async fn cambiar(self, mut peticion: Request) -> Result<Response> {
        let Some(clave) = Self::clave(&peticion)? else {
            return falla("sin_acceso", 401);
        };
        let Some(cuerpo) = Self::cuerpo(&mut peticion).await? else {
            return falla("tamano", 413);
        };
        let huella = self.huella("cambios", &clave)?;
        let hallada = self
            .base
            .persona_que_cambia(&clave, &huella, self.ahora)
            .await?;
        let Some((persona, cuenta)) = hallada else {
            return falla("sin_acceso", 401);
        };
        if cuenta > CAMBIOS_POR_PERSONA {
            return falla("demasiadas", 429);
        }
        let hoy = dia_utc(self.ahora).ok_or(Error::BadEncoding)?;
        let Some(lista) = leer_lista(&cuerpo, hoy) else {
            return falla("invalido", 400);
        };
        self.base
            .cambiar_lista(&persona.id, &lista, self.ahora)
            .await?;
        Self::estado(&persona)
    }
}
