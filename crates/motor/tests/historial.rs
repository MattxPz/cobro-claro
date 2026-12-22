mod comun;

use comun::{fecha, precio, suscripcion};
use motor::{
    Ciclo, DesgloseAumento, ErrorMotor, Fecha, Moneda, PrecioVigente, Suscripcion, Tasa,
    VariacionPrecio, cobros_entre, corregir_precio, desgloses_de_aumento, guardar_tasas_de_cobro,
    pruebas_por_terminar, registrar_cambio_de_precio, totales_del_mes, variaciones_de_precio,
};
use proptest::prelude::*;

const HOY: &str = "2026-12-22";

fn con_precios(precios: &[(&str, i64, Moneda)]) -> Suscripcion {
    let mut s = suscripcion("a", Ciclo::Mensual, precios[0].0);
    s.precios = precios
        .iter()
        .map(|&(desde, monto, moneda)| precio(desde, monto, moneda))
        .collect();
    s
}

fn tasa(moneda: Moneda, por_dolar: &str) -> Tasa {
    Tasa {
        moneda,
        por_dolar: por_dolar.parse().unwrap(),
        cargos_incluidos: Vec::new(),
    }
}

fn con_tasa(s: &Suscripcion, dia: &str, por_dolar: &str) -> Suscripcion {
    guardar_tasas_de_cobro(
        s,
        fecha(dia),
        fecha(HOY),
        vec![tasa(Moneda::COP, por_dolar)],
    )
    .unwrap()
}

fn montos(s: &Suscripcion, desde: &str, hasta: &str) -> Vec<i64> {
    cobros_entre(std::slice::from_ref(s), fecha(desde), fecha(hasta))
        .unwrap()
        .iter()
        .map(|cobro| cobro.monto)
        .collect()
}

fn resumen(variacion: &VariacionPrecio) -> Option<(i64, Option<String>)> {
    match variacion {
        VariacionPrecio::Comparable {
            diferencia,
            porcentaje,
            ..
        } => Some((*diferencia, porcentaje.map(|p| p.to_string()))),
        _ => None,
    }
}

fn partes(desglose: &DesgloseAumento) -> Option<(i64, i64, i64)> {
    match desglose {
        DesgloseAumento::Comparable {
            aumento,
            por_servicio,
            por_tipo_de_cambio,
            ..
        } => Some((*aumento, *por_servicio, *por_tipo_de_cambio)),
        _ => None,
    }
}

#[test]
fn cada_cobro_usa_el_precio_vigente_ese_dia() {
    let s = con_precios(&[
        ("2026-01-15", 1_000, Moneda::USD),
        ("2026-03-15", 1_200, Moneda::USD),
        ("2026-04-16", 900, Moneda::USD),
    ]);
    assert_eq!(
        montos(&s, "2026-01-01", "2026-05-31"),
        [1_000, 1_000, 1_200, 1_200, 900],
    );
}

#[test]
fn corregir_reemplaza_y_registrar_agrega() {
    let s = con_precios(&[("2026-01-15", 1_000, Moneda::USD)]);
    let corregida = corregir_precio(&s, precio("2026-01-15", 1_100, Moneda::USD)).unwrap();
    assert_eq!(
        corregida.precios,
        [precio("2026-01-15", 1_100, Moneda::USD)]
    );
    let tercero = registrar_cambio_de_precio(&s, precio("2026-06-01", 1_500, Moneda::USD)).unwrap();
    let segundo =
        registrar_cambio_de_precio(&tercero, precio("2026-03-01", 1_300, Moneda::USD)).unwrap();
    let guardados: Vec<_> = segundo.precios.iter().map(|p| p.monto).collect();
    assert_eq!(guardados, [1_000, 1_300, 1_500]);
    assert_eq!(s.precios.len(), 1);
}

#[test]
fn ediciones_de_precio_invalidas() {
    let s = con_precios(&[("2026-01-15", 1_000, Moneda::USD)]);
    let nuevo = precio("2026-02-01", 1_100, Moneda::USD);
    assert_eq!(
        corregir_precio(&s, nuevo),
        Err(ErrorMotor::PrecioInexistente { desde: nuevo.desde }),
    );
    let repetido = precio("2026-01-15", 1_100, Moneda::USD);
    assert_eq!(
        registrar_cambio_de_precio(&s, repetido),
        Err(ErrorMotor::PrecioYaRegistrado {
            desde: repetido.desde
        }),
    );
    assert!(matches!(
        registrar_cambio_de_precio(&s, precio("2026-02-01", -1, Moneda::USD)),
        Err(ErrorMotor::PrecioNegativo { .. }),
    ));
}

