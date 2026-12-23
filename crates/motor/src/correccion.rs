use std::collections::HashSet;

use crate::calculo::{fechas_de_calendario, meses_de, paso_en_dias, validar};
use crate::pausas::recortar_pausas;
use crate::{CambioDeFecha, Ciclo, CorreccionDeFecha, ErrorMotor, Fecha, Suscripcion};

const DIAS_DE_UN_MES: i64 = 31;

fn emparejar(anteriores: &[Fecha], nuevas: &[Fecha], ciclo: Ciclo, cercania: i64) -> Vec<Fecha> {
    let mut usadas = HashSet::new();
    let mut destinos: Vec<Option<Fecha>> = vec![None; anteriores.len()];
    let por_mes = meses_de(ciclo).is_some();
    let misma = |antes: Fecha, nueva: Fecha| antes == nueva;
    let mismo_mes =
        |antes: Fecha, nueva: Fecha| por_mes && antes.anio_y_mes() == nueva.anio_y_mes();
    let cercana = |antes: Fecha, nueva: Fecha| antes.dias_hasta(nueva).abs() <= cercania;
    let reglas: [&dyn Fn(Fecha, Fecha) -> bool; 3] = [&misma, &mismo_mes, &cercana];
    for regla in reglas {
        for (antes, destino) in anteriores.iter().zip(&mut destinos) {
            if destino.is_none() {
                *destino = nuevas
                    .iter()
                    .copied()
                    .filter(|nueva| !usadas.contains(nueva) && regla(*antes, *nueva))
                    .min_by_key(|nueva| antes.dias_hasta(*nueva).abs());
                usadas.extend(*destino);
            }
        }
    }
    anteriores
        .iter()
        .zip(destinos)
        .map(|(antes, destino)| destino.unwrap_or(*antes))
        .collect()
}

pub fn corregir_primer_cobro(
    suscripcion: &Suscripcion,
    fecha: Fecha,
    ciclo: Ciclo,
    divididos: &[Fecha],
) -> Result<CorreccionDeFecha, ErrorMotor> {
    let mut nueva = suscripcion.clone();
    nueva.primer_cobro = fecha;
    nueva.ciclo = ciclo;
    nueva.calendarios.clear();
    if let Some(primero) = nueva.precios.first_mut() {
        primero.desde = primero.desde.min(fecha);
    }
    validar(&nueva)?;
    let mut anteriores: Vec<Fecha> = suscripcion
        .tasas_de_cobros
        .iter()
        .map(|guardadas| guardadas.fecha)
        .chain(divididos.iter().copied())
        .collect();
    anteriores.sort_unstable();
    anteriores.dedup();
    let (Some(primera), Some(ultima)) = (anteriores.first(), anteriores.last()) else {
        return Ok(CorreccionDeFecha {
            suscripcion: nueva,
            fechas: Vec::new(),
        });
    };
    let cercania = meses_de(ciclo).map_or_else(
        || paso_en_dias(ciclo) / 2,
        |meses| meses.saturating_mul(DIAS_DE_UN_MES / 2),
    );
    let margen = cercania.max(DIAS_DE_UN_MES);
    let desde = primera.sumar_dias(-margen).unwrap_or(*primera);
    let hasta = ultima.sumar_dias(margen).unwrap_or(*ultima);
    let candidatas: Vec<Fecha> = fechas_de_calendario(&nueva, desde)?
        .take_while(|candidata| *candidata <= hasta)
        .collect();
    let destinos = emparejar(&anteriores, &candidatas, ciclo, cercania);
    let fechas: Vec<CambioDeFecha> = anteriores
        .iter()
        .zip(destinos)
        .filter(|(antes, despues)| *antes != despues)
        .map(|(antes, despues)| CambioDeFecha {
            antes: *antes,
            despues,
        })
        .collect();
    for guardadas in &mut nueva.tasas_de_cobros {
        if let Some(cambio) = fechas.iter().find(|cambio| cambio.antes == guardadas.fecha) {
            guardadas.fecha = cambio.despues;
        }
    }
    nueva
        .tasas_de_cobros
        .sort_by_key(|guardadas| guardadas.fecha);
    for cambio in &fechas {
        recortar_pausas(&mut nueva.pausas, cambio.antes, cambio.despues);
    }
    validar(&nueva)?;
    Ok(CorreccionDeFecha {
        suscripcion: nueva,
        fechas,
    })
}
