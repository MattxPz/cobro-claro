use std::collections::{BTreeMap, BTreeSet, HashSet};

use crate::pausas::{pausa_abierta, validar_pausas};
use crate::{
    Aviso, Calendario, Ciclo, Cobro, ErrorMotor, Estado, Fecha, Moneda, PrecioVigente,
    PruebaPorTerminar, Suscripcion, TotalMoneda,
};

pub const MAX_DIAS_ANTICIPACION: u32 = 365;

const DIAS_POR_MES_NUMERADOR: i128 = 146_097;
const DIAS_POR_MES_DENOMINADOR: i128 = 4_800;

#[derive(Clone, Copy)]
enum Paso {
    Dias(i64),
    Meses(i64),
}

fn paso(ciclo: Ciclo, suscripcion_id: &str) -> Result<Paso, ErrorMotor> {
    let paso = match ciclo {
        Ciclo::Semanal => Paso::Dias(7),
        Ciclo::Mensual => Paso::Meses(1),
        Ciclo::Anual => Paso::Meses(12),
        Ciclo::CadaNDias { dias } => Paso::Dias(dias.into()),
        Ciclo::CadaNMeses { meses } => Paso::Meses(meses.into()),
    };
    match paso {
        Paso::Dias(0) | Paso::Meses(0) => Err(ErrorMotor::CicloInvalido {
            suscripcion_id: suscripcion_id.to_owned(),
        }),
        _ => Ok(paso),
    }
}

pub(crate) fn meses_de(ciclo: Ciclo) -> Option<i64> {
    match paso(ciclo, "") {
        Ok(Paso::Meses(meses)) => Some(meses),
        _ => None,
    }
}

pub(crate) fn paso_en_dias(ciclo: Ciclo) -> i64 {
    match paso(ciclo, "") {
        Ok(Paso::Dias(dias)) => dias,
        _ => 0,
    }
}

#[derive(Clone, Copy)]
struct Tramo {
    desde: Fecha,
    hasta: Option<Fecha>,
    ancla: Fecha,
    paso: Paso,
}

impl Tramo {
    fn contiene(self, fecha: Fecha) -> bool {
        self.desde <= fecha && self.hasta.is_none_or(|hasta| fecha < hasta)
    }

    fn fechas(self, desde: Fecha) -> impl Iterator<Item = Fecha> {
        let desde = desde.max(self.desde);
        let inicial = match self.paso {
            Paso::Dias(dias) => {
                let distancia = self.ancla.dias_hasta(desde).max(0);
                distancia / dias + i64::from(distancia % dias != 0)
            }
            Paso::Meses(meses) => self.ancla.meses_de_calendario_hasta(desde).max(0) / meses,
        };
        (inicial..)
            .map_while(move |numero| fecha_numero(self.ancla, self.paso, numero))
            .skip_while(move |fecha| *fecha < desde)
            .take_while(move |fecha| self.contiene(*fecha))
    }

    fn ultima_hasta(self, hasta: Fecha) -> Option<Fecha> {
        let limite = match self.hasta {
            Some(fin) if fin <= hasta => fin.sumar_dias(-1)?,
            _ => hasta,
        };
        if limite < self.ancla {
            return None;
        }
        let mayor = match self.paso {
            Paso::Dias(dias) => self.ancla.dias_hasta(limite) / dias,
            Paso::Meses(meses) => self.ancla.meses_de_calendario_hasta(limite) / meses,
        };
        (0..=mayor)
            .rev()
            .filter_map(|numero| fecha_numero(self.ancla, self.paso, numero))
            .find(|fecha| *fecha <= limite)
            .filter(|fecha| *fecha >= self.desde)
    }
}

fn tramos(suscripcion: &Suscripcion) -> Result<Vec<Tramo>, ErrorMotor> {
    let inicial = Calendario {
        desde: Fecha::minima(),
        ancla: suscripcion.primer_cobro,
        ciclo: suscripcion.ciclo,
    };
    let calendarios = &suscripcion.calendarios;
    let finales = calendarios
        .iter()
        .map(|siguiente| Some(siguiente.desde))
        .chain([None]);
    std::iter::once(&inicial)
        .chain(calendarios)
        .zip(finales)
        .map(|(calendario, hasta)| {
            Ok(Tramo {
                desde: calendario.desde,
                hasta,
                ancla: calendario.ancla,
                paso: paso(calendario.ciclo, &suscripcion.id)?,
            })
        })
        .collect()
}

