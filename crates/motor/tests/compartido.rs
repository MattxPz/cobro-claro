mod comun;

use std::collections::BTreeMap;

use comun::{fecha, precio, suscripcion};
use motor::{
    BaseCargo, Cargo, Ciclo, ClaseCargo, CobroCompartido, CostoReal, Division, ErrorMotor, Moneda,
    MontoFijo, PartePorcentaje, Participante, Reparto, Saldo, SolicitudCosto, Suscripcion,
    corregir_precio, costo_real, dividir_cobro, marcar_pagado, pagos_pendientes, registrar_pago,
    registrar_reparto, saldos,
};
use proptest::prelude::*;

const DIA: &str = "2026-01-10";

fn ids(cantidad: usize) -> Vec<String> {
    (0..cantidad).map(|numero| format!("p{numero}")).collect()
}

fn iguales(cantidad: usize) -> Division {
    Division::PartesIguales {
        participantes: ids(cantidad),
    }
}

fn porcentajes(valores: &[&str]) -> Division {
    Division::Porcentajes {
        partes: ids(valores.len())
            .into_iter()
            .zip(valores)
            .map(|(participante_id, valor)| PartePorcentaje {
                participante_id,
                porcentaje: valor.parse().unwrap(),
            })
            .collect(),
    }
}

fn fijos(montos: &[(&str, i64)]) -> Division {
    Division::MontosFijos {
        moneda: Moneda::COP,
        montos: montos
            .iter()
            .map(|&(id, monto)| MontoFijo {
                participante_id: id.to_owned(),
                monto,
            })
            .collect(),
    }
}

fn reparto(desde: &str, division: Division) -> Reparto {
    Reparto {
        desde: fecha(desde),
        pagador: "p0".to_owned(),
        division,
    }
}

fn sin_reparto() -> Suscripcion {
    let mut s = suscripcion("a", Ciclo::Mensual, DIA);
    s.participantes = ids(10)
        .into_iter()
        .map(|id| Participante {
            nombre: format!("Persona {id}"),
            id,
        })
        .collect();
    s
}

fn compartida(division: Division) -> Suscripcion {
    registrar_reparto(&sin_reparto(), reparto(DIA, division)).unwrap()
}

fn costo(total: i64) -> CostoReal {
    CostoReal {
        moneda: Moneda::COP,
        precio_convertido: total,
        cargos: Vec::new(),
        total,
    }
}

fn dividir(s: &Suscripcion, dia: &str, total: i64) -> CobroCompartido {
    dividir_cobro(s, fecha(dia), &costo(total))
        .unwrap()
        .unwrap()
}

fn montos(cobro: &CobroCompartido) -> Vec<i64> {
    cobro.partes.iter().map(|parte| parte.monto).collect()
}

fn saldo(lista: &[Saldo], id: &str) -> (i64, i64, i64) {
    let encontrado = lista.iter().find(|s| s.participante_id == id).unwrap();
    (encontrado.le_deben, encontrado.debe, encontrado.saldo)
}

#[test]
fn entre_tres_y_siete_las_sobrantes_van_a_los_primeros() {
    assert_eq!(
        montos(&dividir(&compartida(iguales(3)), DIA, 1_000)),
        [334, 333, 333],
    );
    assert_eq!(
        montos(&dividir(&compartida(iguales(3)), DIA, 1_001)),
        [334, 334, 333],
    );
    assert_eq!(
        montos(&dividir(&compartida(iguales(7)), DIA, 1_000)),
        [143, 143, 143, 143, 143, 143, 142],
    );
    assert_eq!(
        montos(&dividir(&compartida(iguales(7)), DIA, 3)),
        [1, 1, 1, 0, 0, 0, 0],
    );
}

