use crate::calculo::{
    fechas_de_calendario, fechas_de_ciclo, fechas_desde, meses_de, ultimo_cobro_hasta, validar,
};
use crate::pausas::recortar_pausas;
use crate::{
    AjusteDeCobro, Calendario, Ciclo, Cobro, ErrorMotor, Fecha, OpcionDeAjuste, Suscripcion,
};

const FECHAS_DE_MUESTRA: usize = 2;
const MESES_DEL_ANIO: i64 = 12;
const CADA_30_DIAS: Ciclo = Ciclo::CadaNDias { dias: 30 };

pub(crate) fn dia_siguiente(fecha: Fecha) -> Result<Fecha, ErrorMotor> {
    fecha.sumar_dias(1).ok_or(ErrorMotor::FechaFueraDeRango)
}

pub fn ultimo_cobro(suscripcion: &Suscripcion, hoy: Fecha) -> Result<Option<Cobro>, ErrorMotor> {
    validar(suscripcion)?;
    ultimo_cobro_hasta(suscripcion, hoy)
}

pub fn siguientes_fechas(
    desde: Fecha,
    ciclo: Ciclo,
    cantidad: usize,
) -> Result<Vec<Fecha>, ErrorMotor> {
    Ok(fechas_de_ciclo(desde, ciclo, dia_siguiente(desde)?)?
        .take(cantidad)
        .collect())
}

pub fn deducir_ciclos(desde: Fecha, siguiente: Fecha) -> Result<Vec<Ciclo>, ErrorMotor> {
    let dias = u32::try_from(desde.dias_hasta(siguiente))
        .ok()
        .filter(|dias| *dias > 0)
        .ok_or(ErrorMotor::RangoInvalido)?;
    let meses = desde.meses_de_calendario_hasta(siguiente);
    let por_meses = (meses > 0 && desde.sumar_meses(meses) == Some(siguiente))
        .then(|| u32::try_from(meses).ok())
        .flatten()
        .map(|meses| match meses {
            1 => Ciclo::Mensual,
            12 => Ciclo::Anual,
            _ => Ciclo::CadaNMeses { meses },
        });
    let por_dias = match dias {
        7 => Ciclo::Semanal,
        _ => Ciclo::CadaNDias { dias },
    };
    Ok(match por_meses {
        Some(ciclo) if matches!(dias, 28 | 30) => vec![ciclo, por_dias],
        Some(ciclo) => vec![ciclo],
        None => vec![por_dias],
    })
}

pub(crate) fn calendario_habitual(suscripcion: &Suscripcion) -> (Fecha, Ciclo) {
    suscripcion.calendarios.last().map_or(
        (suscripcion.primer_cobro, suscripcion.ciclo),
        |calendario| (calendario.ancla, calendario.ciclo),
    )
}

fn ancla_con_el_dia_habitual(suscripcion: &Suscripcion, ultimo: Fecha, ciclo: Ciclo) -> Fecha {
    let (ancla, habitual) = calendario_habitual(suscripcion);
    let (Some(_), Some(meses)) = (meses_de(habitual), meses_de(ciclo)) else {
        return ultimo;
    };
    let recortado = ancla.dia() > ultimo.dia()
        && ancla.sumar_meses(ancla.meses_de_calendario_hasta(ultimo)) == Some(ultimo);
    if !recortado {
        return ultimo;
    }
    (1..=MESES_DEL_ANIO)
        .find_map(|vuelta| {
            ultimo
                .sumar_meses(-meses.checked_mul(vuelta)?)?
                .con_dia(ancla.dia())
        })
        .unwrap_or(ultimo)
}

pub fn siguientes_con_ciclo(
    suscripcion: &Suscripcion,
    ciclo: Ciclo,
    hoy: Fecha,
    cantidad: usize,
) -> Result<Vec<Fecha>, ErrorMotor> {
    validar(suscripcion)?;
    let (_, habitual) = calendario_habitual(suscripcion);
    let nueva = if habitual == ciclo {
        suscripcion.clone()
    } else {
        cambiar_ritmo(suscripcion, ciclo, hoy)?
    };
    let desde = match ultimo_cobro_hasta(suscripcion, hoy)? {
        Some(ultimo) => dia_siguiente(ultimo.fecha)?,
        None => dia_siguiente(suscripcion.primer_cobro)?,
    };
    Ok(fechas_de_calendario(&nueva, desde)?
        .take(cantidad)
        .collect())
}

pub fn cambiar_ritmo(
    suscripcion: &Suscripcion,
    ciclo: Ciclo,
    hoy: Fecha,
) -> Result<Suscripcion, ErrorMotor> {
    validar(suscripcion)?;
    let mut nueva = suscripcion.clone();
    if let Some(ultimo) = ultimo_cobro_hasta(suscripcion, hoy)? {
        nueva
            .calendarios
            .retain(|calendario| calendario.desde <= ultimo.fecha);
        nueva.calendarios.push(Calendario {
            desde: dia_siguiente(ultimo.fecha)?,
            ancla: ancla_con_el_dia_habitual(suscripcion, ultimo.fecha, ciclo),
            ciclo,
        });
    } else {
        nueva.calendarios.clear();
        nueva.ciclo = ciclo;
    }
    validar(&nueva)?;
    Ok(nueva)
}

