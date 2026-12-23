use std::cmp::Reverse;
use std::collections::{BTreeMap, HashSet};

use num_rational::BigRational;

use crate::calculo::{cobro_en, sumar, validar};
use crate::costo::{entero, proporcion};
use crate::{
    CobroCompartido, CostoReal, Decimal, Division, ErrorMotor, Fecha, Moneda, PagoPendiente, Parte,
    Reparto, Saldo, Suscripcion,
};

fn ids_de(division: &Division) -> Vec<&str> {
    match division {
        Division::PartesIguales { participantes } => {
            participantes.iter().map(String::as_str).collect()
        }
        Division::Porcentajes { partes } => partes
            .iter()
            .map(|parte| parte.participante_id.as_str())
            .collect(),
        Division::MontosFijos { montos, .. } => montos
            .iter()
            .map(|fijo| fijo.participante_id.as_str())
            .collect(),
    }
}

fn sin_repetidos<'a>(ids: impl Iterator<Item = &'a str>) -> Result<HashSet<&'a str>, ErrorMotor> {
    let mut vistos = HashSet::new();
    for id in ids {
        if !vistos.insert(id) {
            return Err(ErrorMotor::ParticipanteDuplicado {
                participante_id: id.to_owned(),
            });
        }
    }
    Ok(vistos)
}

pub(crate) fn validar_reparto(
    suscripcion: &Suscripcion,
    reparto: &Reparto,
) -> Result<(), ErrorMotor> {
    let conocidos = sin_repetidos(suscripcion.participantes.iter().map(|p| p.id.as_str()))?;
    let pagador = reparto.pagador.as_str();
    let ids = ids_de(&reparto.division);
    let incluidos = sin_repetidos(ids.iter().copied())?;
    if let Some(id) = ids
        .iter()
        .chain([&pagador])
        .find(|id| !conocidos.contains(*id))
    {
        return Err(ErrorMotor::ParticipanteDesconocido {
            participante_id: (*id).to_owned(),
        });
    }
    let con_montos_fijos = matches!(reparto.division, Division::MontosFijos { .. });
    match (con_montos_fijos, incluidos.contains(pagador)) {
        (true, true) => {
            return Err(ErrorMotor::PagadorConMontoFijo {
                participante_id: pagador.to_owned(),
            });
        }
        (false, false) => {
            return Err(ErrorMotor::PagadorSinParte {
                participante_id: pagador.to_owned(),
            });
        }
        _ => {}
    }
    let negativa = match &reparto.division {
        Division::PartesIguales { .. } => None,
        Division::Porcentajes { partes } => partes
            .iter()
            .find(|parte| parte.porcentaje.es_negativo())
            .map(|parte| &parte.participante_id),
        Division::MontosFijos { montos, .. } => montos
            .iter()
            .find(|fijo| fijo.monto < 0)
            .map(|fijo| &fijo.participante_id),
    };
    if let Some(id) = negativa {
        return Err(ErrorMotor::ParteInvalida {
            participante_id: id.clone(),
        });
    }
    if let Division::Porcentajes { partes } = &reparto.division {
        let suma = partes
            .iter()
            .fold(entero(0), |suma, parte| suma + proporcion(parte.porcentaje));
        if suma != entero(1) {
            return Err(ErrorMotor::PorcentajesNoSumanCien);
        }
    }
    Ok(())
}

pub fn registrar_reparto(
    suscripcion: &Suscripcion,
    reparto: Reparto,
) -> Result<Suscripcion, ErrorMotor> {
    validar(suscripcion)?;
    validar_reparto(suscripcion, &reparto)?;
    let mut nueva = suscripcion.clone();
    nueva.repartos.retain(|otro| otro.desde != reparto.desde);
    nueva.repartos.push(reparto);
    nueva.repartos.sort_by_key(|reparto| reparto.desde);
    Ok(nueva)
}