#[test]
fn los_porcentajes_dan_las_sobrantes_a_la_fraccion_mayor() {
    let s = compartida(porcentajes(&["10", "45", "45"]));
    assert_eq!(montos(&dividir(&s, DIA, 10)), [1, 5, 4]);
    let s = compartida(porcentajes(&["33.33", "33.33", "33.34"]));
    assert_eq!(montos(&dividir(&s, DIA, 100)), [33, 33, 34]);
    let s = compartida(porcentajes(&["0", "50", "50"]));
    assert_eq!(montos(&dividir(&s, DIA, 101)), [0, 51, 50]);
}

#[test]
fn con_montos_fijos_el_pagador_asume_el_resto() {
    let s = compartida(fijos(&[("p1", 300), ("p2", 250)]));
    assert_eq!(montos(&dividir(&s, DIA, 1_000)), [450, 300, 250]);
    assert_eq!(montos(&dividir(&s, DIA, 550)), [0, 300, 250]);
    assert_eq!(
        dividir_cobro(&s, fecha(DIA), &costo(549)),
        Err(ErrorMotor::MontosSuperanCobro),
    );
    let en_dolares = CostoReal {
        moneda: Moneda::USD,
        ..costo(1_000)
    };
    assert_eq!(
        dividir_cobro(&s, fecha(DIA), &en_dolares),
        Err(ErrorMotor::MonedaDistinta {
            esperada: Moneda::COP,
            recibida: Moneda::USD,
        }),
    );
}

#[test]
fn se_divide_el_costo_con_impuestos_y_comision() {
    let cargo = |id: &str, clase, porcentaje: &str| Cargo {
        id: id.to_owned(),
        nombre: id.to_owned(),
        clase,
        base: BaseCargo::PrecioConImpuestos,
        porcentaje: Some(porcentaje.parse().unwrap()),
    };
    let s = compartida(iguales(3));
    let real = costo_real(&SolicitudCosto {
        precio: 1_200,
        moneda: Moneda::USD,
        moneda_destino: Moneda::USD,
        tasas: Vec::new(),
        cargos: vec![
            cargo("iva", ClaseCargo::Impuesto, "19"),
            cargo("comision", ClaseCargo::Comision, "3"),
        ],
        cargos_incluidos_en_precio: Vec::new(),
    })
    .unwrap();
    let cobro = dividir_cobro(&s, fecha(DIA), &real).unwrap().unwrap();
    assert_eq!(cobro.total, 1_471);
    assert_eq!(montos(&cobro), [491, 490, 490]);
}

#[test]
fn quien_sale_no_altera_los_cobros_anteriores() {
    let inicial = compartida(iguales(3));
    let enero = dividir(&inicial, DIA, 900);
    let s = registrar_reparto(&inicial, reparto("2026-02-15", iguales(2))).unwrap();
    assert_eq!(dividir(&s, DIA, 900), enero);
    assert_eq!(montos(&dividir(&s, "2026-02-10", 900)), [300, 300, 300]);
    let marzo = dividir(&s, "2026-03-10", 900);
    assert_eq!(montos(&marzo), [450, 450]);
    let s = registrar_reparto(&s, reparto("2026-04-01", iguales(4))).unwrap();
    assert_eq!(dividir(&s, "2026-03-10", 900), marzo);
    assert_eq!(dividir(&s, "2026-04-10", 900).partes.len(), 4);
    let lista = saldos(&[enero, marzo]).unwrap();
    assert_eq!(saldo(&lista, "p2"), (0, 300, -300));
}

#[test]
fn un_reparto_con_la_misma_fecha_reemplaza_al_anterior() {
    let s = registrar_reparto(&compartida(iguales(3)), reparto(DIA, iguales(2))).unwrap();
    assert_eq!(s.repartos.len(), 1);
    assert_eq!(dividir(&s, DIA, 900).partes.len(), 2);
}

#[test]
fn antes_del_primer_reparto_el_cobro_no_es_compartido() {
    let s = registrar_reparto(&sin_reparto(), reparto("2026-02-01", iguales(2))).unwrap();
    assert_eq!(dividir_cobro(&s, fecha(DIA), &costo(900)), Ok(None));
    assert_eq!(
        dividir_cobro(&s, fecha("2026-02-11"), &costo(900)),
        Err(ErrorMotor::CobroInexistente {
            fecha: fecha("2026-02-11")
        }),
    );
}

