use jiff::civil::Date;
use serde::Deserialize;
use worker::wasm_bindgen::JsValue;
use worker::{D1Database, D1PreparedStatement, D1Result, Error, Result};

use crate::horario::{DIA, sumar_dias};
use crate::validacion::Lista;

const DIAS_SIN_USO: i64 = 90;
const DIAS_DE_CONSUMO: i64 = 62;

pub struct Base(D1Database);

#[derive(Deserialize)]
pub struct Persona {
    pub id: String,
    pub confirmada: Option<f64>,
}

#[derive(Deserialize)]
pub struct Solicitud {
    pub id: String,
    pub correo: String,
}

#[derive(Deserialize)]
pub struct Cupo {
    pub hoy: i64,
    pub mes: i64,
    pub pendientes: i64,
    pub pico: i64,
}

#[derive(Deserialize)]
pub struct Envio {
    pub persona_id: String,
    pub correo: String,
    pub dia: String,
    pub servicios: String,
}

pub struct Nueva<'a> {
    pub id: &'a str,
    pub correo: &'a str,
    pub clave: &'a str,
    pub confirmacion: &'a str,
    pub baja: &'a str,
}

#[derive(Clone, Copy)]
pub struct Topes {
    pub diario: i64,
    pub mensual: i64,
}

pub struct Inicio {
    pub zonas: Vec<String>,
    pub confirmaciones: Vec<Solicitud>,
}

pub struct Limites<'a> {
    pub buzon: &'a str,
    pub por_correo: i64,
    pub topes: Topes,
}

pub enum Alta {
    Enviar,
    Retener,
    SinCupo,
}

#[derive(Deserialize)]
struct Fila<T> {
    valor: T,
}

fn texto(valor: &str) -> JsValue {
    JsValue::from_str(valor)
}

fn numero(valor: i64) -> JsValue {
    JsValue::from_f64(valor as f64)
}

fn dia(fecha: Date) -> JsValue {
    texto(&fecha.to_string())
}

fn valores<T: for<'a> Deserialize<'a>>(resultado: Option<&D1Result>) -> Result<Vec<T>> {
    let filas: Vec<Fila<T>> = filas(resultado)?;
    Ok(filas.into_iter().map(|fila| fila.valor).collect())
}

fn filas<T: for<'a> Deserialize<'a>>(resultado: Option<&D1Result>) -> Result<Vec<T>> {
    resultado.map_or_else(|| Ok(Vec::new()), D1Result::results)
}

const CONTAR: &str = "INSERT INTO limites (huella, cuenta, vence)
     SELECT ?1, 1, ?2 + ?3 WHERE ?4 IS NULL OR EXISTS (
       SELECT 1 FROM personas
       WHERE clave = ?4 AND (confirmada IS NOT NULL OR creada > ?2 - ?3))
     ON CONFLICT (huella) DO UPDATE SET
       cuenta = CASE WHEN vence <= ?2 THEN 1 ELSE cuenta + 1 END,
       vence = CASE WHEN vence <= ?2 THEN excluded.vence ELSE vence END
     RETURNING cuenta AS valor";

const CUPO: &str = "SELECT
     (SELECT COALESCE(SUM(enviados), 0) FROM consumo WHERE dia = ?1) AS hoy,
     (SELECT COALESCE(SUM(enviados), 0) FROM consumo WHERE dia >= ?2) AS mes,
     (SELECT COUNT(DISTINCT a.persona_id) FROM avisos a
       WHERE a.fecha = ?1 AND NOT EXISTS (
         SELECT 1 FROM envios e
         WHERE e.persona_id = a.persona_id AND e.dia = a.fecha
           AND e.estado <> 'pendiente')) AS pendientes,
     COALESCE((SELECT MAX(personas) FROM (
       SELECT COUNT(DISTINCT persona_id) AS personas FROM avisos
       WHERE fecha >= ?1 GROUP BY fecha)), 0) AS pico";

const LEER_LOTE: &str = "SELECT e.persona_id, p.correo, e.dia, e.servicios FROM envios e
     JOIN personas p ON p.id = e.persona_id
     WHERE e.lote = ?1 AND e.estado = 'pendiente' AND e.servicios IS NOT NULL
     ORDER BY e.persona_id, e.dia";