#[test]
fn historiales_incompletos_o_desordenados() {
    let hoy = fecha(HOY);
    let mut s = con_precios(&[
        ("2026-01-15", 1_000, Moneda::USD),
        ("2026-03-15", 1_200, Moneda::USD),
    ]);
    s.precios.reverse();
    assert!(matches!(
        variaciones_de_precio(&s, hoy),
        Err(ErrorMotor::PreciosDesordenados { .. }),
    ));
    s.precios.truncate(1);
    assert!(matches!(
        variaciones_de_precio(&s, hoy),
        Err(ErrorMotor::SinPrecioInicial { .. }),
    ));
    s.precios.clear();
    assert!(matches!(
        cobros_entre(&[s], hoy, hoy),
        Err(ErrorMotor::SinPrecioInicial { .. }),
    ));
}

#[test]
fn varios_aumentos_en_un_anio() {
    let s = con_precios(&[
        ("2025-01-10", 1_000, Moneda::USD),
        ("2026-02-10", 1_100, Moneda::USD),
        ("2026-06-10", 1_200, Moneda::USD),
        ("2026-10-10", 1_500, Moneda::USD),
        ("2027-01-10", 9_900, Moneda::USD),
    ]);
    let v = variaciones_de_precio(&s, fecha(HOY)).unwrap();
    assert_eq!(
        resumen(&v.desde_anterior),
        Some((300, Some("25.00".to_owned()))),
    );
    assert_eq!(
        resumen(&v.ultimos_12_meses),
        Some((500, Some("50.00".to_owned()))),
    );
}

#[test]
fn bajada_de_precio() {
    let s = con_precios(&[
        ("2025-01-10", 1_500, Moneda::USD),
        ("2026-02-10", 1_000, Moneda::USD),
    ]);
    let s = con_tasa(&s, "2026-01-10", "4000");
    let s = con_tasa(&s, "2026-12-10", "4000");
    let v = variaciones_de_precio(&s, fecha(HOY)).unwrap();
    assert_eq!(
        resumen(&v.desde_anterior),
        Some((-500, Some("-33.33".to_owned()))),
    );
    let d = desgloses_de_aumento(&s, Moneda::COP, fecha(HOY)).unwrap();
    assert_eq!(partes(&d.desde_anterior), Some((-2_000_000, -2_000_000, 0)));
}

#[test]
fn sin_historial_suficiente_no_hay_datos() {
    let unico = con_precios(&[("2026-06-10", 1_000, Moneda::USD)]);
    let v = variaciones_de_precio(&unico, fecha(HOY)).unwrap();
    assert_eq!(v.desde_anterior, VariacionPrecio::SinDatos);
    assert_eq!(v.ultimos_12_meses, VariacionPrecio::SinDatos);
    let antes = variaciones_de_precio(&unico, fecha("2026-01-01")).unwrap();
    assert_eq!(antes.desde_anterior, VariacionPrecio::SinDatos);
    let d = desgloses_de_aumento(&unico, Moneda::USD, fecha(HOY)).unwrap();
    assert_eq!(d.desde_anterior, DesgloseAumento::SinDatos);
    assert_eq!(d.ultimos_12_meses, DesgloseAumento::SinDatos);
}

#[test]
fn un_precio_estable_todo_el_anio_varia_cero() {
    let s = con_precios(&[("2025-01-10", 1_000, Moneda::USD)]);
    let v = variaciones_de_precio(&s, fecha(HOY)).unwrap();
    assert_eq!(v.desde_anterior, VariacionPrecio::SinDatos);
    assert_eq!(
        resumen(&v.ultimos_12_meses),
        Some((0, Some("0.00".to_owned()))),
    );
}

#[test]
fn desde_un_precio_gratis_no_hay_porcentaje() {
    let s = con_precios(&[
        ("2026-01-10", 0, Moneda::USD),
        ("2026-06-10", 1_000, Moneda::USD),
    ]);
    let v = variaciones_de_precio(&s, fecha(HOY)).unwrap();
    assert_eq!(resumen(&v.desde_anterior), Some((1_000, None)));
}

