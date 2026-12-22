use std::collections::HashSet;

use num_rational::BigRational;

use crate::{
    AntiguedadTasa, BaseCargo, Cargo, CargoCalculado, ClaseCargo, CostoReal, Decimal, ErrorMotor,
    Fecha, Inclusion, Moneda, SolicitudCosto, Tasa,
};

pub const MAX_DIAS_TASA_RECIENTE: u32 = 3;

struct CargoExacto<'a> {
    cargo: &'a Cargo,
    porcentaje: Decimal,
    proporcion: BigRational,
    incluido_en: Option<Inclusion>,
}

pub(crate) fn entero(valor: i64) -> BigRational {
    BigRational::from_integer(valor.into())
}

pub(crate) fn proporcion(porcentaje: Decimal) -> BigRational {
    porcentaje.fraccion() / entero(100)
}

pub(crate) fn redondear(valor: &BigRational, moneda: Moneda) -> Result<i64, ErrorMotor> {
    i64::try_from(valor.round().to_integer()).map_err(|_| ErrorMotor::Desbordamiento { moneda })
}

fn validar_porcentaje(porcentaje: Decimal, cargo_id: &str) -> Result<Decimal, ErrorMotor> {
    if porcentaje.es_negativo() {
        return Err(ErrorMotor::PorcentajeInvalido {
            cargo_id: cargo_id.to_owned(),
        });
    }
    Ok(porcentaje)
}

fn buscar_tasa(tasas: &[Tasa], moneda: Moneda) -> Result<Option<&Tasa>, ErrorMotor> {
    let mut encontradas = tasas.iter().filter(|tasa| tasa.moneda == moneda);
    let tasa = encontradas.next();
    if encontradas.next().is_some() {
        return Err(ErrorMotor::TasaDuplicada { moneda });
    }
    if moneda == Moneda::USD {
        return match tasa {
            Some(_) => Err(ErrorMotor::TasaInvalida { moneda }),
            None => Ok(None),
        };
    }
    match tasa {
        None => Err(ErrorMotor::TasaAusente { moneda }),
        Some(tasa) if tasa.por_dolar.es_cero() || tasa.por_dolar.es_negativo() => {
            Err(ErrorMotor::TasaInvalida { moneda })
        }
        Some(tasa) => Ok(Some(tasa)),
    }
}

fn por_dolar_sin_cargos(tasa: Option<&Tasa>) -> Result<BigRational, ErrorMotor> {
    let Some(tasa) = tasa else {
        return Ok(entero(1));
    };
    let mut factor = entero(1);
    for incluido in &tasa.cargos_incluidos {
        factor += proporcion(validar_porcentaje(incluido.porcentaje, &incluido.cargo_id)?);
    }
    Ok(tasa.por_dolar.fraccion() / factor)
}

fn tasas_del_par(
    tasas: &[Tasa],
    origen: Moneda,
    destino: Moneda,
) -> Result<(Option<&Tasa>, Option<&Tasa>), ErrorMotor> {
    if origen == destino {
        return Ok((None, None));
    }
    Ok((buscar_tasa(tasas, origen)?, buscar_tasa(tasas, destino)?))
}

pub(crate) fn tipo_de_cambio(
    tasas: &[Tasa],
    origen: Moneda,
    destino: Moneda,
) -> Result<BigRational, ErrorMotor> {
    let (tasa_origen, tasa_destino) = tasas_del_par(tasas, origen, destino)?;
    Ok(entero(10_i64.pow(destino.decimales().into()))
        / entero(10_i64.pow(origen.decimales().into()))
        * por_dolar_sin_cargos(tasa_destino)?
        / por_dolar_sin_cargos(tasa_origen)?)
}

pub(crate) fn validar_tasas(tasas: &[Tasa]) -> Result<(), ErrorMotor> {
    for tasa in tasas {
        por_dolar_sin_cargos(buscar_tasa(tasas, tasa.moneda)?)?;
    }
    Ok(())
}

fn entra_en_la_base(impuesto: &Cargo, cargo: &Cargo) -> bool {
    impuesto.clase == ClaseCargo::Impuesto
        && cargo.base == BaseCargo::PrecioConImpuestos
        && (cargo.clase == ClaseCargo::Comision || impuesto.base == BaseCargo::PrecioBase)
}

fn validar_cargos(
    solicitud: &SolicitudCosto,
    incluidos_en_tasa: &HashSet<&str>,
) -> Result<(), ErrorMotor> {
    let mut ids = HashSet::new();
    for cargo in &solicitud.cargos {
        if !ids.insert(cargo.id.as_str()) {
            return Err(ErrorMotor::CargoDuplicado {
                cargo_id: cargo.id.clone(),
            });
        }
    }
    let en_precio = solicitud
        .cargos_incluidos_en_precio
        .iter()
        .map(String::as_str);
    for id in en_precio.chain(incluidos_en_tasa.iter().copied()) {
        if !ids.contains(id) {
            return Err(ErrorMotor::CargoDesconocido {
                cargo_id: id.to_owned(),
            });
        }
    }
    Ok(())
}

