use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use crate::calculo::{
    MAX_DIAS_ANTICIPACION, cobros_de, equivalente_mensual, precio_vigente, proximo_cobro, sumar,
    ultimo_cobro_hasta, validar, validar_lista,
};
use crate::compartido::{dividir_cobro, validar_reparto};
use crate::costo::{MAX_DIAS_TASA_RECIENTE, costo_real, entero, validar_tasas};
use crate::pausas::pausa_abierta;
use crate::{
    AvisoProgramado, Cargo, ClaseCargo, Cobro, CobroConCosto, CobroDeCalendario, CobroSinDividir,
    Contexto, Decimal, DiaDeCobros, DivisionPendiente, ErrorMotor, Estado, Fecha, GastoCategoria,
    GastoSuscripcion, MesDeCobros, Moneda, PrecioVigente, ResultadoCosto, ResumenGastos,
    SolicitudCosto, Suscripcion, SuscripcionConCargos, Tasa, TasasDeCobro, TotalEstimado,
};

pub const MAX_AVISOS_PROGRAMADOS: usize = 400;

const DECIMALES_REPARTO: u8 = 1;
const NUMERO_MAXIMO: u32 = 0x7fff_ffff;

fn tasas_para(cobro: &Cobro, contexto: &Contexto) -> Vec<Tasa> {
    let mut tasas: Vec<Tasa> = cobro
        .tasas
        .iter()
        .filter(|tasa| {
            tasa.cargos_incluidos.iter().all(|incluido| {
                contexto
                    .cargos
                    .iter()
                    .any(|cargo| cargo.id == incluido.cargo_id)
            })
        })
        .cloned()
        .collect();
    let guardadas: HashSet<Moneda> = tasas.iter().map(|tasa| tasa.moneda).collect();
    tasas.extend(
        contexto
            .tasas
            .iter()
            .filter(|tasa| !guardadas.contains(&tasa.moneda))
            .cloned(),
    );
    tasas
}

fn costo_de(
    cobro: &Cobro,
    con_cargos: &SuscripcionConCargos,
    contexto: &Contexto,
) -> ResultadoCosto {
    let en_otra_moneda = cobro.moneda != contexto.moneda;
    let cargos: Vec<Cargo> = contexto
        .cargos
        .iter()
        .filter(|cargo| en_otra_moneda || cargo.clase != ClaseCargo::Comision)
        .cloned()
        .collect();
    let solicitud = SolicitudCosto {
        precio: cobro.monto,
        moneda: cobro.moneda,
        moneda_destino: contexto.moneda,
        tasas: tasas_para(cobro, contexto),
        cargos_incluidos_en_precio: con_cargos
            .cargos_incluidos_en_precio
            .iter()
            .filter(|id| cargos.iter().any(|cargo| cargo.id == **id))
            .cloned()
            .collect(),
        cargos,
    };
    match costo_real(&solicitud) {
        Ok(costo) => ResultadoCosto::Calculado { costo },
        Err(error) => ResultadoCosto::NoDisponible { error },
    }
}

fn subida(suscripcion: &Suscripcion, cobro: &Cobro) -> Result<Option<PrecioVigente>, ErrorMotor> {
    let Some(vispera) = cobro.fecha.sumar_dias(-1) else {
        return Ok(None);
    };
    let Some(anterior) = ultimo_cobro_hasta(suscripcion, vispera)? else {
        return Ok(None);
    };
    if anterior.moneda != cobro.moneda || anterior.monto >= cobro.monto {
        return Ok(None);
    }
    precio_vigente(suscripcion, anterior.fecha).map(|precio| Some(*precio))
}

fn con_costo(
    cobro: Cobro,
    con_cargos: &SuscripcionConCargos,
    contexto: &Contexto,
) -> Result<CobroConCosto, ErrorMotor> {
    Ok(CobroConCosto {
        resultado: costo_de(&cobro, con_cargos, contexto),
        subio_desde: subida(&con_cargos.suscripcion, &cobro)?,
        cobro,
    })
}

