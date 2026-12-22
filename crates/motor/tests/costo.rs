use motor::{
    BaseCargo, Cargo, CargoIncluido, ClaseCargo, CostoReal, Decimal, ErrorMotor, Fecha, Inclusion,
    MAX_DIAS_TASA_RECIENTE, Moneda, SolicitudCosto, Tasa, antiguedad_tasa, costo_real,
};
use proptest::prelude::*;

fn fecha(texto: &str) -> Fecha {
    texto.parse().unwrap()
}

fn decimal(texto: &str) -> Decimal {
    texto.parse().unwrap()
}

fn tasa(moneda: Moneda, por_dolar: &str) -> Tasa {
    Tasa {
        moneda,
        por_dolar: decimal(por_dolar),
        cargos_incluidos: Vec::new(),
    }
}

fn cargo(id: &str, clase: ClaseCargo, base: BaseCargo, porcentaje: &str) -> Cargo {
    Cargo {
        id: id.to_owned(),
        nombre: id.to_owned(),
        clase,
        base,
        porcentaje: Some(decimal(porcentaje)),
    }
}

fn impuesto(id: &str, porcentaje: &str) -> Cargo {
    cargo(id, ClaseCargo::Impuesto, BaseCargo::PrecioBase, porcentaje)
}

fn solicitud(precio: i64, moneda: Moneda, moneda_destino: Moneda) -> SolicitudCosto {
    SolicitudCosto {
        precio,
        moneda,
        moneda_destino,
        tasas: Vec::new(),
        cargos: Vec::new(),
        cargos_incluidos_en_precio: Vec::new(),
    }
}

fn en_pesos_argentinos(tasas: Vec<Tasa>) -> SolicitudCosto {
    SolicitudCosto {
        tasas,
        cargos: vec![impuesto("iva", "21"), impuesto("percepcion", "30")],
        ..solicitud(1_000, Moneda::USD, Moneda::ARS)
    }
}

fn tarjeta() -> Tasa {
    Tasa {
        cargos_incluidos: vec![CargoIncluido {
            cargo_id: "percepcion".to_owned(),
            porcentaje: decimal("30"),
        }],
        ..tasa(Moneda::ARS, "2151.5")
    }
}

fn montos(costo: &CostoReal) -> Vec<i64> {
    std::iter::once(costo.precio_convertido)
        .chain(costo.cargos.iter().map(|cargo| cargo.monto))
        .collect()
}

#[test]
fn suma_precio_impuestos_y_comision() {
    let mut s = en_pesos_argentinos(vec![tasa(Moneda::ARS, "1655")]);
    s.cargos.push(cargo(
        "comision",
        ClaseCargo::Comision,
        BaseCargo::PrecioConImpuestos,
        "2",
    ));
    let costo = costo_real(&s).unwrap();
    assert_eq!(montos(&costo), [1_655_000, 347_550, 496_500, 49_981]);
    assert_eq!(costo.total, 2_549_031);
    assert_eq!(costo.moneda, Moneda::ARS);
}

#[test]
fn cada_cargo_usa_su_base() {
    let mut s = solicitud(10_000, Moneda::USD, Moneda::USD);
    s.cargos = vec![
        cargo(
            "sobre_impuestos",
            ClaseCargo::Impuesto,
            BaseCargo::PrecioConImpuestos,
            "10",
        ),
        impuesto("iva", "20"),
        cargo("fija", ClaseCargo::Comision, BaseCargo::PrecioBase, "5"),
        cargo(
            "total",
            ClaseCargo::Comision,
            BaseCargo::PrecioConImpuestos,
            "5",
        ),
    ];
    assert_eq!(
        montos(&costo_real(&s).unwrap()),
        [10_000, 1_200, 2_000, 500, 660],
    );
}

