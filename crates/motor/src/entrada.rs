use crate::costo::entero;
use crate::{Decimal, ErrorMotor, Moneda};

fn solo_digitos(texto: &str) -> bool {
    texto.bytes().all(|byte| byte.is_ascii_digit())
}

fn sin_miles(texto: &str, miles: char) -> Option<String> {
    let mut grupos = texto.split(miles);
    let primero = grupos.next()?;
    let resto: Vec<_> = grupos.collect();
    let valido = solo_digitos(primero)
        && (resto.is_empty()
            || ((1..=3).contains(&primero.len())
                && !primero.starts_with('0')
                && resto
                    .iter()
                    .all(|grupo| grupo.len() == 3 && solo_digitos(grupo))));
    valido.then(|| format!("{primero}{}", resto.concat()))
}

pub fn leer_decimal(texto: &str, separador: char) -> Result<Decimal, ErrorMotor> {
    let invalido = || ErrorMotor::DecimalInvalido {
        texto: texto.to_owned(),
    };
    let miles = if separador == ',' { '.' } else { ',' };
    let limpio: String = texto.chars().filter(|c| !c.is_whitespace()).collect();
    if !limpio.contains(|c: char| c.is_ascii_digit()) {
        return Err(invalido());
    }
    let (enteros, fraccion) = match limpio.split_once(separador) {
        Some((enteros, fraccion)) if solo_digitos(fraccion) => {
            (sin_miles(enteros, miles), fraccion)
        }
        Some(_) => (sin_miles(&limpio, separador), ""),
        None => match (sin_miles(&limpio, miles), limpio.split_once(miles)) {
            (None, Some((enteros, fraccion))) if solo_digitos(fraccion) => {
                (sin_miles(enteros, miles), fraccion)
            }
            (enteros, _) => (enteros, ""),
        },
    };
    let enteros = enteros.ok_or_else(invalido)?;
    let enteros = match enteros.trim_start_matches('0') {
        "" => "0",
        otros => otros,
    };
    if fraccion.is_empty() {
        enteros.parse()
    } else {
        format!("{enteros}.{fraccion}").parse()
    }
    .map_err(|_| invalido())
}

pub fn leer_porcentaje(texto: &str) -> Result<Decimal, ErrorMotor> {
    let invalido = || ErrorMotor::DecimalInvalido {
        texto: texto.to_owned(),
    };
    let limpio: String = texto.chars().filter(|c| !c.is_whitespace()).collect();
    let (enteros, fraccion) = limpio.split_once([',', '.']).unwrap_or((&limpio, ""));
    if enteros.is_empty() || !solo_digitos(enteros) || !solo_digitos(fraccion) {
        return Err(invalido());
    }
    let enteros = match enteros.trim_start_matches('0') {
        "" => "0",
        otros => otros,
    };
    if fraccion.is_empty() {
        enteros.parse()
    } else {
        format!("{enteros}.{fraccion}").parse()
    }
    .map_err(|_| invalido())
}

pub fn leer_monto(texto: &str, moneda: Moneda, separador: char) -> Result<i64, ErrorMotor> {
    let unidades =
        leer_decimal(texto, separador)?.fraccion() * entero(10_i64.pow(moneda.decimales().into()));
    if !unidades.is_integer() {
        return Err(ErrorMotor::DecimalesDeMas { moneda });
    }
    i64::try_from(unidades.to_integer()).map_err(|_| ErrorMotor::Desbordamiento { moneda })
}

pub fn importe(monto: i64, moneda: Moneda) -> Result<Decimal, ErrorMotor> {
    let decimales = moneda.decimales();
    Decimal::redondeado(
        &(entero(monto) / entero(10_i64.pow(decimales.into()))),
        decimales,
    )
    .ok_or(ErrorMotor::Desbordamiento { moneda })
}