impl Base {
    pub fn nueva(base: D1Database) -> Self {
        Self(base)
    }

    fn orden(&self, sql: &str, valores: &[JsValue]) -> Result<D1PreparedStatement> {
        self.0.prepare(sql).bind(valores)
    }

    async fn primera<T: for<'a> Deserialize<'a>>(
        &self,
        sql: &str,
        valores: &[JsValue],
    ) -> Result<Option<T>> {
        self.orden(sql, valores)?.first(None).await
    }

    async fn ejecutar(&self, sql: &str, valores: &[JsValue]) -> Result<usize> {
        let resultado = self.orden(sql, valores)?.run().await?;
        Ok(resultado
            .meta()?
            .and_then(|datos| datos.changes)
            .unwrap_or(0))
    }

    fn contar(&self, huella: &str, ahora: i64, clave: JsValue) -> Result<D1PreparedStatement> {
        self.orden(CONTAR, &[texto(huella), numero(ahora), numero(DIA), clave])
    }

    pub async fn contar_origen(&self, huella: &str, hoy: Date, ahora: i64) -> Result<(i64, Cupo)> {
        let resultados = self
            .0
            .batch(vec![
                self.contar(huella, ahora, JsValue::NULL)?,
                self.orden(CUPO, &[dia(hoy), dia(hoy.first_of_month())])?,
            ])
            .await?;
        let cuenta = valores(resultados.first())?.pop().unwrap_or(i64::MAX);
        let cupo = filas(resultados.get(1))?.pop().ok_or(Error::BadEncoding)?;
        Ok((cuenta, cupo))
    }

    pub async fn liberar(&self, hoy: Date, cantidad: i64) -> Result<usize> {
        self.ejecutar(
            "UPDATE consumo SET enviados = MAX(0, enviados - ?2) WHERE dia = ?1",
            &[dia(hoy), numero(cantidad)],
        )
        .await
    }

    pub async fn agotar(&self, hoy: Date, limite: i64) -> Result<usize> {
        self.ejecutar(
            "INSERT INTO consumo (dia, enviados) VALUES (?1, ?2)
             ON CONFLICT (dia) DO UPDATE SET enviados = MAX(enviados, excluded.enviados)",
            &[dia(hoy), numero(limite)],
        )
        .await
    }

    pub async fn registrar(
        &self,
        nueva: &Nueva<'_>,
        lista: &Lista,
        limites: &Limites<'_>,
        hoy: Date,
        ahora: i64,
    ) -> Result<Alta> {
        let id = texto(nueva.id);
        let (buzon, por_correo) = (texto(limites.buzon), numero(limites.por_correo));
        let resultados = self
            .0
            .batch(vec![
                self.contar(limites.buzon, ahora, JsValue::NULL)?,
                self.orden(
                    "INSERT INTO consumo (dia, enviados)
                     SELECT ?1, 1
                     WHERE (SELECT cuenta FROM limites WHERE huella = ?5) <= ?6
                       AND (SELECT COALESCE(SUM(enviados), 0) FROM consumo WHERE dia = ?1) < ?3
                       AND (SELECT COALESCE(SUM(enviados), 0) FROM consumo WHERE dia >= ?2) < ?4
                     ON CONFLICT (dia) DO UPDATE SET enviados = enviados + excluded.enviados
                     RETURNING enviados AS valor",
                    &[
                        dia(hoy),
                        dia(hoy.first_of_month()),
                        numero(limites.topes.diario),
                        numero(limites.topes.mensual),
                        buzon.clone(),
                        por_correo.clone(),
                    ],
                )?,
                self.orden(
                    "INSERT INTO personas
                       (id, correo, zona, clave, confirmacion, envio, creada, actualizada)
                     SELECT ?1, ?2, ?3, ?4, ?5,
                       CASE WHEN cuenta <= ?8 THEN 'por_enviar' ELSE 'retenido' END, ?6, ?6
                     FROM limites WHERE huella = ?7",
                    &[
                        id.clone(),
                        texto(nueva.correo),
                        texto(&lista.zona),
                        texto(nueva.clave),
                        texto(nueva.confirmacion),
                        numero(ahora),
                        buzon,
                        por_correo,
                    ],
                )?,
                self.orden(
                    "INSERT INTO bajas (clave, persona_id) VALUES (?1, ?2)",
                    &[texto(nueva.baja), id.clone()],
                )?,
                self.agregar_avisos(id, lista)?,
            ])
            .await?;
        let cuenta: i64 = valores(resultados.first())?.pop().unwrap_or(i64::MAX);
        if cuenta > limites.por_correo {
            return Ok(Alta::Retener);
        }
        if valores::<i64>(resultados.get(1))?.is_empty() {
            self.borrar(nueva.id).await?;
            return Ok(Alta::SinCupo);
        }
        Ok(Alta::Enviar)
    }