fn cargos_exactos<'a>(
    solicitud: &'a SolicitudCosto,
    incluidos_en_tasa: &HashSet<&str>,
) -> Result<Vec<CargoExacto<'a>>, ErrorMotor> {
    validar_cargos(solicitud, incluidos_en_tasa)?;
    let en_precio = |cargo: &Cargo| solicitud.cargos_incluidos_en_precio.contains(&cargo.id);
    let mut exactos = Vec::with_capacity(solicitud.cargos.len());
    for cargo in &solicitud.cargos {
        let porcentaje = cargo
            .porcentaje
            .ok_or_else(|| ErrorMotor::PorcentajeAusente {
                cargo_id: cargo.id.clone(),
            })?;
        let incluido_en = if en_precio(cargo) {
            Some(Inclusion::Precio)
        } else if incluidos_en_tasa.contains(cargo.id.as_str()) {
            Some(Inclusion::Tasa)
        } else {
            None
        };
        exactos.push(CargoExacto {
            cargo,
            porcentaje: validar_porcentaje(porcentaje, &cargo.id)?,
            proporcion: proporcion(porcentaje),
            incluido_en,
        });
    }
    for etapa in [ClaseCargo::Impuesto, ClaseCargo::Comision] {
        let factores: Vec<_> = exactos
            .iter()
            .map(|actual| {
                exactos
                    .iter()
                    .filter(|otro| {
                        actual.cargo.clase == etapa && entra_en_la_base(otro.cargo, actual.cargo)
                    })
                    .fold(entero(1), |suma, otro| suma + &otro.proporcion)
            })
            .collect();
        for (exacto, factor) in exactos.iter_mut().zip(factores) {
            exacto.proporcion *= factor;
        }
    }
    for cargo in solicitud.cargos.iter().filter(|cargo| en_precio(cargo)) {
        if solicitud
            .cargos
            .iter()
            .any(|otro| entra_en_la_base(otro, cargo) && !en_precio(otro))
        {
            return Err(ErrorMotor::CargoIncluidoIncompatible {
                cargo_id: cargo.id.clone(),
            });
        }
    }
    Ok(exactos)
}

fn uno_mas_incluidos(
    cargos: &[CargoExacto<'_>],
    incluye: impl Fn(Inclusion) -> bool,
) -> BigRational {
    cargos
        .iter()
        .filter(|exacto| exacto.incluido_en.is_some_and(&incluye))
        .fold(entero(1), |suma, exacto| suma + &exacto.proporcion)
}

pub fn costo_real(solicitud: &SolicitudCosto) -> Result<CostoReal, ErrorMotor> {
    let (origen, destino) = (solicitud.moneda, solicitud.moneda_destino);
    if solicitud.precio < 0 {
        return Err(ErrorMotor::MontoNegativo);
    }
    let (_, tasa_destino) = tasas_del_par(&solicitud.tasas, origen, destino)?;
    let incluidos_en_tasa: HashSet<&str> = tasa_destino
        .iter()
        .flat_map(|tasa| &tasa.cargos_incluidos)
        .map(|incluido| incluido.cargo_id.as_str())
        .collect();
    let exactos = cargos_exactos(solicitud, &incluidos_en_tasa)?;

    let precio_base = entero(solicitud.precio) * tipo_de_cambio(&solicitud.tasas, origen, destino)?
        / uno_mas_incluidos(&exactos, |inclusion| inclusion == Inclusion::Precio);

    let mut precio_convertido = redondear(
        &(&precio_base * uno_mas_incluidos(&exactos, |_| true)),
        destino,
    )?;
    let mut cargos = Vec::with_capacity(exactos.len());
    for exacto in exactos {
        let mut monto = redondear(&(&precio_base * &exacto.proporcion), destino)?;
        if exacto.incluido_en.is_some() {
            monto = monto.min(precio_convertido);
            precio_convertido -= monto;
        }
        cargos.push(CargoCalculado {
            id: exacto.cargo.id.clone(),
            nombre: exacto.cargo.nombre.clone(),
            clase: exacto.cargo.clase,
            base: exacto.cargo.base,
            porcentaje: exacto.porcentaje,
            monto,
            incluido_en: exacto.incluido_en,
        });
    }
    let total = cargos
        .iter()
        .try_fold(precio_convertido, |total, cargo| {
            total.checked_add(cargo.monto)
        })
        .ok_or(ErrorMotor::Desbordamiento { moneda: destino })?;
    Ok(CostoReal {
        moneda: destino,
        precio_convertido,
        cargos,
        total,
    })
}

pub fn antiguedad_tasa(fecha: Fecha, hoy: Fecha) -> AntiguedadTasa {
    let dias = u32::try_from(fecha.dias_hasta(hoy).max(0)).unwrap_or(u32::MAX);
    AntiguedadTasa {
        dias,
        vieja: dias > MAX_DIAS_TASA_RECIENTE,
    }
}