const fn sin_total() -> TotalEstimado {
    TotalEstimado {
        total: 0,
        cantidad: 0,
        sin_costo: 0,
    }
}

fn agregar(
    total: &mut TotalEstimado,
    monto: Option<i64>,
    moneda: Moneda,
) -> Result<(), ErrorMotor> {
    total.cantidad += 1;
    match monto {
        Some(monto) => total.total = sumar(total.total, monto, moneda)?,
        None => total.sin_costo += 1,
    }
    Ok(())
}

fn total_calculado(resultado: &ResultadoCosto) -> Option<i64> {
    match resultado {
        ResultadoCosto::Calculado { costo } => Some(costo.total),
        ResultadoCosto::NoDisponible { .. } => None,
    }
}

fn dias_entre(desde: Fecha, hasta: Fecha) -> u32 {
    u32::try_from(desde.dias_hasta(hasta)).unwrap_or(0)
}

fn validar_todas(suscripciones: &[SuscripcionConCargos]) -> Result<(), ErrorMotor> {
    let mut ids = HashSet::new();
    for SuscripcionConCargos { suscripcion, .. } in suscripciones {
        validar(suscripcion)?;
        if !ids.insert(suscripcion.id.as_str()) {
            return Err(ErrorMotor::IdDuplicado {
                suscripcion_id: suscripcion.id.clone(),
            });
        }
    }
    Ok(())
}

fn vigentes(suscripciones: &[SuscripcionConCargos]) -> impl Iterator<Item = &SuscripcionConCargos> {
    suscripciones
        .iter()
        .filter(|con_cargos| con_cargos.suscripcion.estado == Estado::Activa)
}

fn dias_de_cobros(
    suscripciones: &[SuscripcionConCargos],
    contexto: &Contexto,
    desde: Fecha,
    hasta: Fecha,
    referencia: Fecha,
) -> Result<Vec<DiaDeCobros>, ErrorMotor> {
    let mut por_fecha: BTreeMap<Fecha, Vec<CobroConCosto>> = BTreeMap::new();
    for con_cargos in vigentes(suscripciones) {
        for cobro in cobros_de(&con_cargos.suscripcion, desde, hasta)? {
            por_fecha
                .entry(cobro.fecha)
                .or_default()
                .push(con_costo(cobro, con_cargos, contexto)?);
        }
    }
    let mut anterior = referencia;
    let mut dias = Vec::with_capacity(por_fecha.len());
    for (fecha, cobros) in por_fecha {
        let mut total = sin_total();
        for cobro in &cobros {
            agregar(
                &mut total,
                total_calculado(&cobro.resultado),
                contexto.moneda,
            )?;
        }
        dias.push(DiaDeCobros {
            fecha,
            dias_restantes: dias_entre(contexto.hoy, fecha),
            dias_vacios_antes: dias_entre(anterior, fecha).saturating_sub(1),
            total,
            cobros,
        });
        anterior = fecha;
    }
    Ok(dias)
}

pub fn agenda(
    suscripciones: &[SuscripcionConCargos],
    contexto: &Contexto,
    meses: u32,
) -> Result<Vec<MesDeCobros>, ErrorMotor> {
    validar_todas(suscripciones)?;
    let primero = contexto.hoy.inicio_de_mes();
    (0..meses)
        .map(|numero| {
            let inicio_de_mes = primero
                .sumar_meses(numero.into())
                .ok_or(ErrorMotor::FechaFueraDeRango)?;
            let inicio = inicio_de_mes.max(contexto.hoy);
            let referencia = if numero == 0 {
                contexto.hoy
            } else {
                inicio.sumar_dias(-1).unwrap_or(inicio)
            };
            let fin = inicio_de_mes.fin_de_mes();
            let dias = dias_de_cobros(suscripciones, contexto, inicio, fin, referencia)?;
            let mut total = sin_total();
            for dia in &dias {
                total.total = sumar(total.total, dia.total.total, contexto.moneda)?;
                total.cantidad += dia.total.cantidad;
                total.sin_costo += dia.total.sin_costo;
            }
            let ultimo = dias.last().map_or(referencia, |dia| dia.fecha);
            Ok(MesDeCobros {
                inicio,
                fin,
                dias_vacios_al_final: dias_entre(ultimo, fin).saturating_sub(1),
                total,
                dias,
            })
        })
        .collect()
}