#[test]
fn la_tasa_con_percepcion_incluida_da_lo_mismo_que_la_oficial() {
    let oficial = costo_real(&en_pesos_argentinos(vec![tasa(Moneda::ARS, "1655")])).unwrap();
    let con_tarjeta = costo_real(&en_pesos_argentinos(vec![tarjeta()])).unwrap();
    assert_eq!(montos(&con_tarjeta), montos(&oficial));
    assert_eq!(con_tarjeta.cargos[0].incluido_en, None);
    assert_eq!(con_tarjeta.cargos[1].incluido_en, Some(Inclusion::Tasa));
}

#[test]
fn si_la_tasa_incluye_todos_los_impuestos_el_total_es_la_conversion() {
    let mut s = en_pesos_argentinos(vec![tarjeta()]);
    s.cargos.remove(0);
    let costo = costo_real(&s).unwrap();
    assert_eq!(costo.total, 2_151_500);
    assert_eq!(montos(&costo), [1_655_000, 496_500]);
}

#[test]
fn si_el_precio_incluye_impuestos_el_total_es_el_precio() {
    for precio in 0..2_000 {
        let mut s = solicitud(precio, Moneda::USD, Moneda::USD);
        s.cargos = vec![impuesto("a", "21"), impuesto("b", "30")];
        s.cargos_incluidos_en_precio = vec!["a".to_owned(), "b".to_owned()];
        let costo = costo_real(&s).unwrap();
        assert_eq!(costo.total, precio);
        assert_eq!(montos(&costo).iter().sum::<i64>(), precio);
    }
}

#[test]
fn el_impuesto_incluido_en_el_precio_no_encarece_los_demas() {
    let mut s = en_pesos_argentinos(vec![tasa(Moneda::ARS, "1655")]);
    s.precio = 1_210;
    s.cargos_incluidos_en_precio = vec!["iva".to_owned()];
    let costo = costo_real(&s).unwrap();
    assert_eq!(montos(&costo), [1_655_000, 347_550, 496_500]);
    assert_eq!(costo.cargos[0].incluido_en, Some(Inclusion::Precio));
}

#[test]
fn convierte_entre_dos_monedas_pasando_por_el_dolar() {
    let mut s = solicitud(3_990_000, Moneda::COP, Moneda::PEN);
    s.tasas = vec![tasa(Moneda::COP, "3990"), tasa(Moneda::PEN, "3.4567")];
    assert_eq!(costo_real(&s).unwrap().total, 3_457);
    let mut s = solicitud(2_151_500, Moneda::ARS, Moneda::USD);
    s.tasas = vec![tarjeta()];
    assert_eq!(costo_real(&s).unwrap().total, 1_300);
}

#[test]
fn redondea_la_mitad_hacia_arriba_y_una_sola_vez_por_cargo() {
    let mut s = solicitud(50, Moneda::USD, Moneda::USD);
    s.cargos = vec![
        impuesto("a", "1"),
        impuesto("b", "0.999999999999"),
        impuesto("c", "3"),
    ];
    assert_eq!(montos(&costo_real(&s).unwrap()), [50, 1, 0, 2]);
    let mut s = solicitud(100, Moneda::USD, Moneda::CLP);
    s.tasas = vec![tasa(Moneda::CLP, "1002.4")];
    s.cargos = vec![impuesto("iva", "19")];
    assert_eq!(montos(&costo_real(&s).unwrap()), [1_002, 190]);
}

#[test]
fn moneda_sin_decimales_de_origen_y_de_destino() {
    let mut s = solicitud(999, Moneda::USD, Moneda::CLP);
    s.tasas = vec![tasa(Moneda::CLP, "1007.99")];
    assert_eq!(costo_real(&s).unwrap().total, 10_070);
    let mut s = solicitud(10_070, Moneda::CLP, Moneda::USD);
    s.tasas = vec![tasa(Moneda::CLP, "1007.99")];
    assert_eq!(costo_real(&s).unwrap().total, 999);
}