pub(crate) fn fechas_de_ciclo(
    ancla: Fecha,
    ciclo: Ciclo,
    desde: Fecha,
) -> Result<impl Iterator<Item = Fecha>, ErrorMotor> {
    let tramo = Tramo {
        desde: Fecha::minima(),
        hasta: None,
        ancla,
        paso: paso(ciclo, "")?,
    };
    Ok(tramo.fechas(desde))
}

pub(crate) fn primera_fecha(suscripcion: &Suscripcion) -> Result<Fecha, ErrorMotor> {
    fechas_de_calendario(suscripcion, Fecha::minima())?
        .next()
        .ok_or(ErrorMotor::FechaFueraDeRango)
}

pub(crate) fn validar(suscripcion: &Suscripcion) -> Result<(), ErrorMotor> {
    tramos(suscripcion)?;
    let precios = &suscripcion.precios;
    let suscripcion_id = || suscripcion.id.clone();
    if precios.iter().any(|precio| precio.monto < 0) {
        return Err(ErrorMotor::PrecioNegativo {
            suscripcion_id: suscripcion_id(),
        });
    }
    if !precios.is_sorted_by(|a, b| a.desde < b.desde) {
        return Err(ErrorMotor::PreciosDesordenados {
            suscripcion_id: suscripcion_id(),
        });
    }
    if !suscripcion
        .calendarios
        .is_sorted_by(|a, b| a.desde < b.desde)
    {
        return Err(ErrorMotor::CalendarioInvalido {
            suscripcion_id: suscripcion_id(),
        });
    }
    validar_pausas(suscripcion)?;
    precio_vigente(suscripcion, suscripcion.primer_cobro)?;
    precio_vigente(suscripcion, primera_fecha(suscripcion)?).map(|_| ())
}

pub(crate) fn precio_vigente(
    suscripcion: &Suscripcion,
    fecha: Fecha,
) -> Result<&PrecioVigente, ErrorMotor> {
    suscripcion
        .precios
        .iter()
        .rfind(|precio| precio.desde <= fecha)
        .ok_or_else(|| ErrorMotor::SinPrecioInicial {
            suscripcion_id: suscripcion.id.clone(),
        })
}