#[test]
fn un_cambio_de_moneda_no_es_comparable() {
    let s = con_precios(&[
        ("2025-01-10", 1_000, Moneda::USD),
        ("2026-06-10", 4_500_000, Moneda::COP),
    ]);
    let v = variaciones_de_precio(&s, fecha(HOY)).unwrap();
    let esperado = VariacionPrecio::NoComparables {
        anterior: s.precios[0],
        actual: s.precios[1],
    };
    assert_eq!(v.desde_anterior, esperado);
    assert_eq!(v.ultimos_12_meses, esperado);
    let d = desgloses_de_aumento(&s, Moneda::COP, fecha(HOY)).unwrap();
    assert_eq!(
        d.desde_anterior,
        DesgloseAumento::NoComparables {
            moneda_anterior: Moneda::USD,
            moneda_actual: Moneda::COP,
        },
    );
    let totales = totales_del_mes(&[s], 2026, 6).unwrap();
    assert_eq!(totales.len(), 1);
    assert_eq!(totales[0].moneda, Moneda::COP);
}

#[test]
fn el_aumento_se_separa_entre_servicio_y_tipo_de_cambio() {
    let s = con_precios(&[
        ("2025-01-10", 1_000, Moneda::USD),
        ("2026-06-10", 1_200, Moneda::USD),
    ]);
    let s = con_tasa(&s, "2025-12-10", "3800");
    let s = con_tasa(&s, "2026-05-10", "4000");
    let s = con_tasa(&s, "2026-12-10", "4200");
    let d = desgloses_de_aumento(&s, Moneda::COP, fecha(HOY)).unwrap();
    assert_eq!(
        d.desde_anterior,
        DesgloseAumento::Comparable {
            moneda: Moneda::COP,
            cobro_anterior: fecha("2026-05-10"),
            cobro_actual: fecha("2026-12-10"),
            monto_anterior: 4_000_000,
            monto_actual: 5_040_000,
            aumento: 1_040_000,
            por_servicio: 820_000,
            por_tipo_de_cambio: 220_000,
        },
    );
    assert_eq!(
        partes(&d.ultimos_12_meses),
        Some((1_240_000, 800_000, 440_000)),
    );
}

#[test]
fn si_solo_cambia_el_dolar_el_servicio_no_causa_nada() {
    let s = con_precios(&[("2025-01-10", 999, Moneda::USD)]);
    let s = con_tasa(&s, "2025-12-10", "3987.654321");
    let s = con_tasa(&s, "2026-12-10", "4123.456789");
    let d = desgloses_de_aumento(&s, Moneda::COP, fecha(HOY)).unwrap();
    let (aumento, por_servicio, por_cambio) = partes(&d.ultimos_12_meses).unwrap();
    assert_eq!((por_servicio, por_cambio), (0, aumento));
}

#[test]
fn sin_la_tasa_de_un_cobro_no_hay_desglose() {
    let s = con_precios(&[("2025-01-10", 1_000, Moneda::USD)]);
    let s = con_tasa(&s, "2026-12-10", "4200");
    let d = desgloses_de_aumento(&s, Moneda::COP, fecha(HOY)).unwrap();
    assert_eq!(d.ultimos_12_meses, DesgloseAumento::SinDatos);
}

#[test]
fn las_tasas_solo_se_guardan_en_cobros_pasados() {
    let s = con_precios(&[("2026-01-10", 1_000, Moneda::USD)]);
    let guardar = |dia, por_dolar| {
        guardar_tasas_de_cobro(
            &s,
            fecha(dia),
            fecha(HOY),
            vec![tasa(Moneda::COP, por_dolar)],
        )
    };
    assert_eq!(
        guardar("2026-12-11", "4000"),
        Err(ErrorMotor::CobroInexistente {
            fecha: fecha("2026-12-11")
        }),
    );
    assert_eq!(
        guardar("2027-01-10", "4000"),
        Err(ErrorMotor::CobroFuturo {
            fecha: fecha("2027-01-10")
        }),
    );
    assert_eq!(
        guardar("2026-12-10", "0"),
        Err(ErrorMotor::TasaInvalida {
            moneda: Moneda::COP
        }),
    );
    let s = con_tasa(&con_tasa(&s, "2026-12-10", "4000"), "2026-12-10", "4100");
    let dia = fecha("2026-12-10");
    let cobros = cobros_entre(&[s], dia, dia).unwrap();
    assert_eq!(cobros[0].tasas, [tasa(Moneda::COP, "4100")]);
}

