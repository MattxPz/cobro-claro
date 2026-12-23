use crate::calculo::{fechas_de_calendario, primera_fecha, ultimo_cobro_hasta, validar};
use crate::calendario::{calendario_habitual, dia_siguiente};
use crate::{Calendario, ErrorMotor, Estado, Fecha, Pausa, Suscripcion};

const FECHAS_DE_MUESTRA: usize = 2;

impl Pausa {
    pub(crate) fn contiene(self, fecha: Fecha) -> bool {
        self.desde <= fecha && self.hasta.is_none_or(|hasta| fecha < hasta)
    }
}

pub(crate) fn pausa_abierta(suscripcion: &Suscripcion) -> Option<Pausa> {
    suscripcion
        .pausas
        .last()
        .copied()
        .filter(|pausa| pausa.hasta.is_none())
}

pub(crate) fn validar_pausas(suscripcion: &Suscripcion) -> Result<(), ErrorMotor> {
    let pausas = &suscripcion.pausas;
    let con_sentido = pausas
        .iter()
        .all(|pausa| pausa.hasta.is_none_or(|hasta| pausa.desde < hasta));
    let en_orden = pausas
        .iter()
        .zip(pausas.iter().skip(1))
        .all(|(una, otra)| una.hasta.is_some_and(|hasta| hasta <= otra.desde));
    let activa_y_en_pausa =
        suscripcion.estado == Estado::Activa && pausa_abierta(suscripcion).is_some();
    if con_sentido && en_orden && !activa_y_en_pausa {
        Ok(())
    } else {
        Err(pausa_invalida(suscripcion))
    }
}

fn pausa_invalida(suscripcion: &Suscripcion) -> ErrorMotor {
    ErrorMotor::PausaInvalida {
        suscripcion_id: suscripcion.id.clone(),
    }
}

fn abrir_pausa(suscripcion: &mut Suscripcion, desde: Fecha) {
    match suscripcion.pausas.last_mut() {
        Some(ultima) if ultima.hasta.is_none_or(|hasta| hasta >= desde) => ultima.hasta = None,
        _ => suscripcion.pausas.push(Pausa { desde, hasta: None }),
    }
}

pub fn pausar(
    suscripcion: &Suscripcion,
    estado: Estado,
    hoy: Fecha,
) -> Result<Suscripcion, ErrorMotor> {
    validar(suscripcion)?;
    if estado == Estado::Activa {
        return Err(pausa_invalida(suscripcion));
    }
    let mut nueva = suscripcion.clone();
    nueva.estado = estado;
    if pausa_abierta(suscripcion).is_none() {
        let evita_el_cobro_de_hoy =
            suscripcion.empezo_como_prueba && primera_fecha(suscripcion)? == hoy;
        let desde = if evita_el_cobro_de_hoy {
            hoy
        } else {
            dia_siguiente(hoy)?
        };
        abrir_pausa(&mut nueva, desde);
    }
    validar(&nueva)?;
    Ok(nueva)
}

pub fn reconocer_pausa(
    suscripcion: &Suscripcion,
    divididos: &[Fecha],
    hoy: Fecha,
) -> Result<Suscripcion, ErrorMotor> {
    let mut nueva = suscripcion.clone();
    if suscripcion.estado == Estado::Activa || pausa_abierta(suscripcion).is_some() {
        return Ok(nueva);
    }
    let primer_reparto = suscripcion
        .repartos
        .iter()
        .map(|reparto| reparto.desde)
        .min();
    let desde = match (divididos.iter().max(), primer_reparto) {
        (Some(ultimo), _) => dia_siguiente(*ultimo)?,
        (None, Some(reparto)) => reparto,
        (None, None) => hoy.inicio_de_mes(),
    };
    abrir_pausa(&mut nueva, desde);
    Ok(nueva)
}

pub fn fechas_al_reanudar(suscripcion: &Suscripcion, hoy: Fecha) -> Result<Vec<Fecha>, ErrorMotor> {
    validar(suscripcion)?;
    let desde = pausa_abierta(suscripcion).map_or(hoy, |pausa| hoy.max(pausa.desde));
    Ok(fechas_de_calendario(suscripcion, desde)?
        .take(FECHAS_DE_MUESTRA)
        .collect())
}

pub fn reanudar(
    suscripcion: &Suscripcion,
    otro_dia: Option<Fecha>,
    hoy: Fecha,
) -> Result<Suscripcion, ErrorMotor> {
    validar(suscripcion)?;
    let pausa = pausa_abierta(suscripcion).ok_or_else(|| pausa_invalida(suscripcion))?;
    let mut nueva = suscripcion.clone();
    nueva.estado = Estado::Activa;
    if let Some(fecha) = otro_dia {
        let ultimo = ultimo_cobro_hasta(suscripcion, Fecha::maxima())?;
        if ultimo.is_some_and(|ultimo| fecha <= ultimo.fecha) {
            return Err(ErrorMotor::ReanudacionInvalida { fecha });
        }
        if fechas_de_calendario(suscripcion, fecha)?.next() != Some(fecha) {
            let (_, ciclo) = calendario_habitual(suscripcion);
            nueva
                .calendarios
                .retain(|calendario| calendario.desde < fecha);
            nueva.calendarios.push(Calendario {
                desde: fecha,
                ancla: fecha,
                ciclo,
            });
            if let Some(primero) = nueva.precios.first_mut() {
                primero.desde = primero.desde.min(fecha);
            }
        }
    }
    let hasta = otro_dia.unwrap_or(hoy);
    nueva.pausas.pop();
    if hasta > pausa.desde {
        nueva.pausas.push(Pausa {
            desde: pausa.desde,
            hasta: Some(hasta),
        });
    }
    validar(&nueva)?;
    Ok(nueva)
}

pub(crate) fn recortar_pausas(pausas: &mut Vec<Pausa>, antes: Fecha, despues: Fecha) {
    for pausa in pausas.iter_mut().filter(|pausa| pausa.contiene(despues)) {
        if antes < pausa.desde {
            pausa.desde = despues.sumar_dias(1).unwrap_or(despues);
        } else if pausa.hasta.is_some() {
            pausa.hasta = Some(despues);
        }
    }
    pausas.retain(|pausa| pausa.hasta.is_none_or(|hasta| pausa.desde < hasta));
}
