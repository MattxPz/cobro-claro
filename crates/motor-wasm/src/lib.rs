use motor::{
    AjusteDeCobro, AntiguedadTasa, Aviso, AvisoProgramado, Ciclo, Cobro, CobroCompartido,
    CobroConCosto, CobroDeCalendario, Contexto, CorreccionDeFecha, CostoReal, DatosMoneda,
    DesglosesAumento, DiaDeCobros, DivisionPendiente, ErrorMotor, Estado, Fecha, MesDeCobros,
    Moneda, OpcionDeAjuste, PagoPendiente, PrecioVigente, PruebaPorTerminar, Reparto,
    ResumenGastos, Saldo, SolicitudCosto, Suscripcion, SuscripcionConCargos, Tasa, TotalMoneda,
    VariacionesPrecio,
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

fn leer_lista<T>(valores: &[Ts<T>]) -> Result<Vec<T>, JsValue>
where
    T: Tsify + DeserializeOwned,
    T::JsType: Clone,
{
    valores.iter().map(leer).collect()
}

fn escribir<T: Tsify + Serialize>(valor: T) -> Result<Ts<T>, JsValue> {
    valor.into_ts().map_err(entrada_invalida)
}

fn escribir_lista<T: Tsify + Serialize>(valores: Vec<T>) -> Result<Vec<Ts<T>>, JsValue> {
    valores.into_iter().map(escribir).collect()
}

fn leer_moneda(texto: &str) -> Result<Moneda, JsValue> {
    Moneda::TODAS
        .iter()
        .copied()
        .find(|moneda| format!("{moneda:?}") == texto)
        .ok_or_else(|| entrada_invalida(texto))
}

fn leer_fecha(texto: &str) -> Result<Fecha, JsValue> {
    texto.parse().map_err(lanzar)
}

fn leer_fechas(textos: &[String]) -> Result<Vec<Fecha>, JsValue> {
    textos.iter().map(|texto| leer_fecha(texto)).collect()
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

#[wasm_bindgen]
pub fn corregir_precio(
    suscripcion: Ts<Suscripcion>,
    precio: Ts<PrecioVigente>,
) -> Result<Ts<Suscripcion>, JsValue> {
    let nueva = motor::corregir_precio(&leer(&suscripcion)?, leer(&precio)?);
    escribir(nueva.map_err(lanzar)?)
}

#[wasm_bindgen]
pub fn registrar_cambio_de_precio(
    suscripcion: Ts<Suscripcion>,
    precio: Ts<PrecioVigente>,
) -> Result<Ts<Suscripcion>, JsValue> {
    let nueva = motor::registrar_cambio_de_precio(&leer(&suscripcion)?, leer(&precio)?);
    escribir(nueva.map_err(lanzar)?)
}

#[wasm_bindgen]
pub fn guardar_tasas_de_cobro(
    suscripcion: Ts<Suscripcion>,
    fecha: &str,
    hoy: &str,
    tasas: Vec<Ts<Tasa>>,
) -> Result<Ts<Suscripcion>, JsValue> {
    let nueva = motor::guardar_tasas_de_cobro(
        &leer(&suscripcion)?,
        leer_fecha(fecha)?,
        leer_fecha(hoy)?,
        leer_lista(&tasas)?,
    );
    escribir(nueva.map_err(lanzar)?)
}

#[wasm_bindgen]
pub fn variaciones_de_precio(
    suscripcion: Ts<Suscripcion>,
    hoy: &str,
) -> Result<Ts<VariacionesPrecio>, JsValue> {
    let variaciones = motor::variaciones_de_precio(&leer(&suscripcion)?, leer_fecha(hoy)?);
    escribir(variaciones.map_err(lanzar)?)
}

#[wasm_bindgen]
pub fn desgloses_de_aumento(
    suscripcion: Ts<Suscripcion>,
    #[wasm_bindgen(unchecked_param_type = "Moneda")] moneda: &str,
    hoy: &str,
) -> Result<Ts<DesglosesAumento>, JsValue> {
    let desgloses =
        motor::desgloses_de_aumento(&leer(&suscripcion)?, leer_moneda(moneda)?, leer_fecha(hoy)?);
    escribir(desgloses.map_err(lanzar)?)
}

#[wasm_bindgen]
pub fn registrar_reparto(
    suscripcion: Ts<Suscripcion>,
    reparto: Ts<Reparto>,
) -> Result<Ts<Suscripcion>, JsValue> {
    let nueva = motor::registrar_reparto(&leer(&suscripcion)?, leer(&reparto)?);
    escribir(nueva.map_err(lanzar)?)
}

#[wasm_bindgen]
pub fn dividir_cobro(
    suscripcion: Ts<Suscripcion>,
    fecha: &str,
    costo: Ts<CostoReal>,
) -> Result<Option<Ts<CobroCompartido>>, JsValue> {
    motor::dividir_cobro(&leer(&suscripcion)?, leer_fecha(fecha)?, &leer(&costo)?)
        .map_err(lanzar)?
        .map(escribir)
        .transpose()
}

#[wasm_bindgen]
pub fn registrar_pago(
    cobro: Ts<CobroCompartido>,
    participante_id: &str,
    monto: i64,
) -> Result<Ts<CobroCompartido>, JsValue> {
    let nuevo = motor::registrar_pago(&leer(&cobro)?, participante_id, monto);
    escribir(nuevo.map_err(lanzar)?)
}

#[wasm_bindgen]
pub fn marcar_pagado(
    cobro: Ts<CobroCompartido>,
    participante_id: &str,
) -> Result<Ts<CobroCompartido>, JsValue> {
    let nuevo = motor::marcar_pagado(&leer(&cobro)?, participante_id);
    escribir(nuevo.map_err(lanzar)?)
}

#[wasm_bindgen]
pub fn pagos_pendientes(
    suscripcion: Ts<Suscripcion>,
    cobro: Ts<CobroCompartido>,
) -> Result<Vec<Ts<PagoPendiente>>, JsValue> {
    let pendientes = motor::pagos_pendientes(&leer(&suscripcion)?, &leer(&cobro)?);
    escribir_lista(pendientes.map_err(lanzar)?)
}

#[wasm_bindgen]
pub fn saldos(cobros: Vec<Ts<CobroCompartido>>) -> Result<Vec<Ts<Saldo>>, JsValue> {
    escribir_lista(motor::saldos(&leer_lista(&cobros)?).map_err(lanzar)?)
}

#[wasm_bindgen]
pub fn leer_decimal(texto: &str, separador: char) -> Result<String, JsValue> {
    Ok(motor::leer_decimal(texto, separador)
        .map_err(lanzar)?
        .to_string())
}

#[wasm_bindgen]
pub fn leer_monto(
    texto: &str,
    #[wasm_bindgen(unchecked_param_type = "Moneda")] moneda: &str,
    separador: char,
) -> Result<i64, JsValue> {
    motor::leer_monto(texto, leer_moneda(moneda)?, separador).map_err(lanzar)
}

#[wasm_bindgen]
pub fn importe(
    monto: i64,
    #[wasm_bindgen(unchecked_param_type = "Moneda")] moneda: &str,
) -> Result<String, JsValue> {
    Ok(motor::importe(monto, leer_moneda(moneda)?)
        .map_err(lanzar)?
        .to_string())
}

#[wasm_bindgen]
pub fn agenda(
    suscripciones: Vec<Ts<SuscripcionConCargos>>,
    contexto: Ts<Contexto>,
    meses: u32,
) -> Result<Vec<Ts<MesDeCobros>>, JsValue> {
    escribir_lista(
        motor::agenda(&leer_lista(&suscripciones)?, &leer(&contexto)?, meses).map_err(lanzar)?,
    )
}

#[wasm_bindgen]
pub fn proximo_dia(
    suscripciones: Vec<Ts<SuscripcionConCargos>>,
    contexto: Ts<Contexto>,
) -> Result<Option<Ts<DiaDeCobros>>, JsValue> {
    motor::proximo_dia(&leer_lista(&suscripciones)?, &leer(&contexto)?)
        .map_err(lanzar)?
        .map(escribir)
        .transpose()
}

#[wasm_bindgen]
pub fn proximo_con_costo(
    suscripcion: Ts<SuscripcionConCargos>,
    contexto: Ts<Contexto>,
) -> Result<Option<Ts<CobroConCosto>>, JsValue> {
    motor::proximo_con_costo(&leer(&suscripcion)?, &leer(&contexto)?)
        .map_err(lanzar)?
        .map(escribir)
        .transpose()
}

#[wasm_bindgen]
pub fn resumen_de_gastos(
    suscripciones: Vec<Ts<SuscripcionConCargos>>,
    contexto: Ts<Contexto>,
) -> Result<Ts<ResumenGastos>, JsValue> {
    escribir(
        motor::resumen_de_gastos(&leer_lista(&suscripciones)?, &leer(&contexto)?)
            .map_err(lanzar)?,
    )
}

#[wasm_bindgen]
pub fn precio_actual(
    suscripcion: Ts<Suscripcion>,
    hoy: &str,
) -> Result<Ts<PrecioVigente>, JsValue> {
    escribir(motor::precio_actual(&leer(&suscripcion)?, leer_fecha(hoy)?).map_err(lanzar)?)
}

#[wasm_bindgen]
pub fn corregir_primer_cobro(
    suscripcion: Ts<Suscripcion>,
    fecha: &str,
    ciclo: Ts<Ciclo>,
    divididos: Vec<String>,
) -> Result<Ts<CorreccionDeFecha>, JsValue> {
    escribir(
        motor::corregir_primer_cobro(
            &leer(&suscripcion)?,
            leer_fecha(fecha)?,
            leer(&ciclo)?,
            &leer_fechas(&divididos)?,
        )
        .map_err(lanzar)?,
    )
}

#[wasm_bindgen]
pub fn pausar(
    suscripcion: Ts<Suscripcion>,
    estado: Ts<Estado>,
    hoy: &str,
) -> Result<Ts<Suscripcion>, JsValue> {
    escribir(motor::pausar(&leer(&suscripcion)?, leer(&estado)?, leer_fecha(hoy)?).map_err(lanzar)?)
}

#[wasm_bindgen]
pub fn reconocer_pausa(
    suscripcion: Ts<Suscripcion>,
    divididos: Vec<String>,
    hoy: &str,
) -> Result<Ts<Suscripcion>, JsValue> {
    escribir(
        motor::reconocer_pausa(
            &leer(&suscripcion)?,
            &leer_fechas(&divididos)?,
            leer_fecha(hoy)?,
        )
        .map_err(lanzar)?,
    )
}

#[wasm_bindgen]
pub fn fechas_al_reanudar(suscripcion: Ts<Suscripcion>, hoy: &str) -> Result<Vec<String>, JsValue> {
    Ok(
        motor::fechas_al_reanudar(&leer(&suscripcion)?, leer_fecha(hoy)?)
            .map_err(lanzar)?
            .into_iter()
            .map(String::from)
            .collect(),
    )
}

#[wasm_bindgen]
pub fn reanudar(
    suscripcion: Ts<Suscripcion>,
    otro_dia: Option<String>,
    hoy: &str,
) -> Result<Ts<Suscripcion>, JsValue> {
    let otro_dia = otro_dia.as_deref().map(leer_fecha).transpose()?;
    escribir(motor::reanudar(&leer(&suscripcion)?, otro_dia, leer_fecha(hoy)?).map_err(lanzar)?)
}

#[wasm_bindgen]
pub fn siguientes_con_ciclo(
    suscripcion: Ts<Suscripcion>,
    ciclo: Ts<Ciclo>,
    hoy: &str,
    cantidad: usize,
) -> Result<Vec<String>, JsValue> {
    Ok(motor::siguientes_con_ciclo(
        &leer(&suscripcion)?,
        leer(&ciclo)?,
        leer_fecha(hoy)?,
        cantidad,
    )
    .map_err(lanzar)?
    .into_iter()
    .map(String::from)
    .collect())
}

#[wasm_bindgen]
pub fn leer_porcentaje(texto: &str) -> Result<String, JsValue> {
    motor::leer_porcentaje(texto)
        .map(String::from)
        .map_err(lanzar)
}

#[wasm_bindgen]
pub fn poner_al_dia(
    suscripcion: Ts<Suscripcion>,
    contexto: Ts<Contexto>,
) -> Result<Ts<Suscripcion>, JsValue> {
    escribir(motor::poner_al_dia(&leer(&suscripcion)?, &leer(&contexto)?).map_err(lanzar)?)
}

#[wasm_bindgen]
pub fn dividir_pendientes(
    suscripcion: Ts<SuscripcionConCargos>,
    contexto: Ts<Contexto>,
    divididos: Vec<String>,
) -> Result<Ts<DivisionPendiente>, JsValue> {
    let fechas = leer_fechas(&divididos)?;
    escribir(
        motor::dividir_pendientes(&leer(&suscripcion)?, &leer(&contexto)?, &fechas)
            .map_err(lanzar)?,
    )
}

#[wasm_bindgen]
pub fn validar_suscripciones(
    suscripciones: Vec<Ts<Suscripcion>>,
) -> Result<Vec<Ts<Suscripcion>>, JsValue> {
    let leidas = leer_lista(&suscripciones)?;
    motor::validar_suscripciones(&leidas).map_err(lanzar)?;
    escribir_lista(leidas)
}

fn textos_de(fechas: Vec<Fecha>) -> Vec<String> {
    fechas.into_iter().map(String::from).collect()
}

#[wasm_bindgen]
pub fn ultimo_cobro(suscripcion: Ts<Suscripcion>, hoy: &str) -> Result<Option<Ts<Cobro>>, JsValue> {
    motor::ultimo_cobro(&leer(&suscripcion)?, leer_fecha(hoy)?)
        .map_err(lanzar)?
        .map(escribir)
        .transpose()
}

#[wasm_bindgen]
pub fn siguientes_fechas(
    desde: &str,
    ciclo: Ts<Ciclo>,
    cantidad: usize,
) -> Result<Vec<String>, JsValue> {
    motor::siguientes_fechas(leer_fecha(desde)?, leer(&ciclo)?, cantidad)
        .map(textos_de)
        .map_err(lanzar)
}

#[wasm_bindgen]
pub fn deducir_ciclos(desde: &str, siguiente: &str) -> Result<Vec<Ts<Ciclo>>, JsValue> {
    escribir_lista(
        motor::deducir_ciclos(leer_fecha(desde)?, leer_fecha(siguiente)?).map_err(lanzar)?,
    )
}

#[wasm_bindgen]
pub fn cambiar_ritmo(
    suscripcion: Ts<Suscripcion>,
    ciclo: Ts<Ciclo>,
    hoy: &str,
) -> Result<Ts<Suscripcion>, JsValue> {
    escribir(
        motor::cambiar_ritmo(&leer(&suscripcion)?, leer(&ciclo)?, leer_fecha(hoy)?)
            .map_err(lanzar)?,
    )
}

#[wasm_bindgen]
pub fn opciones_de_ajuste(
    suscripcion: Ts<Suscripcion>,
    real: &str,
    hoy: &str,
) -> Result<Ts<AjusteDeCobro>, JsValue> {
    escribir(
        motor::opciones_de_ajuste(&leer(&suscripcion)?, leer_fecha(real)?, leer_fecha(hoy)?)
            .map_err(lanzar)?,
    )
}

#[wasm_bindgen]
pub fn mover_cobro(
    suscripcion: Ts<Suscripcion>,
    real: &str,
    hoy: &str,
    eleccion: Ts<OpcionDeAjuste>,
) -> Result<Ts<Suscripcion>, JsValue> {
    escribir(
        motor::mover_cobro(
            &leer(&suscripcion)?,
            leer_fecha(real)?,
            leer_fecha(hoy)?,
            &leer(&eleccion)?,
        )
        .map_err(lanzar)?,
    )
}

#[wasm_bindgen]
pub fn cobros_para_calendario(
    suscripciones: Vec<Ts<SuscripcionConCargos>>,
    contexto: Ts<Contexto>,
    meses: u32,
) -> Result<Vec<Ts<CobroDeCalendario>>, JsValue> {
    escribir_lista(
        motor::cobros_para_calendario(&leer_lista(&suscripciones)?, &leer(&contexto)?, meses)
            .map_err(lanzar)?,
    )
}

#[wasm_bindgen]
pub fn avisos_programados(
    suscripciones: Vec<Ts<SuscripcionConCargos>>,
    contexto: Ts<Contexto>,
    dias: u32,
    dias_anticipacion: Vec<u32>,
) -> Result<Vec<Ts<AvisoProgramado>>, JsValue> {
    escribir_lista(
        motor::avisos_programados(
            &leer_lista(&suscripciones)?,
            &leer(&contexto)?,
            dias,
            &dias_anticipacion,
        )
        .map_err(lanzar)?,
    )
}