pub fn proximo_dia(
    suscripciones: &[SuscripcionConCargos],
    contexto: &Contexto,
) -> Result<Option<DiaDeCobros>, ErrorMotor> {
    validar_todas(suscripciones)?;
    let mut fecha: Option<Fecha> = None;
    for con_cargos in vigentes(suscripciones) {
        let proximo = match proximo_cobro(&con_cargos.suscripcion, contexto.hoy) {
            Err(ErrorMotor::FechaFueraDeRango) => None,
            resultado => resultado?,
        };
        if let Some(cobro) = proximo {
            fecha = Some(fecha.map_or(cobro.fecha, |actual| actual.min(cobro.fecha)));
        }
    }
    let Some(fecha) = fecha else {
        return Ok(None);
    };
    Ok(dias_de_cobros(suscripciones, contexto, fecha, fecha, contexto.hoy)?.pop())
}

fn cobros_identificados(
    suscripciones: &[SuscripcionConCargos],
    contexto: &Contexto,
    hasta: Fecha,
) -> Result<Vec<CobroDeCalendario>, ErrorMotor> {
    validar_todas(suscripciones)?;
    let inicio = contexto.hoy.inicio_de_mes();
    let mut eventos = Vec::new();
    for con_cargos in vigentes(suscripciones) {
        let mut por_mes: BTreeMap<(i16, i8), u32> = BTreeMap::new();
        for cobro in cobros_de(&con_cargos.suscripcion, inicio, hasta)? {
            let (anio, mes) = cobro.fecha.anio_y_mes();
            let numero = por_mes.entry((anio, mes)).or_default();
            *numero += 1;
            if cobro.fecha >= contexto.hoy {
                eventos.push(CobroDeCalendario {
                    identificador: format!("{}-{anio:04}-{mes:02}-{numero}", cobro.suscripcion_id),
                    resultado: costo_de(&cobro, con_cargos, contexto),
                    cobro,
                });
            }
        }
    }
    eventos.sort_by(|a, b| {
        (a.cobro.fecha, &a.cobro.suscripcion_id).cmp(&(b.cobro.fecha, &b.cobro.suscripcion_id))
    });
    Ok(eventos)
}

pub fn cobros_para_calendario(
    suscripciones: &[SuscripcionConCargos],
    contexto: &Contexto,
    meses: u32,
) -> Result<Vec<CobroDeCalendario>, ErrorMotor> {
    let hasta = contexto
        .hoy
        .sumar_meses(meses.into())
        .and_then(|fecha| fecha.sumar_dias(-1))
        .ok_or(ErrorMotor::FechaFueraDeRango)?;
    cobros_identificados(suscripciones, contexto, hasta)
}

fn numero_estable(identificador: &str) -> u32 {
    let huella = identificador
        .bytes()
        .fold(2_166_136_261_u32, |huella, byte| {
            (huella ^ u32::from(byte)).wrapping_mul(16_777_619)
        });
    (huella & NUMERO_MAXIMO).max(1)
}