    fn agregar_avisos(&self, id: JsValue, lista: &Lista) -> Result<D1PreparedStatement> {
        self.orden(
            "INSERT OR IGNORE INTO avisos (persona_id, fecha, servicio)
             SELECT ?1, value ->> '$.fecha', value ->> '$.servicio' FROM json_each(?2)",
            &[id, texto(&serde_json::to_string(&lista.avisos)?)],
        )
    }

    fn persona(&self, clave: &str, ahora: i64) -> Result<D1PreparedStatement> {
        self.orden(
            "SELECT id, confirmada FROM personas
             WHERE clave = ?1 AND (confirmada IS NOT NULL OR creada > ?2)",
            &[texto(clave), numero(ahora - DIA)],
        )
    }

    pub async fn persona_con_clave(&self, clave: &str, ahora: i64) -> Result<Option<Persona>> {
        self.persona(clave, ahora)?.first(None).await
    }

    pub async fn persona_que_cambia(
        &self,
        clave: &str,
        huella: &str,
        ahora: i64,
    ) -> Result<Option<(Persona, i64)>> {
        let resultados = self
            .0
            .batch(vec![
                self.persona(clave, ahora)?,
                self.contar(huella, ahora, texto(clave))?,
            ])
            .await?;
        let persona = filas(resultados.first())?.pop();
        let cuenta = valores(resultados.get(1))?.pop().unwrap_or(i64::MAX);
        Ok(persona.map(|persona| (persona, cuenta)))
    }