fn cobro_esperado(suscripcion: &Suscripcion, real: Fecha, hoy: Fecha) -> Result<Fecha, ErrorMotor> {
    if real > hoy {
        return Err(ErrorMotor::CobroFuturo { fecha: real });
    }
    let anterior = ultimo_cobro_hasta(suscripcion, real)?.map(|cobro| cobro.fecha);
    if anterior == Some(real) {
        return Err(ErrorMotor::CobroSinCambio { fecha: real });
    }
    let posterior = fechas_desde(suscripcion, real)?.next();
    let esperado = match (anterior, posterior) {
        (Some(antes), Some(despues)) if antes.dias_hasta(real) > real.dias_hasta(despues) => {
            despues
        }
        (Some(antes), _) => antes,
        (None, Some(despues)) => despues,
        (None, None) => return Err(ErrorMotor::FechaFueraDeRango),
    };
    let ultimo = ultimo_cobro_hasta(suscripcion, hoy)?;
    if ultimo.is_some_and(|ultimo| esperado < ultimo.fecha) {
        return Err(ErrorMotor::CobroNoReciente { fecha: real });
    }
    Ok(esperado)
}

pub fn opciones_de_ajuste(
    suscripcion: &Suscripcion,
    real: Fecha,
    hoy: Fecha,
) -> Result<AjusteDeCobro, ErrorMotor> {
    validar(suscripcion)?;
    let esperado = cobro_esperado(suscripcion, real, hoy)?;
    let (ancla, habitual) = calendario_habitual(suscripcion);
    let siempre = OpcionDeAjuste {
        siguientes: fechas_de_ciclo(ancla, habitual, dia_siguiente(esperado.max(real))?)?
            .take(FECHAS_DE_MUESTRA)
            .collect(),
        ciclo: habitual,
        como_siempre: true,
    };
    let desde_el_real = |ciclo| {
        Ok(OpcionDeAjuste {
            siguientes: siguientes_fechas(real, ciclo, FECHAS_DE_MUESTRA)?,
            ciclo,
            como_siempre: false,
        })
    };
    let vispera = esperado
        .sumar_dias(-1)
        .ok_or(ErrorMotor::FechaFueraDeRango)?;
    let a_los_30_dias = ultimo_cobro_hasta(suscripcion, vispera)?
        .is_some_and(|previo| previo.fecha.dias_hasta(real) == 30);
    let opciones = match habitual {
        Ciclo::Mensual if a_los_30_dias => vec![
            desde_el_real(CADA_30_DIAS)?,
            siempre,
            desde_el_real(Ciclo::Mensual)?,
        ],
        Ciclo::Mensual => vec![
            siempre,
            desde_el_real(Ciclo::Mensual)?,
            desde_el_real(CADA_30_DIAS)?,
        ],
        CADA_30_DIAS => vec![
            desde_el_real(CADA_30_DIAS)?,
            siempre,
            desde_el_real(Ciclo::Mensual)?,
        ],
        otro => vec![siempre, desde_el_real(otro)?],
    };
    Ok(AjusteDeCobro { esperado, opciones })
}

pub fn mover_cobro(
    suscripcion: &Suscripcion,
    real: Fecha,
    hoy: Fecha,
    eleccion: &OpcionDeAjuste,
) -> Result<Suscripcion, ErrorMotor> {
    let AjusteDeCobro { esperado, opciones } = opciones_de_ajuste(suscripcion, real, hoy)?;
    if !opciones.contains(eleccion) {
        return Err(ErrorMotor::AjusteInvalido);
    }
    let (ancla, habitual) = calendario_habitual(suscripcion);
    let desde = esperado.min(real);
    let mut nueva = suscripcion.clone();
    nueva
        .calendarios
        .retain(|calendario| calendario.desde < desde);
    nueva.calendarios.push(Calendario {
        desde,
        ancla: real,
        ciclo: eleccion.ciclo,
    });
    if eleccion.como_siempre {
        nueva.calendarios.push(Calendario {
            desde: dia_siguiente(esperado.max(real))?,
            ancla,
            ciclo: habitual,
        });
    }
    if let Some(primero) = nueva.precios.first_mut() {
        primero.desde = primero.desde.min(real);
    }
    recortar_pausas(&mut nueva.pausas, esperado, real);
    nueva
        .tasas_de_cobros
        .retain(|guardadas| guardadas.fecha != real);
    for guardadas in &mut nueva.tasas_de_cobros {
        if guardadas.fecha == esperado {
            guardadas.fecha = real;
        }
    }
    nueva
        .tasas_de_cobros
        .sort_by_key(|guardadas| guardadas.fecha);
    validar(&nueva)?;
    Ok(nueva)
}