pub fn avisos_programados(
    suscripciones: &[SuscripcionConCargos],
    contexto: &Contexto,
    dias: u32,
    dias_anticipacion: &[u32],
) -> Result<Vec<AvisoProgramado>, ErrorMotor> {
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
    let sumar =
        |fecha: Fecha, dias: i64| fecha.sumar_dias(dias).ok_or(ErrorMotor::FechaFueraDeRango);
    let limite = sumar(contexto.hoy, dias.into())?;
    let cobros = cobros_identificados(suscripciones, contexto, sumar(limite, mayor.into())?)?;
    let por_id: HashMap<&str, &Suscripcion> = suscripciones
        .iter()
        .map(|con_cargos| (con_cargos.suscripcion.id.as_str(), &con_cargos.suscripcion))
        .collect();
    let mut avisos = Vec::new();
    for evento in cobros {
        let subio_desde = match por_id.get(evento.cobro.suscripcion_id.as_str()) {
            Some(suscripcion) => subida(suscripcion, &evento.cobro)?,
            None => None,
        };
        for &anticipacion in &anticipaciones {
            let fecha_aviso = sumar(evento.cobro.fecha, -i64::from(anticipacion))?;
            if fecha_aviso < contexto.hoy || fecha_aviso > limite {
                continue;
            }
            avisos.push(AvisoProgramado {
                numero: 0,
                identificador: format!("{}-{anticipacion}", evento.identificador),
                fecha_aviso,
                dias_anticipacion: anticipacion,
                cobro: evento.cobro.clone(),
                resultado: evento.resultado.clone(),
                subio_desde,
            });
        }
    }
    avisos
        .sort_by(|a, b| (a.fecha_aviso, &a.identificador).cmp(&(b.fecha_aviso, &b.identificador)));
    avisos.truncate(MAX_AVISOS_PROGRAMADOS);
    let mut usados = HashSet::new();
    for aviso in &mut avisos {
        let mut numero = numero_estable(&aviso.identificador);
        while !usados.insert(numero) {
            numero = numero % NUMERO_MAXIMO + 1;
        }
        aviso.numero = numero;
    }
    Ok(avisos)
}

pub fn proximo_con_costo(
    con_cargos: &SuscripcionConCargos,
    contexto: &Contexto,
) -> Result<Option<CobroConCosto>, ErrorMotor> {
    proximo_cobro(&con_cargos.suscripcion, contexto.hoy)?
        .map(|cobro| con_costo(cobro, con_cargos, contexto))
        .transpose()
}

pub fn resumen_de_gastos(
    suscripciones: &[SuscripcionConCargos],
    contexto: &Contexto,
) -> Result<ResumenGastos, ErrorMotor> {
    validar_todas(suscripciones)?;
    let moneda = contexto.moneda;
    let inicio = contexto.hoy.inicio_de_mes();
    let fin = inicio.fin_de_mes();
    let mut mes = sin_total();
    let mut mensual = sin_total();
    let mut por_categoria: BTreeMap<String, i64> = BTreeMap::new();
    let mut gastos = Vec::new();
    for con_cargos in suscripciones {
        let suscripcion = &con_cargos.suscripcion;
        let activa = suscripcion.estado == Estado::Activa;
        if !activa && pausa_abierta(suscripcion).is_none() {
            continue;
        }
        for cobro in cobros_de(suscripcion, inicio, fin)? {
            let costo = total_calculado(&costo_de(&cobro, con_cargos, contexto));
            agregar(&mut mes, costo, moneda)?;
        }
        if !activa {
            continue;
        }
        let Some(ultimo) = ultimo_cobro_hasta(suscripcion, fin)? else {
            continue;
        };
        let equivalente = total_calculado(&costo_de(&ultimo, con_cargos, contexto))
            .map(|total| {
                equivalente_mensual(
                    suscripcion,
                    &Cobro {
                        monto: total,
                        moneda,
                        ..ultimo
                    },
                )
            })
            .transpose()?;
        agregar(&mut mensual, equivalente, moneda)?;
        if let Some(monto) = equivalente {
            let categoria = por_categoria
                .entry(suscripcion.categoria.clone())
                .or_default();
            *categoria = sumar(*categoria, monto, moneda)?;
        }
        gastos.push(GastoSuscripcion {
            suscripcion_id: suscripcion.id.clone(),
            mensual: equivalente,
        });
    }
    let mut categorias: Vec<_> = por_categoria
        .into_iter()
        .map(|(categoria, monto)| GastoCategoria {
            categoria,
            mensual: monto,
            porcentaje: (mensual.total != 0)
                .then(|| entero(monto) * entero(100) / entero(mensual.total))
                .and_then(|exacto| Decimal::redondeado(&exacto, DECIMALES_REPARTO)),
        })
        .collect();
    categorias.sort_by_key(|gasto| std::cmp::Reverse(gasto.mensual));
    Ok(ResumenGastos {
        inicio,
        mes,
        mensual,
        categorias,
        suscripciones: gastos,
    })
}