#[test]
fn tasas_muy_grandes() {
    let mut s = solicitud(1_549, Moneda::USD, Moneda::VES);
    s.tasas = vec![tasa(Moneda::VES, "1085.260844")];
    assert_eq!(costo_real(&s).unwrap().total, 1_681_069);
    s.tasas = vec![tasa(Moneda::VES, "36123456789012.123456")];
    assert_eq!(costo_real(&s).unwrap().total, 55_955_234_566_179_779);
    s.precio = i64::MAX;
    assert_eq!(
        costo_real(&s),
        Err(ErrorMotor::Desbordamiento {
            moneda: Moneda::VES
        }),
    );
}

#[test]
fn el_total_que_se_desborda_devuelve_error() {
    let mut s = solicitud(i64::MAX, Moneda::USD, Moneda::USD);
    assert_eq!(costo_real(&s).unwrap().total, i64::MAX);
    s.cargos = vec![impuesto("a", "1")];
    assert_eq!(
        costo_real(&s),
        Err(ErrorMotor::Desbordamiento {
            moneda: Moneda::USD
        }),
    );
}

#[test]
fn la_misma_moneda_no_necesita_tasa() {
    let mut s = solicitud(500, Moneda::ARS, Moneda::ARS);
    s.cargos = vec![impuesto("iva", "21")];
    assert_eq!(costo_real(&s).unwrap().total, 605);
}

#[test]
fn tasas_ausentes_o_invalidas() {
    let error = |tasas| {
        let mut s = solicitud(100, Moneda::COP, Moneda::PEN);
        s.tasas = tasas;
        costo_real(&s).unwrap_err()
    };
    let cop = || tasa(Moneda::COP, "3990");
    assert_eq!(
        error(vec![cop()]),
        ErrorMotor::TasaAusente {
            moneda: Moneda::PEN
        },
    );
    assert_eq!(
        error(vec![tasa(Moneda::PEN, "3.4")]),
        ErrorMotor::TasaAusente {
            moneda: Moneda::COP
        },
    );
    for por_dolar in ["0", "-3.4"] {
        assert_eq!(
            error(vec![cop(), tasa(Moneda::PEN, por_dolar)]),
            ErrorMotor::TasaInvalida {
                moneda: Moneda::PEN
            },
        );
    }
    assert_eq!(
        error(vec![cop(), cop()]),
        ErrorMotor::TasaDuplicada {
            moneda: Moneda::COP
        },
    );
    let mut s = solicitud(100, Moneda::USD, Moneda::PEN);
    s.tasas = vec![tasa(Moneda::USD, "2"), tasa(Moneda::PEN, "3.4")];
    assert_eq!(
        costo_real(&s),
        Err(ErrorMotor::TasaInvalida {
            moneda: Moneda::USD
        }),
    );
}

#[test]
fn cargos_invalidos() {
    let error = |cambiar: fn(&mut SolicitudCosto)| {
        let mut s = en_pesos_argentinos(vec![tarjeta()]);
        cambiar(&mut s);
        costo_real(&s).unwrap_err()
    };
    let cargo_id = || "percepcion".to_owned();
    assert_eq!(error(|s| s.precio = -1), ErrorMotor::MontoNegativo);
    assert_eq!(
        error(|s| s.cargos[1].porcentaje = None),
        ErrorMotor::PorcentajeAusente {
            cargo_id: cargo_id()
        },
    );
    assert_eq!(
        error(|s| s.cargos[1].porcentaje = Some(decimal("-1"))),
        ErrorMotor::PorcentajeInvalido {
            cargo_id: cargo_id()
        },
    );
    assert_eq!(
        error(|s| s.cargos.push(impuesto("percepcion", "1"))),
        ErrorMotor::CargoDuplicado {
            cargo_id: cargo_id()
        },
    );
    assert_eq!(
        error(|s| drop(s.cargos.pop())),
        ErrorMotor::CargoDesconocido {
            cargo_id: cargo_id()
        },
    );
    assert_eq!(
        error(|s| {
            s.cargos[1].base = BaseCargo::PrecioConImpuestos;
            s.cargos_incluidos_en_precio = vec!["percepcion".to_owned()];
        }),
        ErrorMotor::CargoIncluidoIncompatible {
            cargo_id: cargo_id()
        },
    );
}

