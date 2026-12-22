use std::collections::{BTreeMap, BTreeSet, HashSet};

use crate::{
    Aviso, Ciclo, Cobro, ErrorMotor, Estado, Fecha, Moneda, PruebaPorTerminar, Suscripcion,
    TotalMoneda,
};

pub const MAX_DIAS_ANTICIPACION: u32 = 365;

const DIAS_POR_MES_NUMERADOR: i128 = 146_097;
const DIAS_POR_MES_DENOMINADOR: i128 = 4_800;

#[derive(Clone, Copy)]
enum Paso {
    Dias(i64),
    Meses(i64),
}

fn paso(suscripcion: &Suscripcion) -> Result<Paso, ErrorMotor> {
    let paso = match suscripcion.ciclo {
        Ciclo::Semanal => Paso::Dias(7),
        Ciclo::Mensual => Paso::Meses(1),
        Ciclo::Anual => Paso::Meses(12),
        Ciclo::CadaNDias { dias } => Paso::Dias(dias.into()),
        Ciclo::CadaNMeses { meses } => Paso::Meses(meses.into()),
    };
    match paso {
        Paso::Dias(0) | Paso::Meses(0) => Err(ErrorMotor::CicloInvalido {
            suscripcion_id: suscripcion.id.clone(),
        }),
        _ => Ok(paso),
    }
}

fn validar(suscripcion: &Suscripcion) -> Result<(), ErrorMotor> {
    paso(suscripcion)?;
    if suscripcion.precio < 0 {
        return Err(ErrorMotor::PrecioNegativo {
            suscripcion_id: suscripcion.id.clone(),
        });
    }
    Ok(())
}

fn validar_lista(suscripciones: &[Suscripcion]) -> Result<(), ErrorMotor> {
    let mut ids = HashSet::new();
    for suscripcion in suscripciones {
        validar(suscripcion)?;
        if !ids.insert(suscripcion.id.as_str()) {
            return Err(ErrorMotor::IdDuplicado {
                suscripcion_id: suscripcion.id.clone(),
            });
        }
    }
    Ok(())
}

fn activas(suscripciones: &[Suscripcion]) -> impl Iterator<Item = &Suscripcion> {
    suscripciones
        .iter()
        .filter(|suscripcion| suscripcion.estado == Estado::Activa)
}

fn fecha_numero(primera: Fecha, paso: Paso, numero: i64) -> Option<Fecha> {
    match paso {
        Paso::Dias(dias) => primera.sumar_dias(dias.checked_mul(numero)?),
        Paso::Meses(meses) => primera.sumar_meses(meses.checked_mul(numero)?),
    }
}

fn fechas_desde(
    suscripcion: &Suscripcion,
    desde: Fecha,
) -> Result<impl Iterator<Item = (i64, Fecha)>, ErrorMotor> {
    let paso = paso(suscripcion)?;
    let primera = suscripcion.primer_cobro;
    let inicial = match paso {
        Paso::Dias(dias) => {
            let distancia = primera.dias_hasta(desde).max(0);
            distancia / dias + i64::from(distancia % dias != 0)
        }
        Paso::Meses(meses) => primera.meses_de_calendario_hasta(desde).max(0) / meses,
    };
    Ok((inicial..)
        .map_while(move |numero| fecha_numero(primera, paso, numero).map(|fecha| (numero, fecha)))
        .skip_while(move |(_, fecha)| *fecha < desde))
}

fn cobro(suscripcion: &Suscripcion, numero: i64, fecha: Fecha) -> Cobro {
    Cobro {
        suscripcion_id: suscripcion.id.clone(),
        fecha,
        monto: suscripcion.precio,
        moneda: suscripcion.moneda,
        fin_de_prueba: numero == 0 && suscripcion.empezo_como_prueba,
    }
}

fn cobros_de(
    suscripcion: &Suscripcion,
    desde: Fecha,
    hasta: Fecha,
) -> Result<impl Iterator<Item = Cobro>, ErrorMotor> {
    Ok(fechas_desde(suscripcion, desde)?
        .take_while(move |(_, fecha)| *fecha <= hasta)
        .map(|(numero, fecha)| cobro(suscripcion, numero, fecha)))
}

pub fn proximo_cobro(suscripcion: &Suscripcion, desde: Fecha) -> Result<Option<Cobro>, ErrorMotor> {
    validar(suscripcion)?;
    if suscripcion.estado != Estado::Activa {
        return Ok(None);
    }
    fechas_desde(suscripcion, desde)?
        .next()
        .map(|(numero, fecha)| Some(cobro(suscripcion, numero, fecha)))
        .ok_or(ErrorMotor::FechaFueraDeRango)
}

pub fn cobros_entre(
    suscripciones: &[Suscripcion],
    desde: Fecha,
    hasta: Fecha,
) -> Result<Vec<Cobro>, ErrorMotor> {
    validar_lista(suscripciones)?;
    if desde > hasta {
        return Err(ErrorMotor::RangoInvalido);
    }
    let mut cobros = Vec::new();
    for suscripcion in activas(suscripciones) {
        cobros.extend(cobros_de(suscripcion, desde, hasta)?);
    }
    cobros.sort_by(|a, b| (a.fecha, &a.suscripcion_id).cmp(&(b.fecha, &b.suscripcion_id)));
    Ok(cobros)
}