pub(crate) fn validar_lista(suscripciones: &[Suscripcion]) -> Result<(), ErrorMotor> {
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

pub(crate) fn fechas_de_calendario(
    suscripcion: &Suscripcion,
    desde: Fecha,
) -> Result<impl Iterator<Item = Fecha>, ErrorMotor> {
    Ok(tramos(suscripcion)?
        .into_iter()
        .filter(move |tramo| tramo.hasta.is_none_or(|hasta| desde < hasta))
        .flat_map(move |tramo| tramo.fechas(desde)))
}

fn en_pausa(suscripcion: &Suscripcion, fecha: Fecha) -> bool {
    suscripcion.pausas.iter().any(|pausa| pausa.contiene(fecha))
}

pub(crate) fn fechas_desde(
    suscripcion: &Suscripcion,
    desde: Fecha,
) -> Result<impl Iterator<Item = Fecha>, ErrorMotor> {
    let fin = pausa_abierta(suscripcion).map(|pausa| pausa.desde);
    Ok(fechas_de_calendario(suscripcion, desde)?
        .take_while(move |fecha| fin.is_none_or(|fin| *fecha < fin))
        .filter(|fecha| !en_pausa(suscripcion, *fecha)))
}

fn cobro(suscripcion: &Suscripcion, fecha: Fecha) -> Result<Cobro, ErrorMotor> {
    let precio = precio_vigente(suscripcion, fecha)?;
    Ok(Cobro {
        suscripcion_id: suscripcion.id.clone(),
        fecha,
        monto: precio.monto,
        moneda: precio.moneda,
        fin_de_prueba: suscripcion.empezo_como_prueba && primera_fecha(suscripcion)? == fecha,
        tasas: suscripcion
            .tasas_de_cobros
            .iter()
            .find(|guardadas| guardadas.fecha == fecha)
            .map(|guardadas| guardadas.tasas.clone())
            .unwrap_or_default(),
    })
}

pub(crate) fn ultimo_cobro_hasta(
    suscripcion: &Suscripcion,
    hasta: Fecha,
) -> Result<Option<Cobro>, ErrorMotor> {
    let tramos = tramos(suscripcion)?;
    let ultima = |limite: Fecha| {
        tramos
            .iter()
            .rev()
            .filter(|tramo| tramo.desde <= limite)
            .find_map(|tramo| tramo.ultima_hasta(limite))
    };
    let mut hallada = ultima(hasta);
    for pausa in suscripcion.pausas.iter().rev() {
        if hallada.is_some_and(|fecha| pausa.contiene(fecha)) {
            hallada = pausa.desde.sumar_dias(-1).and_then(ultima);
        }
    }
    hallada.map(|fecha| cobro(suscripcion, fecha)).transpose()
}

pub(crate) fn cobro_en(suscripcion: &Suscripcion, fecha: Fecha) -> Result<Cobro, ErrorMotor> {
    ultimo_cobro_hasta(suscripcion, fecha)?
        .filter(|cobro| cobro.fecha == fecha)
        .ok_or(ErrorMotor::CobroInexistente { fecha })
}

pub(crate) fn cobros_de(
    suscripcion: &Suscripcion,
    desde: Fecha,
    hasta: Fecha,
) -> Result<Vec<Cobro>, ErrorMotor> {
    fechas_desde(suscripcion, desde)?
        .take_while(move |fecha| *fecha <= hasta)
        .map(|fecha| cobro(suscripcion, fecha))
        .collect()
}

pub fn proximo_cobro(suscripcion: &Suscripcion, desde: Fecha) -> Result<Option<Cobro>, ErrorMotor> {
    validar(suscripcion)?;
    if suscripcion.estado != Estado::Activa {
        return Ok(None);
    }
    fechas_desde(suscripcion, desde)?
        .next()
        .ok_or(ErrorMotor::FechaFueraDeRango)
        .and_then(|fecha| cobro(suscripcion, fecha).map(Some))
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
    let mut pruebas = Vec::new();
    for suscripcion in activas(suscripciones).filter(|s| s.empezo_como_prueba) {
        let fecha_fin = primera_fecha(suscripcion)?;
        if en_pausa(suscripcion, fecha_fin) {
            continue;
        }
        let Ok(dias_restantes) = u32::try_from(hoy.dias_hasta(fecha_fin)) else {
            continue;
        };
        if dias_restantes <= dias {
            let precio = precio_vigente(suscripcion, fecha_fin)?;
            pruebas.push(PruebaPorTerminar {
                suscripcion_id: suscripcion.id.clone(),
                fecha_fin,
                dias_restantes,
                monto: precio.monto,
                moneda: precio.moneda,
            });
        }
    }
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

fn ciclo_en(suscripcion: &Suscripcion, fecha: Fecha) -> Ciclo {
    suscripcion
        .calendarios
        .iter()
        .rfind(|calendario| calendario.desde <= fecha)
        .map_or(suscripcion.ciclo, |calendario| calendario.ciclo)
}

pub(crate) fn equivalente_mensual(
    suscripcion: &Suscripcion,
    cobro: &Cobro,
) -> Result<i64, ErrorMotor> {
    let precio = i128::from(cobro.monto);
    let (numerador, denominador) = match paso(ciclo_en(suscripcion, cobro.fecha), &suscripcion.id)?
    {
        Paso::Meses(meses) => (precio, i128::from(meses)),
        Paso::Dias(dias) => (
            precio * DIAS_POR_MES_NUMERADOR,
            i128::from(dias) * DIAS_POR_MES_DENOMINADOR,
        ),
    };
    i64::try_from((numerador * 2 + denominador) / (denominador * 2)).map_err(|_| {
        ErrorMotor::Desbordamiento {
            moneda: cobro.moneda,
        }
    })
}

pub(crate) fn sumar(total: i64, monto: i64, moneda: Moneda) -> Result<i64, ErrorMotor> {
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
    let mut agregar = |moneda, cobrado, prorrateado| {
        let total = totales.entry(moneda).or_insert(TotalMoneda {
            moneda,
            cobrado: 0,
            prorrateado: 0,
        });
        total.cobrado = sumar(total.cobrado, cobrado, moneda)?;
        total.prorrateado = sumar(total.prorrateado, prorrateado, moneda)?;
        Ok(())
    };
    for suscripcion in activas(suscripciones) {
        let Some(ultimo) = ultimo_cobro_hasta(suscripcion, fin)? else {
            continue;
        };
        for cobro in cobros_de(suscripcion, inicio, fin)? {
            agregar(cobro.moneda, cobro.monto, 0)?;
        }
        agregar(ultimo.moneda, 0, equivalente_mensual(suscripcion, &ultimo)?)?;
    }
    Ok(totales.into_values().collect())
}
