use crate::calculo::{cobro_en, ultimo_cobro_hasta, validar};
use crate::costo::{entero, redondear, tipo_de_cambio, validar_tasas};
use crate::{
    Cobro, Decimal, DesgloseAumento, DesglosesAumento, ErrorMotor, Fecha, Moneda, PrecioVigente,
    Suscripcion, Tasa, TasasDeCobro, VariacionPrecio, VariacionesPrecio,
};

const MESES_DE_COMPARACION: i64 = 12;
const DECIMALES_PORCENTAJE: u8 = 2;

pub fn corregir_precio(
    suscripcion: &Suscripcion,
    precio: PrecioVigente,
) -> Result<Suscripcion, ErrorMotor> {
    let mut nueva = suscripcion.clone();
    let entrada = nueva
        .precios
        .iter_mut()
        .find(|entrada| entrada.desde == precio.desde)
        .ok_or(ErrorMotor::PrecioInexistente {
            desde: precio.desde,
        })?;
    *entrada = precio;
    validar(&nueva)?;
    Ok(nueva)
}

pub fn registrar_cambio_de_precio(
    suscripcion: &Suscripcion,
    precio: PrecioVigente,
) -> Result<Suscripcion, ErrorMotor> {
    validar(suscripcion)?;
    let mut nueva = suscripcion.clone();
    let posicion = nueva
        .precios
        .binary_search_by_key(&precio.desde, |entrada| entrada.desde);
    match posicion {
        Ok(_) => {
            return Err(ErrorMotor::PrecioYaRegistrado {
                desde: precio.desde,
            });
        }
        Err(posicion) => nueva.precios.insert(posicion, precio),
    }
    validar(&nueva)?;
    Ok(nueva)
}

pub fn guardar_tasas_de_cobro(
    suscripcion: &Suscripcion,
    fecha: Fecha,
    hoy: Fecha,
    tasas: Vec<Tasa>,
) -> Result<Suscripcion, ErrorMotor> {
    validar(suscripcion)?;
    validar_tasas(&tasas)?;
    if fecha > hoy {
        return Err(ErrorMotor::CobroFuturo { fecha });
    }
    cobro_en(suscripcion, fecha)?;
    let mut nueva = suscripcion.clone();
    nueva
        .tasas_de_cobros
        .retain(|guardadas| guardadas.fecha != fecha);
    nueva.tasas_de_cobros.push(TasasDeCobro { fecha, tasas });
    nueva
        .tasas_de_cobros
        .sort_by_key(|guardadas| guardadas.fecha);
    Ok(nueva)
}

fn comparar_precios(
    anterior: Option<&PrecioVigente>,
    actual: Option<&PrecioVigente>,
) -> VariacionPrecio {
    let (Some(&anterior), Some(&actual)) = (anterior, actual) else {
        return VariacionPrecio::SinDatos;
    };
    if anterior.moneda != actual.moneda {
        return VariacionPrecio::NoComparables { anterior, actual };
    }
    let diferencia = actual.monto - anterior.monto;
    let porcentaje = (anterior.monto != 0)
        .then(|| entero(diferencia) * entero(100) / entero(anterior.monto))
        .and_then(|exacto| Decimal::redondeado(&exacto, DECIMALES_PORCENTAJE));
    VariacionPrecio::Comparable {
        anterior,
        actual,
        diferencia,
        porcentaje,
    }
}

pub fn variaciones_de_precio(
    suscripcion: &Suscripcion,
    hoy: Fecha,
) -> Result<VariacionesPrecio, ErrorMotor> {
    validar(suscripcion)?;
    let vigentes = |fecha| {
        suscripcion
            .precios
            .iter()
            .rev()
            .skip_while(move |precio| precio.desde > fecha)
    };
    let actual = vigentes(hoy).next();
    let hace_un_anio = hoy
        .sumar_meses(-MESES_DE_COMPARACION)
        .and_then(|fecha| vigentes(fecha).next());
    Ok(VariacionesPrecio {
        desde_anterior: comparar_precios(vigentes(hoy).nth(1), actual),
        ultimos_12_meses: comparar_precios(hace_un_anio, actual),
    })
}

fn desglosar(
    anterior: Option<&Cobro>,
    actual: Option<&Cobro>,
    moneda: Moneda,
) -> Result<DesgloseAumento, ErrorMotor> {
    let (Some(anterior), Some(actual)) = (anterior, actual) else {
        return Ok(DesgloseAumento::SinDatos);
    };
    if anterior.fecha >= actual.fecha {
        return Ok(DesgloseAumento::SinDatos);
    }
    if anterior.moneda != actual.moneda {
        return Ok(DesgloseAumento::NoComparables {
            moneda_anterior: anterior.moneda,
            moneda_actual: actual.moneda,
        });
    }
    let cambio = |cobro: &Cobro| match tipo_de_cambio(&cobro.tasas, cobro.moneda, moneda) {
        Err(ErrorMotor::TasaAusente { .. }) => Ok(None),
        resultado => resultado.map(Some),
    };
    let (Some(cambio_anterior), Some(cambio_actual)) = (cambio(anterior)?, cambio(actual)?) else {
        return Ok(DesgloseAumento::SinDatos);
    };
    let monto_anterior = redondear(&(entero(anterior.monto) * &cambio_anterior), moneda)?;
    let monto_actual = redondear(&(entero(actual.monto) * &cambio_actual), moneda)?;
    let aumento = monto_actual - monto_anterior;
    let por_servicio = if cambio_anterior == cambio_actual {
        aumento
    } else {
        let cambio_medio = (cambio_anterior + cambio_actual) / entero(2);
        redondear(
            &(entero(actual.monto - anterior.monto) * cambio_medio),
            moneda,
        )?
    };
    let por_tipo_de_cambio = aumento
        .checked_sub(por_servicio)
        .ok_or(ErrorMotor::Desbordamiento { moneda })?;
    Ok(DesgloseAumento::Comparable {
        moneda,
        cobro_anterior: anterior.fecha,
        cobro_actual: actual.fecha,
        monto_anterior,
        monto_actual,
        aumento,
        por_servicio,
        por_tipo_de_cambio,
    })
}

pub fn desgloses_de_aumento(
    suscripcion: &Suscripcion,
    moneda: Moneda,
    hoy: Fecha,
) -> Result<DesglosesAumento, ErrorMotor> {
    validar(suscripcion)?;
    let ultimo = |fecha: Option<Fecha>| {
        fecha.map_or(Ok(None), |fecha| ultimo_cobro_hasta(suscripcion, fecha))
    };
    let actual = ultimo(Some(hoy))?;
    let antes_del_precio_actual = suscripcion
        .precios
        .iter()
        .rfind(|precio| precio.desde <= hoy)
        .and_then(|precio| precio.desde.sumar_dias(-1));
    let con_precio_anterior = ultimo(antes_del_precio_actual)?;
    let hace_un_anio = ultimo(hoy.sumar_meses(-MESES_DE_COMPARACION))?;
    Ok(DesglosesAumento {
        desde_anterior: desglosar(con_precio_anterior.as_ref(), actual.as_ref(), moneda)?,
        ultimos_12_meses: desglosar(hace_un_anio.as_ref(), actual.as_ref(), moneda)?,
    })
}