pub fn pruebas_por_terminar(
    suscripciones: &[Suscripcion],
    hoy: Fecha,
    dias: u32,
) -> Result<Vec<PruebaPorTerminar>, ErrorMotor> {
    validar_lista(suscripciones)?;
    let mut pruebas: Vec<_> = activas(suscripciones)
        .filter(|suscripcion| suscripcion.empezo_como_prueba)
        .filter_map(|suscripcion| {
            let restantes = u32::try_from(hoy.dias_hasta(suscripcion.primer_cobro)).ok()?;
            (restantes <= dias).then(|| PruebaPorTerminar {
                suscripcion_id: suscripcion.id.clone(),
                fecha_fin: suscripcion.primer_cobro,
                dias_restantes: restantes,
                monto: suscripcion.precio,
                moneda: suscripcion.moneda,
            })
        })
        .collect();
    pruebas.sort_by(|a, b| (a.fecha_fin, &a.suscripcion_id).cmp(&(b.fecha_fin, &b.suscripcion_id)));
    Ok(pruebas)
}

pub fn avisos_pendientes(
    suscripciones: &[Suscripcion],
    hoy: Fecha,
    dias_anticipacion: &[u32],
) -> Result<Vec<Aviso>, ErrorMotor> {
    validar_lista(suscripciones)?;
    if let Some(&dias) = dias_anticipacion
        .iter()
        .find(|&&dias| dias > MAX_DIAS_ANTICIPACION)
    {
        return Err(ErrorMotor::AnticipacionInvalida { dias });
    }
    let anticipaciones: BTreeSet<u32> = dias_anticipacion.iter().copied().collect();
    let Some(&mayor) = anticipaciones.last() else {
        return Ok(Vec::new());
    };
    let hasta = hoy.sumar_dias(mayor.into()).unwrap_or_else(Fecha::maxima);
    let mut avisos = Vec::new();
    for cobro in cobros_entre(suscripciones, hoy, hasta)? {
        let restantes = u32::try_from(hoy.dias_hasta(cobro.fecha))
            .map_err(|_| ErrorMotor::FechaFueraDeRango)?;
        for &anticipacion in anticipaciones.range(restantes..).rev() {
            let fecha_aviso = cobro
                .fecha
                .sumar_dias(-i64::from(anticipacion))
                .ok_or(ErrorMotor::FechaFueraDeRango)?;
            avisos.push(Aviso {
                id: format!("{}|{}|{anticipacion}", cobro.suscripcion_id, cobro.fecha),
                suscripcion_id: cobro.suscripcion_id.clone(),
                fecha_cobro: cobro.fecha,
                fecha_aviso,
                dias_anticipacion: anticipacion,
                dias_restantes: restantes,
                monto: cobro.monto,
                moneda: cobro.moneda,
                fin_de_prueba: cobro.fin_de_prueba,
            });
        }
    }
    Ok(avisos)
}

fn equivalente_mensual(suscripcion: &Suscripcion) -> Result<i64, ErrorMotor> {
    let precio = i128::from(suscripcion.precio);
    let (numerador, denominador) = match paso(suscripcion)? {
        Paso::Meses(meses) => (precio, i128::from(meses)),
        Paso::Dias(dias) => (
            precio * DIAS_POR_MES_NUMERADOR,
            i128::from(dias) * DIAS_POR_MES_DENOMINADOR,
        ),
    };
    i64::try_from((numerador * 2 + denominador) / (denominador * 2)).map_err(|_| {
        ErrorMotor::Desbordamiento {
            moneda: suscripcion.moneda,
        }
    })
}

fn sumar(total: i64, monto: i64, moneda: Moneda) -> Result<i64, ErrorMotor> {
    total
        .checked_add(monto)
        .ok_or(ErrorMotor::Desbordamiento { moneda })
}

pub fn totales_del_mes(
    suscripciones: &[Suscripcion],
    anio: i16,
    mes: i8,
) -> Result<Vec<TotalMoneda>, ErrorMotor> {
    validar_lista(suscripciones)?;
    let inicio = Fecha::nueva(anio, mes, 1).map_err(|_| ErrorMotor::MesInvalido { anio, mes })?;
    let fin = inicio.fin_de_mes();
    let mut totales = BTreeMap::new();
    for suscripcion in activas(suscripciones).filter(|s| s.primer_cobro <= fin) {
        let moneda = suscripcion.moneda;
        let total = totales.entry(moneda).or_insert(TotalMoneda {
            moneda,
            cobrado: 0,
            prorrateado: 0,
        });
        for cobro in cobros_de(suscripcion, inicio, fin)? {
            total.cobrado = sumar(total.cobrado, cobro.monto, moneda)?;
        }
        total.prorrateado = sumar(total.prorrateado, equivalente_mensual(suscripcion)?, moneda)?;
    }
    Ok(totales.into_values().collect())
}
