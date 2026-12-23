use serde::Serialize;
use worker::{Error, Result};

use crate::base::{Base, Envio, Solicitud};
use crate::claves;
use crate::configuracion::Configuracion;
use crate::horario::{dia_si_es_de_manana, dia_utc, leer_fecha};
use crate::mensajes::{Mensaje, de_aviso, de_confirmacion};
use crate::proveedor::{Resultado, enviar};

const POR_LOTE: i64 = 50;
const CONFIRMACIONES_POR_VEZ: i64 = 3;
const MARGEN: i64 = 2 * 60 * 1000;

#[derive(Serialize)]
struct Manana {
    zona: String,
    dia: String,
}

#[derive(Default, Serialize)]
pub struct Resumen {
    pub enviados: usize,
    pub fallidos: usize,
    pub por_reintentar: usize,
    pub sin_cupo: bool,
    pub sin_permiso: bool,
}

pub struct Enlaces {
    pub confirmar: String,
    pub baja: String,
}

pub struct Huellas {
    pub confirmar: String,
    pub baja: String,
}

fn claves_de(configuracion: &Configuracion, id: &str) -> Option<(String, String)> {
    Some((
        claves::derivar(&configuracion.secreto, "confirmar", id)?,
        claves::derivar(&configuracion.secreto, "baja", id)?,
    ))
}

pub fn huellas_de(configuracion: &Configuracion, id: &str) -> Option<Huellas> {
    let (confirmar, baja) = claves_de(configuracion, id)?;
    Some(Huellas {
        confirmar: claves::huella(&confirmar),
        baja: claves::huella(&baja),
    })
}

fn enlaces_de(configuracion: &Configuracion, id: &str) -> Option<Enlaces> {
    let (confirmar, baja) = claves_de(configuracion, id)?;
    let direccion = &configuracion.direccion;
    Some(Enlaces {
        confirmar: format!("{direccion}/confirmar?clave={confirmar}"),
        baja: format!("{direccion}/baja?clave={baja}"),
    })
}

pub async fn enviar_confirmacion(
    configuracion: &Configuracion,
    base: &Base,
    solicitud: &Solicitud,
    ahora: i64,
) -> Result<Resultado> {
    let enlaces = enlaces_de(configuracion, &solicitud.id).ok_or(Error::BadEncoding)?;
    let mensaje = de_confirmacion(
        &configuracion.remitente,
        &solicitud.correo,
        &enlaces.confirmar,
        &enlaces.baja,
    );
    let llave = format!("confirmar/{}", solicitud.id);
    let resultado = enviar(configuracion, "/emails", &llave, &mensaje).await?;
    match resultado {
        Resultado::Enviado => {
            base.anotar_confirmacion(&solicitud.id, true).await?;
        }
        Resultado::Invalido => {
            base.anotar_confirmacion(&solicitud.id, false).await?;
        }
        Resultado::SinCuota => {
            if let Some(hoy) = dia_utc(ahora) {
                base.agotar(hoy, configuracion.limite_diario).await?;
            }
        }
        Resultado::Dudoso | Resultado::Ocupado | Resultado::SinPermiso => {}
    }
    Ok(resultado)
}

fn redactar(configuracion: &Configuracion, envio: &Envio) -> Option<Mensaje> {
    let servicios: Vec<String> = serde_json::from_str(&envio.servicios).ok()?;
    let enlaces = enlaces_de(configuracion, &envio.persona_id)?;
    de_aviso(
        &configuracion.remitente,
        &envio.correo,
        leer_fecha(&envio.dia)?,
        &servicios,
        &enlaces.baja,
    )
}

struct Tarea<'a> {
    configuracion: &'a Configuracion,
    base: &'a Base,
    ahora: i64,
    resumen: Resumen,
}