#[test]
fn corregir_el_precio_no_cambia_un_cobro_ya_dividido() {
    let s = compartida(iguales(2));
    let cobro = dividir(&s, DIA, 900);
    let corregida = corregir_precio(&s, precio(DIA, 5_000, Moneda::USD)).unwrap();
    assert_eq!(corregida.repartos, s.repartos);
    assert_eq!(pagos_pendientes(&corregida, &cobro).unwrap()[0].monto, 450);
}

#[test]
fn pagos_parciales_y_totales() {
    let s = compartida(iguales(3));
    let cobro = dividir(&s, DIA, 1_000);
    assert_eq!(cobro.partes[0].pagado, 334);
    let parcial = registrar_pago(&cobro, "p1", 100).unwrap();
    let pendientes = pagos_pendientes(&s, &parcial).unwrap();
    let resumen: Vec<_> = pendientes
        .iter()
        .map(|p| (p.nombre.as_str(), p.monto, p.importe.to_string()))
        .collect();
    assert_eq!(
        resumen,
        [
            ("Persona p1", 233, "2.33".to_owned()),
            ("Persona p2", 333, "3.33".to_owned()),
        ],
    );
    let completo = registrar_pago(&parcial, "p1", 233).unwrap();
    assert_eq!(completo, marcar_pagado(&parcial, "p1").unwrap());
    let todo = marcar_pagado(&completo, "p2").unwrap();
    assert!(pagos_pendientes(&s, &todo).unwrap().is_empty());
    assert_eq!(saldo(&saldos(&[todo]).unwrap(), "p0"), (0, 0, 0));
}

#[test]
fn pagos_invalidos() {
    let cobro = dividir(&compartida(iguales(3)), DIA, 1_000);
    assert_eq!(
        registrar_pago(&cobro, "p1", 334),
        Err(ErrorMotor::PagoExcesivo {
            participante_id: "p1".to_owned()
        }),
    );
    for monto in [0, -5] {
        assert_eq!(
            registrar_pago(&cobro, "p1", monto),
            Err(ErrorMotor::PagoInvalido),
        );
    }
    assert!(matches!(
        registrar_pago(&cobro, "p9", 1),
        Err(ErrorMotor::ParticipanteDesconocido { .. }),
    ));
    let mut alterado = cobro;
    alterado.partes[1].monto += 1;
    assert!(matches!(
        saldos(&[alterado]),
        Err(ErrorMotor::CobroCompartidoInvalido { .. }),
    ));
}

#[test]
fn los_saldos_compensan_entre_suscripciones_y_separan_monedas() {
    let video = compartida(iguales(2));
    let mut musica = sin_reparto();
    musica.id = "b".to_owned();
    let musica = registrar_reparto(
        &musica,
        Reparto {
            pagador: "p1".to_owned(),
            ..reparto(DIA, iguales(2))
        },
    )
    .unwrap();
    let primero = registrar_pago(&dividir(&video, DIA, 1_000), "p1", 100).unwrap();
    let segundo = dividir(&musica, DIA, 600);
    let lista = saldos(&[primero.clone(), segundo]).unwrap();
    assert_eq!(saldo(&lista, "p0"), (400, 300, 100));
    assert_eq!(saldo(&lista, "p1"), (300, 400, -100));
    let en_dolares = CostoReal {
        moneda: Moneda::USD,
        ..costo(10)
    };
    let tercero = dividir_cobro(&video, fecha("2026-02-10"), &en_dolares)
        .unwrap()
        .unwrap();
    assert_eq!(saldos(&[primero.clone(), tercero]).unwrap().len(), 4);
    assert!(matches!(
        saldos(&[primero.clone(), primero]),
        Err(ErrorMotor::CobroDuplicado { .. }),
    ));
    assert!(saldos(&[]).unwrap().is_empty());
}