fn repartir(
    total: i64,
    proporciones: &[BigRational],
    moneda: Moneda,
) -> Result<Vec<i64>, ErrorMotor> {
    let desbordamiento = || ErrorMotor::Desbordamiento { moneda };
    let exactos: Vec<_> = proporciones
        .iter()
        .map(|proporcion| entero(total) * proporcion)
        .collect();
    let mut montos = exactos
        .iter()
        .map(|exacto| i64::try_from(exacto.to_integer()).map_err(|_| desbordamiento()))
        .collect::<Result<Vec<_>, _>>()?;
    let sobrantes =
        usize::try_from(total - montos.iter().sum::<i64>()).map_err(|_| desbordamiento())?;
    let mut orden: Vec<_> = exactos
        .iter()
        .map(BigRational::fract)
        .zip(&mut montos)
        .collect();
    orden.sort_by_key(|(resto, _)| Reverse(resto.clone()));
    for (_, monto) in orden.into_iter().take(sobrantes) {
        *monto += 1;
    }
    Ok(montos)
}

fn montos_por_participante(
    reparto: &Reparto,
    costo: &CostoReal,
) -> Result<Vec<(String, i64)>, ErrorMotor> {
    let proporciones: Vec<_> = match &reparto.division {
        Division::PartesIguales { participantes } => participantes
            .iter()
            .map(|_| BigRational::new(1.into(), participantes.len().into()))
            .collect(),
        Division::Porcentajes { partes } => partes
            .iter()
            .map(|parte| proporcion(parte.porcentaje))
            .collect(),
        Division::MontosFijos { moneda, montos } => {
            if *moneda != costo.moneda {
                return Err(ErrorMotor::MonedaDistinta {
                    esperada: *moneda,
                    recibida: costo.moneda,
                });
            }
            let resto = montos
                .iter()
                .try_fold(costo.total, |resto, fijo| {
                    resto.checked_sub(fijo.monto).filter(|resto| *resto >= 0)
                })
                .ok_or(ErrorMotor::MontosSuperanCobro)?;
            return Ok(std::iter::once((reparto.pagador.clone(), resto))
                .chain(
                    montos
                        .iter()
                        .map(|fijo| (fijo.participante_id.clone(), fijo.monto)),
                )
                .collect());
        }
    };
    let montos = repartir(costo.total, &proporciones, costo.moneda)?;
    Ok(ids_de(&reparto.division)
        .into_iter()
        .map(str::to_owned)
        .zip(montos)
        .collect())
}

pub fn dividir_cobro(
    suscripcion: &Suscripcion,
    fecha: Fecha,
    costo: &CostoReal,
) -> Result<Option<CobroCompartido>, ErrorMotor> {
    validar(suscripcion)?;
    cobro_en(suscripcion, fecha)?;
    if costo.total < 0 {
        return Err(ErrorMotor::MontoNegativo);
    }
    let Some(reparto) = suscripcion
        .repartos
        .iter()
        .filter(|reparto| reparto.desde <= fecha)
        .max_by_key(|reparto| reparto.desde)
    else {
        return Ok(None);
    };
    validar_reparto(suscripcion, reparto)?;
    let partes = montos_por_participante(reparto, costo)?
        .into_iter()
        .map(|(participante_id, monto)| Parte {
            pagado: if participante_id == reparto.pagador {
                monto
            } else {
                0
            },
            participante_id,
            monto,
        })
        .collect();
    Ok(Some(CobroCompartido {
        suscripcion_id: suscripcion.id.clone(),
        fecha,
        moneda: costo.moneda,
        total: costo.total,
        pagador: reparto.pagador.clone(),
        partes,
    }))
}

fn validar_compartido(cobro: &CobroCompartido) -> Result<(), ErrorMotor> {
    sin_repetidos(cobro.partes.iter().map(|p| p.participante_id.as_str()))?;
    let suma = cobro
        .partes
        .iter()
        .try_fold(0_i64, |suma, parte| suma.checked_add(parte.monto));
    let pagos_validos = cobro
        .partes
        .iter()
        .all(|parte| (0..=parte.monto).contains(&parte.pagado));
    let pagador_al_dia = cobro
        .partes
        .iter()
        .any(|parte| parte.participante_id == cobro.pagador && parte.pagado == parte.monto);
    if suma != Some(cobro.total) || !pagos_validos || !pagador_al_dia {
        return Err(ErrorMotor::CobroCompartidoInvalido {
            suscripcion_id: cobro.suscripcion_id.clone(),
            fecha: cobro.fecha,
        });
    }
    Ok(())
}