pub fn precio_actual(suscripcion: &Suscripcion, hoy: Fecha) -> Result<PrecioVigente, ErrorMotor> {
    validar(suscripcion)?;
    precio_vigente(suscripcion, hoy)
        .or_else(|_| precio_vigente(suscripcion, suscripcion.primer_cobro))
        .copied()
}

pub fn poner_al_dia(
    suscripcion: &Suscripcion,
    contexto: &Contexto,
) -> Result<Suscripcion, ErrorMotor> {
    validar(suscripcion)?;
    validar_tasas(&contexto.tasas)?;
    let mut nueva = suscripcion.clone();
    let desde = contexto
        .hoy
        .sumar_dias(-i64::from(MAX_DIAS_TASA_RECIENTE))
        .unwrap_or(contexto.hoy);
    if suscripcion.estado != Estado::Activa {
        return Ok(nueva);
    }
    for cobro in cobros_de(suscripcion, desde, contexto.hoy)? {
        let monedas: Vec<_> = [cobro.moneda, contexto.moneda]
            .into_iter()
            .filter(|moneda| *moneda != Moneda::USD)
            .collect();
        let tasas: Vec<_> = contexto
            .tasas
            .iter()
            .filter(|tasa| monedas.contains(&tasa.moneda))
            .cloned()
            .collect();
        let completo = cobro.moneda != contexto.moneda && tasas.len() == monedas.len();
        if cobro.tasas.is_empty() && completo {
            nueva.tasas_de_cobros.push(TasasDeCobro {
                fecha: cobro.fecha,
                tasas,
            });
        }
    }
    nueva
        .tasas_de_cobros
        .sort_by_key(|guardadas| guardadas.fecha);
    Ok(nueva)
}

pub fn dividir_pendientes(
    con_cargos: &SuscripcionConCargos,
    contexto: &Contexto,
    divididos: &[Fecha],
) -> Result<DivisionPendiente, ErrorMotor> {
    let suscripcion = &con_cargos.suscripcion;
    validar(suscripcion)?;
    let mut pendiente = DivisionPendiente {
        divididos: Vec::new(),
        sin_dividir: Vec::new(),
    };
    let desde = suscripcion
        .repartos
        .iter()
        .map(|reparto| reparto.desde)
        .min();
    let Some(desde) = desde.filter(|_| suscripcion.estado == Estado::Activa) else {
        return Ok(pendiente);
    };
    for cobro in cobros_de(suscripcion, desde, contexto.hoy)? {
        if divididos.contains(&cobro.fecha) {
            continue;
        }
        let division = match costo_de(&cobro, con_cargos, contexto) {
            ResultadoCosto::Calculado { costo } => dividir_cobro(suscripcion, cobro.fecha, &costo),
            ResultadoCosto::NoDisponible { error } => Err(error),
        };
        match division {
            Ok(dividido) => pendiente.divididos.extend(dividido),
            Err(error) => pendiente.sin_dividir.push(CobroSinDividir {
                suscripcion_id: suscripcion.id.clone(),
                fecha: cobro.fecha,
                error,
            }),
        }
    }
    Ok(pendiente)
}

pub fn validar_suscripciones(suscripciones: &[Suscripcion]) -> Result<(), ErrorMotor> {
    validar_lista(suscripciones)?;
    for suscripcion in suscripciones {
        if suscripcion.estado != Estado::Activa && pausa_abierta(suscripcion).is_none() {
            return Err(ErrorMotor::PausaInvalida {
                suscripcion_id: suscripcion.id.clone(),
            });
        }
        for guardadas in &suscripcion.tasas_de_cobros {
            validar_tasas(&guardadas.tasas)?;
        }
        for reparto in &suscripcion.repartos {
            validar_reparto(suscripcion, reparto)?;
        }
    }
    Ok(())
}