#[test]
fn repartos_invalidos() {
    let error = |division| registrar_reparto(&sin_reparto(), reparto(DIA, division)).unwrap_err();
    let id = |id: &str| id.to_owned();
    assert_eq!(
        error(porcentajes(&["33.33", "33.33", "33.33"])),
        ErrorMotor::PorcentajesNoSumanCien,
    );
    assert_eq!(
        error(porcentajes(&["110", "-10"])),
        ErrorMotor::ParteInvalida {
            participante_id: id("p1")
        },
    );
    assert_eq!(
        error(fijos(&[("p1", -1)])),
        ErrorMotor::ParteInvalida {
            participante_id: id("p1")
        },
    );
    assert_eq!(
        error(fijos(&[("p0", 10)])),
        ErrorMotor::PagadorConMontoFijo {
            participante_id: id("p0")
        },
    );
    assert_eq!(
        error(iguales(0)),
        ErrorMotor::PagadorSinParte {
            participante_id: id("p0")
        },
    );
    assert_eq!(
        error(iguales(11)),
        ErrorMotor::ParticipanteDesconocido {
            participante_id: id("p10")
        },
    );
    assert_eq!(
        error(Division::PartesIguales {
            participantes: vec![id("p0"), id("p1"), id("p1")],
        }),
        ErrorMotor::ParticipanteDuplicado {
            participante_id: id("p1")
        },
    );
}

fn divisiones() -> impl Strategy<Value = Division> {
    prop_oneof![
        (1_usize..=10).prop_map(iguales),
        prop::collection::vec(0_u32..=10_000, 0..9).prop_map(|mut cortes| {
            cortes.extend([0, 10_000]);
            cortes.sort_unstable();
            let textos: Vec<_> = cortes
                .windows(2)
                .map(|par| par[1] - par[0])
                .map(|parte| format!("{}.{:02}", parte / 100, parte % 100))
                .collect();
            porcentajes(&textos.iter().map(String::as_str).collect::<Vec<_>>())
        }),
        prop::collection::vec(0_i64..1_000, 0..9).prop_map(|valores| {
            let ids = ids(valores.len() + 1);
            let montos: Vec<_> = ids[1..].iter().map(String::as_str).zip(valores).collect();
            fijos(&montos)
        }),
    ]
}

proptest! {
    #[test]
    fn las_partes_suman_el_cobro(
        division in divisiones(),
        total in prop_oneof![10_000_i64..1_000_000, Just(i64::MAX), 10_000_i64..=i64::MAX],
    ) {
        let cobro = dividir(&compartida(division.clone()), DIA, total);
        let suma: i128 = montos(&cobro).into_iter().map(i128::from).sum();
        prop_assert_eq!(suma, i128::from(total));
        prop_assert!(montos(&cobro).iter().all(|&monto| monto >= 0));
        if matches!(division, Division::PartesIguales { .. }) {
            let partes = montos(&cobro);
            prop_assert!(partes.is_sorted_by(|a, b| a >= b));
            prop_assert!(partes[0] - partes[partes.len() - 1] <= 1);
        }
    }

    #[test]
    fn los_saldos_de_todas_las_personas_suman_cero(
        cobros in prop::collection::vec((divisiones(), 10_000_i64..1_000_000, 0_i64..400), 1..6),
    ) {
        let compartidos: Vec<_> = cobros
            .into_iter()
            .enumerate()
            .map(|(numero, (division, total, pago))| {
                let mut s = compartida(division);
                s.id = numero.to_string();
                let cobro = dividir(&s, DIA, total);
                registrar_pago(&cobro, "p1", pago).unwrap_or(cobro)
            })
            .collect();
        let mut sumas = BTreeMap::new();
        for saldo in saldos(&compartidos).unwrap() {
            *sumas.entry(saldo.moneda).or_insert(0) += saldo.saldo;
        }
        prop_assert!(sumas.values().all(|&suma| suma == 0));
    }
}