    pub async fn cambiar_lista(&self, id: &str, lista: &Lista, ahora: i64) -> Result<()> {
        let avisos = texto(&serde_json::to_string(&lista.avisos)?);
        let id = texto(id);
        self.0
            .batch(vec![
                self.orden(
                    "UPDATE personas SET zona = ?2, actualizada = ?3 WHERE id = ?1",
                    &[id.clone(), texto(&lista.zona), numero(ahora)],
                )?,
                self.orden(
                    "DELETE FROM avisos WHERE persona_id = ?1 AND (fecha, servicio) NOT IN (
                       SELECT value ->> '$.fecha', value ->> '$.servicio' FROM json_each(?2))",
                    &[id.clone(), avisos],
                )?,
                self.agregar_avisos(id, lista)?,
            ])
            .await?;
        Ok(())
    }

    pub async fn confirmar(&self, huella: &str, ahora: i64) -> Result<bool> {
        let solicitud: Option<Solicitud> = self
            .primera(
                "SELECT id, correo FROM personas
                 WHERE confirmacion = ?1 AND confirmada IS NULL AND creada > ?2",
                &[texto(huella), numero(ahora - DIA)],
            )
            .await?;
        let Some(Solicitud { id, correo }) = solicitud else {
            return Ok(false);
        };
        let anterior: Option<Fila<String>> = self
            .primera(
                "SELECT id AS valor FROM personas WHERE correo = ?1 AND confirmada IS NOT NULL",
                &[texto(&correo)],
            )
            .await?;
        let (id, correo, momento) = (texto(&id), texto(&correo), numero(ahora));
        let ordenes = match anterior {
            None => vec![
                self.orden(
                    "UPDATE personas SET confirmada = ?2, actualizada = ?2, confirmacion = NULL
                     WHERE id = ?1 AND confirmada IS NULL",
                    &[id.clone(), momento],
                )?,
                self.orden(
                    "DELETE FROM personas WHERE correo = ?2 AND confirmada IS NULL AND id <> ?1",
                    &[id, correo],
                )?,
            ],
            Some(Fila { valor }) => {
                let actual = texto(&valor);
                let ambas = [actual.clone(), id.clone()];
                vec![
                    self.orden(
                        "DELETE FROM avisos WHERE persona_id = ?1
                           AND EXISTS (SELECT 1 FROM personas WHERE id = ?2)",
                        &ambas,
                    )?,
                    self.orden(
                        "UPDATE personas SET
                           zona = (SELECT zona FROM personas WHERE id = ?2),
                           clave = (SELECT clave FROM personas WHERE id = ?2),
                           actualizada = ?3
                         WHERE id = ?1 AND EXISTS (SELECT 1 FROM personas WHERE id = ?2)",
                        &[actual, id, momento],
                    )?,
                    self.orden(
                        "UPDATE avisos SET persona_id = ?1 WHERE persona_id = ?2",
                        &ambas,
                    )?,
                    self.orden(
                        "UPDATE bajas SET persona_id = ?1 WHERE persona_id = ?2",
                        &ambas,
                    )?,
                    self.orden(
                        "DELETE FROM personas WHERE correo = ?1 AND confirmada IS NULL",
                        &[correo],
                    )?,
                ]
            }
        };
        self.0.batch(ordenes).await?;
        Ok(true)
    }

    pub async fn dar_de_baja(&self, huella: &str) -> Result<()> {
        let persona: Option<Fila<String>> = self
            .primera(
                "SELECT persona_id AS valor FROM bajas WHERE clave = ?1",
                &[texto(huella)],
            )
            .await?;
        match persona {
            Some(Fila { valor }) => self.borrar(&valor).await,
            None => Ok(()),
        }
    }

    pub async fn borrar(&self, id: &str) -> Result<()> {
        self.ejecutar(
            "DELETE FROM personas WHERE id = ?1 OR correo = (
               SELECT correo FROM personas WHERE id = ?1 AND confirmada IS NOT NULL)",
            &[texto(id)],
        )
        .await
        .map(|_| ())
    }

    pub async fn iniciar(
        &self,
        ahora: i64,
        hoy: Date,
        margen: i64,
        cantidad: i64,
    ) -> Result<Inicio> {
        let hace = |dias: i64| dia(sumar_dias(hoy, -dias).unwrap_or(Date::MIN));
        let resultados = self
            .0
            .batch(vec![
                self.orden(
                    "SELECT DISTINCT zona AS valor FROM personas WHERE confirmada IS NOT NULL",
                    &[],
                )?,
                self.orden(
                    "SELECT id, correo FROM personas
                     WHERE confirmada IS NULL AND envio = 'por_enviar'
                       AND creada > ?1 AND creada <= ?2
                     ORDER BY creada LIMIT ?3",
                    &[
                        numero(ahora - DIA),
                        numero(ahora - margen),
                        numero(cantidad),
                    ],
                )?,
                self.orden(
                    "DELETE FROM personas WHERE confirmada IS NULL AND creada <= ?1",
                    &[numero(ahora - DIA)],
                )?,
                self.orden(
                    "DELETE FROM personas WHERE confirmada IS NOT NULL AND actualizada <= ?1",
                    &[numero(ahora - DIAS_SIN_USO * DIA)],
                )?,
                self.orden("DELETE FROM avisos WHERE fecha < ?1", &[hace(1)])?,
                self.orden("DELETE FROM envios WHERE dia < ?1", &[hace(2)])?,
                self.orden("DELETE FROM limites WHERE vence <= ?1", &[numero(ahora)])?,
                self.orden(
                    "DELETE FROM consumo WHERE dia < ?1",
                    &[hace(DIAS_DE_CONSUMO)],
                )?,
            ])
            .await?;
        Ok(Inicio {
            zonas: valores(resultados.first())?,
            confirmaciones: filas(resultados.get(1))?,
        })
    }

    pub async fn anotar_confirmacion(&self, id: &str, enviada: bool) -> Result<usize> {
        let envio = if enviada { "enviado" } else { "retenido" };
        self.ejecutar(
            "UPDATE personas SET envio = ?2 WHERE id = ?1",
            &[texto(id), texto(envio)],
        )
        .await
    }

    pub async fn preparar_envios(&self, mananas: &str) -> Result<Vec<String>> {
        let resultados = self
            .0
            .batch(vec![
                self.orden(
                    "INSERT OR IGNORE INTO envios (persona_id, dia, servicios, estado)
                     SELECT a.persona_id, a.fecha,
                       json_group_array(a.servicio ORDER BY a.servicio), 'pendiente'
                     FROM json_each(?1) m
                     JOIN personas p ON p.zona = m.value ->> '$.zona' AND p.confirmada IS NOT NULL
                     JOIN avisos a ON a.persona_id = p.id AND a.fecha = m.value ->> '$.dia'
                     GROUP BY a.persona_id, a.fecha",
                    &[texto(mananas)],
                )?,
                self.orden(
                    "SELECT DISTINCT e.lote AS valor FROM envios e
                     JOIN personas p ON p.id = e.persona_id
                     JOIN json_each(?1) m
                       ON p.zona = m.value ->> '$.zona' AND e.dia = m.value ->> '$.dia'
                     WHERE e.estado = 'pendiente' AND e.lote IS NOT NULL",
                    &[texto(mananas)],
                )?,
            ])
            .await?;
        valores(resultados.get(1))
    }

    pub async fn formar_lote(
        &self,
        lote: &str,
        mananas: &str,
        hoy: Date,
        cantidad: i64,
        topes: &Topes,
    ) -> Result<Vec<Envio>> {
        let resultados = self
            .0
            .batch(vec![
                self.orden(
                    "UPDATE envios SET lote = ?1
                     WHERE estado = 'pendiente' AND lote IS NULL AND (persona_id, dia) IN (
                       SELECT e.persona_id, e.dia FROM envios e
                       JOIN personas p ON p.id = e.persona_id
                       JOIN json_each(?2) m
                         ON p.zona = m.value ->> '$.zona' AND e.dia = m.value ->> '$.dia'
                       WHERE e.estado = 'pendiente' AND e.lote IS NULL
                       ORDER BY e.persona_id
                       LIMIT (SELECT MAX(0, MIN(?3,
                         ?6 - (SELECT COALESCE(SUM(enviados), 0) FROM consumo WHERE dia = ?4),
                         ?7 - (SELECT COALESCE(SUM(enviados), 0) FROM consumo WHERE dia >= ?5)))))",
                    &[
                        texto(lote),
                        texto(mananas),
                        numero(cantidad),
                        dia(hoy),
                        dia(hoy.first_of_month()),
                        numero(topes.diario),
                        numero(topes.mensual),
                    ],
                )?,
                self.orden(
                    "INSERT INTO consumo (dia, enviados)
                     SELECT ?2, COUNT(*) FROM envios WHERE lote = ?1 HAVING COUNT(*) > 0
                     ON CONFLICT (dia) DO UPDATE SET enviados = enviados + excluded.enviados",
                    &[texto(lote), dia(hoy)],
                )?,
                self.orden(LEER_LOTE, &[texto(lote)])?,
            ])
            .await?;
        filas(resultados.get(2))
    }

    pub async fn leer_lote(&self, lote: &str) -> Result<Vec<Envio>> {
        self.orden(LEER_LOTE, &[texto(lote)])?
            .all()
            .await?
            .results()
    }

    pub async fn cerrar_lote(&self, lote: &str, enviado: bool) -> Result<usize> {
        let estado = if enviado { "enviado" } else { "fallido" };
        self.ejecutar(
            "UPDATE envios SET estado = ?2, servicios = NULL
             WHERE lote = ?1 AND estado = 'pendiente'",
            &[texto(lote), texto(estado)],
        )
        .await
    }

    pub async fn soltar_lote(&self, lote: &str) -> Result<usize> {
        self.ejecutar(
            "UPDATE envios SET lote = NULL WHERE lote = ?1 AND estado = 'pendiente'",
            &[texto(lote)],
        )
        .await
    }

    pub async fn separar_lote(&self, lote: &str, nuevo: &str, personas: &[&str]) -> Result<usize> {
        self.ejecutar(
            "UPDATE envios SET lote = ?2
             WHERE lote = ?1 AND persona_id IN (SELECT value FROM json_each(?3))",
            &[
                texto(lote),
                texto(nuevo),
                texto(&serde_json::to_string(personas)?),
            ],
        )
        .await
    }
}