#[test]
fn el_prorrateo_usa_el_precio_del_ultimo_cobro() {
    let mut s = con_precios(&[
        ("2025-03-10", 12_000, Moneda::USD),
        ("2026-06-10", 24_000, Moneda::USD),
    ]);
    s.ciclo = Ciclo::Anual;
    let prorrateado =
        |anio, mes| totales_del_mes(std::slice::from_ref(&s), anio, mes).unwrap()[0].prorrateado;
    assert_eq!(prorrateado(2026, 12), 1_000);
    assert_eq!(prorrateado(2027, 3), 2_000);
}

#[test]
fn la_prueba_gratis_anuncia_el_precio_de_su_primer_cobro() {
    let mut s = con_precios(&[
        ("2026-12-01", 0, Moneda::USD),
        ("2026-12-24", 1_500, Moneda::USD),
    ]);
    s.primer_cobro = fecha("2026-12-24");
    s.empezo_como_prueba = true;
    assert_eq!(
        pruebas_por_terminar(&[s], fecha(HOY), 7).unwrap()[0].monto,
        1_500,
    );
}

proptest! {
    #[test]
    fn las_dos_causas_suman_el_aumento(
        anterior in 0_i64..1_000_000_000,
        actual in 0_i64..1_000_000_000,
        tasas_por_dolar in prop::array::uniform4(1_u64..1_000_000_000),
        (origen, destino) in prop_oneof![
            Just((Moneda::USD, Moneda::COP)),
            Just((Moneda::BRL, Moneda::CLP)),
            Just((Moneda::CLP, Moneda::ARS)),
            Just((Moneda::PEN, Moneda::USD)),
        ],
    ) {
        let mut s = con_precios(&[
            ("2025-01-10", anterior, origen),
            ("2026-06-10", actual, origen),
        ]);
        let dias: [Fecha; 2] = [fecha("2026-05-10"), fecha("2026-12-10")];
        for (dia, par) in dias.into_iter().zip(tasas_por_dolar.chunks(2)) {
            let tasas = [origen, destino]
                .into_iter()
                .zip(par)
                .filter(|(moneda, _)| *moneda != Moneda::USD)
                .map(|(moneda, valor)| {
                    tasa(moneda, &format!("{}.{:04}", valor / 10_000, valor % 10_000))
                })
                .collect();
            s = guardar_tasas_de_cobro(&s, dia, fecha(HOY), tasas).unwrap();
        }
        let d = desgloses_de_aumento(&s, destino, fecha(HOY)).unwrap();
        let DesgloseAumento::Comparable {
            monto_anterior,
            monto_actual,
            aumento,
            por_servicio,
            por_tipo_de_cambio,
            ..
        } = d.desde_anterior else {
            return Err(TestCaseError::fail("sin desglose"));
        };
        prop_assert_eq!(aumento, monto_actual - monto_anterior);
        prop_assert_eq!(por_servicio + por_tipo_de_cambio, aumento);
        prop_assert!(por_servicio.signum() * (actual - anterior).signum() >= 0);
    }

    #[test]
    fn registrar_en_cualquier_orden_da_el_mismo_historial(
        cambios in prop::collection::btree_map(1_i8..=28, 0_i64..10_000, 1..8),
    ) {
        let base = con_precios(&[("2026-01-10", 1_000, Moneda::USD)]);
        let entradas: Vec<_> = cambios
            .into_iter()
            .map(|(dia, monto)| PrecioVigente {
                desde: Fecha::nueva(2026, 5, dia).unwrap(),
                monto,
                moneda: Moneda::USD,
            })
            .collect();
        let registrar = |s: Suscripcion, p: &PrecioVigente| {
            registrar_cambio_de_precio(&s, *p).unwrap()
        };
        let directo = entradas.iter().fold(base.clone(), registrar);
        let inverso = entradas.iter().rev().fold(base, registrar);
        prop_assert_eq!(directo, inverso);
    }
}