#[test]
fn decimales_exactos_en_texto() {
    for texto in [
        "0",
        "21",
        "3.50",
        "1085.260844",
        "0.0000000000000000000000000001",
    ] {
        assert_eq!(decimal(texto).to_string(), texto);
    }
    for texto in [
        "",
        "1,5",
        "1e3",
        "NaN",
        ".5",
        "5.",
        "+1",
        "0.00000000000000000000000000001",
    ] {
        assert_eq!(
            texto.parse::<Decimal>(),
            Err(ErrorMotor::DecimalInvalido {
                texto: texto.to_owned()
            }),
        );
    }
}

#[test]
fn antiguedad_de_la_tasa() {
    let antiguedad = |f| antiguedad_tasa(fecha(f), fecha("2026-12-22"));
    let resumen = |f| (antiguedad(f).dias, antiguedad(f).vieja);
    assert_eq!(resumen("2026-12-22"), (0, false));
    assert_eq!(resumen("2026-12-23"), (0, false));
    assert_eq!(resumen("2026-12-19"), (MAX_DIAS_TASA_RECIENTE, false));
    assert_eq!(resumen("2026-12-18"), (4, true));
    assert_eq!(resumen("2025-12-22"), (365, true));
}

fn cargos() -> impl Strategy<Value = Vec<(Cargo, bool)>> {
    prop::collection::vec(
        (any::<bool>(), any::<bool>(), 0_u32..20_000, any::<bool>()),
        0..6,
    )
    .prop_map(|datos| {
        datos
            .into_iter()
            .enumerate()
            .map(
                |(indice, (comision, con_impuestos, centesimas, incluido))| {
                    let (clase, base) = match (comision, con_impuestos) {
                        (false, false) => (ClaseCargo::Impuesto, BaseCargo::PrecioBase),
                        (false, true) => (ClaseCargo::Impuesto, BaseCargo::PrecioConImpuestos),
                        (true, false) => (ClaseCargo::Comision, BaseCargo::PrecioBase),
                        (true, true) => (ClaseCargo::Comision, BaseCargo::PrecioConImpuestos),
                    };
                    let porcentaje = format!("{}.{:02}", centesimas / 100, centesimas % 100);
                    let cargo = cargo(&indice.to_string(), clase, base, &porcentaje);
                    let incluido = incluido && base == BaseCargo::PrecioBase;
                    (cargo, incluido)
                },
            )
            .collect()
    })
}

proptest! {
    #[test]
    fn la_suma_del_desglose_es_el_total(
        precio in 0_i64..1_000_000_000,
        tasa_origen in 1_u64..1_000_000_000,
        tasa_destino in 1_u64..1_000_000_000,
        datos in cargos(),
    ) {
        let mut s = solicitud(precio, Moneda::COP, Moneda::CLP);
        s.tasas = vec![
            tasa(Moneda::COP, &format!("{}.{:04}", tasa_origen / 10_000, tasa_origen % 10_000)),
            tasa(Moneda::CLP, &format!("{}.{:04}", tasa_destino / 10_000, tasa_destino % 10_000)),
        ];
        let sin_cargos = costo_real(&s).unwrap().total;
        s.cargos_incluidos_en_precio = datos
            .iter()
            .filter(|(_, incluido)| *incluido)
            .map(|(cargo, _)| cargo.id.clone())
            .collect();
        s.cargos = datos.into_iter().map(|(cargo, _)| cargo).collect();
        let costo = costo_real(&s).unwrap();
        prop_assert!(montos(&costo).iter().all(|&monto| monto >= 0));
        prop_assert_eq!(montos(&costo).iter().sum::<i64>(), costo.total);
        let agregados: i64 = costo
            .cargos
            .iter()
            .filter(|cargo| cargo.incluido_en.is_none())
            .map(|cargo| cargo.monto)
            .sum();
        prop_assert_eq!(costo.total - agregados, sin_cargos);
    }
}