impl Tarea<'_> {
    async fn enviar_lote(&mut self, lote: String, envios: Vec<Envio>) -> Result<bool> {
        let base = self.base;
        let hoy = dia_utc(self.ahora).ok_or(Error::BadEncoding)?;
        let mut pendientes = vec![(lote, envios)];
        while let Some((lote, mut envios)) = pendientes.pop() {
            let mensajes: Vec<Mensaje> = envios
                .iter()
                .filter_map(|envio| redactar(self.configuracion, envio))
                .collect();
            if mensajes.is_empty() {
                base.cerrar_lote(&lote, false).await?;
                continue;
            }
            let llave = format!("avisos/{lote}");
            let resultado = enviar(self.configuracion, "/emails/batch", &llave, &mensajes).await?;
            let cantidad = i64::try_from(mensajes.len()).unwrap_or(i64::MAX);
            match resultado {
                Resultado::Enviado => {
                    self.resumen.enviados += base.cerrar_lote(&lote, true).await?;
                }
                Resultado::Dudoso => self.resumen.por_reintentar += envios.len(),
                Resultado::Ocupado | Resultado::SinPermiso => {
                    base.soltar_lote(&lote).await?;
                    base.liberar(hoy, cantidad).await?;
                    self.resumen.por_reintentar += envios.len();
                    self.resumen.sin_permiso |= resultado == Resultado::SinPermiso;
                    return Ok(false);
                }
                Resultado::SinCuota => {
                    base.soltar_lote(&lote).await?;
                    base.agotar(hoy, self.configuracion.limite_diario).await?;
                    self.resumen.sin_cupo = true;
                    return Ok(false);
                }
                Resultado::Invalido if envios.len() == 1 => {
                    self.resumen.fallidos += base.cerrar_lote(&lote, false).await?;
                    base.liberar(hoy, 1).await?;
                }
                Resultado::Invalido => {
                    let otra = envios.split_off(envios.len() / 2);
                    for mitad in [envios, otra] {
                        let nuevo = claves::nueva().map_err(|_| Error::BadEncoding)?;
                        let personas: Vec<&str> = mitad
                            .iter()
                            .map(|envio| envio.persona_id.as_str())
                            .collect();
                        base.separar_lote(&lote, &nuevo, &personas).await?;
                        pendientes.push((nuevo, mitad));
                    }
                }
            }
        }
        Ok(true)
    }

    async fn enviar_avisos(&mut self, zonas: Vec<String>) -> Result<()> {
        let mananas: Vec<Manana> = zonas
            .into_iter()
            .filter_map(|zona| {
                let dia = dia_si_es_de_manana(self.ahora, &zona)?.to_string();
                Some(Manana { zona, dia })
            })
            .collect();
        if mananas.is_empty() {
            return Ok(());
        }
        let mananas = serde_json::to_string(&mananas)?;
        let sin_terminar = self.base.preparar_envios(&mananas).await?;
        if let Some(lote) = sin_terminar.into_iter().next() {
            let envios = self.base.leer_lote(&lote).await?;
            if !self.enviar_lote(lote, envios).await? {
                return Ok(());
            }
        }
        let hoy = dia_utc(self.ahora).ok_or(Error::BadEncoding)?;
        let lote = claves::nueva().map_err(|_| Error::BadEncoding)?;
        let topes = self.configuracion.topes();
        let envios = self
            .base
            .formar_lote(&lote, &mananas, hoy, POR_LOTE, &topes)
            .await?;
        if !envios.is_empty() {
            self.enviar_lote(lote, envios).await?;
        }
        Ok(())
    }

    async fn reintentar_confirmaciones(&mut self, solicitudes: Vec<Solicitud>) -> Result<()> {
        for solicitud in solicitudes {
            let resultado =
                enviar_confirmacion(self.configuracion, self.base, &solicitud, self.ahora).await?;
            match resultado {
                Resultado::Enviado => self.resumen.enviados += 1,
                Resultado::Invalido => self.resumen.fallidos += 1,
                _ => {
                    self.resumen.por_reintentar += 1;
                    return Ok(());
                }
            }
        }
        Ok(())
    }
}

pub async fn ejecutar(configuracion: &Configuracion, base: &Base, ahora: i64) -> Result<Resumen> {
    let hoy = dia_utc(ahora).ok_or(Error::BadEncoding)?;
    let inicio = base
        .iniciar(ahora, hoy, MARGEN, CONFIRMACIONES_POR_VEZ)
        .await?;
    let mut tarea = Tarea {
        configuracion,
        base,
        ahora,
        resumen: Resumen::default(),
    };
    tarea.enviar_avisos(inicio.zonas).await?;
    tarea
        .reintentar_confirmaciones(inicio.confirmaciones)
        .await?;
    Ok(tarea.resumen)
}