fn con_parte(
    cobro: &CobroCompartido,
    participante_id: &str,
    cambiar: impl FnOnce(&mut Parte) -> Result<(), ErrorMotor>,
) -> Result<CobroCompartido, ErrorMotor> {
    validar_compartido(cobro)?;
    let mut nuevo = cobro.clone();
    let parte = nuevo
        .partes
        .iter_mut()
        .find(|parte| parte.participante_id == participante_id)
        .ok_or_else(|| ErrorMotor::ParticipanteDesconocido {
            participante_id: participante_id.to_owned(),
        })?;
    cambiar(parte)?;
    Ok(nuevo)
}

pub fn registrar_pago(
    cobro: &CobroCompartido,
    participante_id: &str,
    monto: i64,
) -> Result<CobroCompartido, ErrorMotor> {
    con_parte(cobro, participante_id, |parte| {
        if monto <= 0 {
            return Err(ErrorMotor::PagoInvalido);
        }
        if monto > parte.monto - parte.pagado {
            return Err(ErrorMotor::PagoExcesivo {
                participante_id: participante_id.to_owned(),
            });
        }
        parte.pagado += monto;
        Ok(())
    })
}

pub fn marcar_pagado(
    cobro: &CobroCompartido,
    participante_id: &str,
) -> Result<CobroCompartido, ErrorMotor> {
    con_parte(cobro, participante_id, |parte| {
        parte.pagado = parte.monto;
        Ok(())
    })
}

pub fn pagos_pendientes(
    suscripcion: &Suscripcion,
    cobro: &CobroCompartido,
) -> Result<Vec<PagoPendiente>, ErrorMotor> {
    validar_compartido(cobro)?;
    if suscripcion.id != cobro.suscripcion_id {
        return Err(ErrorMotor::CobroCompartidoInvalido {
            suscripcion_id: cobro.suscripcion_id.clone(),
            fecha: cobro.fecha,
        });
    }
    let moneda = cobro.moneda;
    let escala = entero(10_i64.pow(moneda.decimales().into()));
    cobro
        .partes
        .iter()
        .filter(|parte| parte.pagado < parte.monto)
        .map(|parte| {
            let participante = suscripcion
                .participantes
                .iter()
                .find(|participante| participante.id == parte.participante_id)
                .ok_or_else(|| ErrorMotor::ParticipanteDesconocido {
                    participante_id: parte.participante_id.clone(),
                })?;
            let monto = parte.monto - parte.pagado;
            Ok(PagoPendiente {
                participante_id: participante.id.clone(),
                nombre: participante.nombre.clone(),
                servicio: suscripcion.nombre.clone(),
                fecha_cobro: cobro.fecha,
                moneda,
                monto,
                importe: Decimal::redondeado(&(entero(monto) / &escala), moneda.decimales())
                    .ok_or(ErrorMotor::Desbordamiento { moneda })?,
            })
        })
        .collect()
}

pub fn saldos(cobros: &[CobroCompartido]) -> Result<Vec<Saldo>, ErrorMotor> {
    let mut vistos = HashSet::new();
    let mut personas = BTreeMap::new();
    for cobro in cobros {
        validar_compartido(cobro)?;
        if !vistos.insert((&cobro.suscripcion_id, cobro.fecha)) {
            return Err(ErrorMotor::CobroDuplicado {
                suscripcion_id: cobro.suscripcion_id.clone(),
                fecha: cobro.fecha,
            });
        }
        let moneda = cobro.moneda;
        let mut agregar = |id: &String, le_deben, debe| {
            let saldo = personas
                .entry((id.clone(), moneda))
                .or_insert_with(|| Saldo {
                    participante_id: id.clone(),
                    moneda,
                    le_deben: 0,
                    debe: 0,
                    saldo: 0,
                });
            saldo.le_deben = sumar(saldo.le_deben, le_deben, moneda)?;
            saldo.debe = sumar(saldo.debe, debe, moneda)?;
            saldo.saldo = saldo.le_deben - saldo.debe;
            Ok(())
        };
        for parte in &cobro.partes {
            let pendiente = parte.monto - parte.pagado;
            agregar(&parte.participante_id, 0, pendiente)?;
            agregar(&cobro.pagador, pendiente, 0)?;
        }
    }
    Ok(personas.into_values().collect())
}
