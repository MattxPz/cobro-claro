use motor::{
    AntiguedadTasa, Aviso, Cobro, CostoReal, DatosMoneda, ErrorMotor, Fecha, Moneda,
    PruebaPorTerminar, SolicitudCosto, Suscripcion, TotalMoneda,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use tsify::{Ts, Tsify};
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

fn lanzar(error: ErrorMotor) -> JsValue {
    serde_wasm_bindgen::to_value(&error).unwrap_or_else(|_| JsValue::from_str(&error.to_string()))
}

fn entrada_invalida(error: impl ToString) -> JsValue {
    lanzar(ErrorMotor::EntradaInvalida {
        detalle: error.to_string(),
    })
}

fn leer<T>(valor: &Ts<T>) -> Result<T, JsValue>
where
    T: Tsify + DeserializeOwned,
    T::JsType: Clone,
{
    valor.to_rust().map_err(entrada_invalida)
}

fn leer_lista(valores: &[Ts<Suscripcion>]) -> Result<Vec<Suscripcion>, JsValue> {
    valores.iter().map(leer).collect()
}

fn escribir<T: Tsify + Serialize>(valor: T) -> Result<Ts<T>, JsValue> {
    valor.into_ts().map_err(entrada_invalida)
}

fn escribir_lista<T: Tsify + Serialize>(valores: Vec<T>) -> Result<Vec<Ts<T>>, JsValue> {
    valores.into_iter().map(escribir).collect()
}

fn leer_fecha(texto: &str) -> Result<Fecha, JsValue> {
    texto.parse().map_err(lanzar)
}

#[wasm_bindgen]
pub fn saludo() -> String {
    motor::saludo()
}

#[wasm_bindgen]
pub fn monedas() -> Result<Vec<Ts<DatosMoneda>>, JsValue> {
    escribir_lista(
        Moneda::TODAS
            .iter()
            .map(|&codigo| DatosMoneda {
                codigo,
                decimales: codigo.decimales(),
            })
            .collect(),
    )
}

#[wasm_bindgen]
pub fn proximo_cobro(
    suscripcion: Ts<Suscripcion>,
    desde: &str,
) -> Result<Option<Ts<Cobro>>, JsValue> {
    motor::proximo_cobro(&leer(&suscripcion)?, leer_fecha(desde)?)
        .map_err(lanzar)?
        .map(escribir)
        .transpose()
}

#[wasm_bindgen]
pub fn cobros_entre(
    suscripciones: Vec<Ts<Suscripcion>>,
    desde: &str,
    hasta: &str,
) -> Result<Vec<Ts<Cobro>>, JsValue> {
    let cobros = motor::cobros_entre(
        &leer_lista(&suscripciones)?,
        leer_fecha(desde)?,
        leer_fecha(hasta)?,
    );
    escribir_lista(cobros.map_err(lanzar)?)
}

#[wasm_bindgen]
pub fn pruebas_por_terminar(
    suscripciones: Vec<Ts<Suscripcion>>,
    hoy: &str,
    dias: u32,
) -> Result<Vec<Ts<PruebaPorTerminar>>, JsValue> {
    let pruebas = motor::pruebas_por_terminar(&leer_lista(&suscripciones)?, leer_fecha(hoy)?, dias);
    escribir_lista(pruebas.map_err(lanzar)?)
}

#[wasm_bindgen]
pub fn avisos_pendientes(
    suscripciones: Vec<Ts<Suscripcion>>,
    hoy: &str,
    dias_anticipacion: Vec<u32>,
) -> Result<Vec<Ts<Aviso>>, JsValue> {
    let avisos = motor::avisos_pendientes(
        &leer_lista(&suscripciones)?,
        leer_fecha(hoy)?,
        &dias_anticipacion,
    );
    escribir_lista(avisos.map_err(lanzar)?)
}

#[wasm_bindgen]
pub fn totales_del_mes(
    suscripciones: Vec<Ts<Suscripcion>>,
    anio: i16,
    mes: i8,
) -> Result<Vec<Ts<TotalMoneda>>, JsValue> {
    let totales = motor::totales_del_mes(&leer_lista(&suscripciones)?, anio, mes);
    escribir_lista(totales.map_err(lanzar)?)
}

#[wasm_bindgen]
pub fn costo_real(solicitud: Ts<SolicitudCosto>) -> Result<Ts<CostoReal>, JsValue> {
    escribir(motor::costo_real(&leer(&solicitud)?).map_err(lanzar)?)
}

#[wasm_bindgen]
pub fn antiguedad_tasa(fecha: &str, hoy: &str) -> Result<Ts<AntiguedadTasa>, JsValue> {
    escribir(motor::antiguedad_tasa(leer_fecha(fecha)?, leer_fecha(hoy)?))
}
