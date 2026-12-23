mod comun;

use comun::{fecha, precio, suscripcion};
use motor::{
    BaseCargo, Cargo, Ciclo, ClaseCargo, Contexto, Division, ErrorMotor, Estado,
    MAX_AVISOS_PROGRAMADOS, Moneda, Participante, Reparto, ResultadoCosto, SuscripcionConCargos,
    Tasa, agenda, avisos_programados, cambiar_ritmo, cobros_para_calendario, corregir_primer_cobro,
    dividir_pendientes, importe, leer_decimal, leer_monto, poner_al_dia, precio_actual,
    proximo_dia, registrar_cambio_de_precio, resumen_de_gastos, validar_suscripciones,
};
use proptest::prelude::*;

fn contexto(hoy: &str) -> Contexto {
    Contexto {
        hoy: fecha(hoy),
        moneda: Moneda::COP,
        tasas: vec![Tasa {
            moneda: Moneda::COP,
            por_dolar: "4000".parse().unwrap(),
            cargos_incluidos: Vec::new(),
        }],
        cargos: vec![Cargo {
            id: "iva".to_owned(),
            nombre: "IVA".to_owned(),
            clase: ClaseCargo::Impuesto,
            base: BaseCargo::PrecioBase,
            porcentaje: Some("19".parse().unwrap()),
        }],
    }
}

fn con_cargos(id: &str, ciclo: Ciclo, primero: &str) -> SuscripcionConCargos {
    SuscripcionConCargos {
        suscripcion: suscripcion(id, ciclo, primero),
        cargos_incluidos_en_precio: Vec::new(),
    }
}

#[test]
fn la_agenda_agrupa_por_dia_y_cuenta_los_dias_vacios() {
    let lista = [
        con_cargos("a", Ciclo::Mensual, "2026-12-09"),
        con_cargos("b", Ciclo::Mensual, "2026-12-14"),
        con_cargos("c", Ciclo::Mensual, "2026-12-14"),
    ];
    let meses = agenda(&lista, &contexto("2026-12-08"), 2).unwrap();
    let resumen = |mes: usize| -> Vec<_> {
        meses[mes]
            .dias
            .iter()
            .map(|dia| {
                (
                    dia.fecha.to_string(),
                    dia.dias_restantes,
                    dia.dias_vacios_antes,
                    dia.cobros.len(),
                )
            })
            .collect()
    };
    assert_eq!(
        resumen(0),
        [
            ("2026-12-09".to_owned(), 1, 0, 1),
            ("2026-12-14".to_owned(), 6, 4, 2)
        ],
    );
    assert_eq!(meses[0].dias_vacios_al_final, 16);
    assert_eq!(meses[0].total.total, 3 * 5_712_000);
    assert_eq!(resumen(1)[0], ("2027-01-09".to_owned(), 32, 8, 1));
}

#[test]
fn un_cobro_sin_tasa_no_suma_cero_ni_detiene_los_demas() {
    let mut sin_tasa = con_cargos("a", Ciclo::Mensual, "2026-12-09");
    sin_tasa.suscripcion.precios[0].moneda = Moneda::PEN;
    let lista = [sin_tasa, con_cargos("b", Ciclo::Mensual, "2026-12-09")];
    let dia = proximo_dia(&lista, &contexto("2026-12-08"))
        .unwrap()
        .unwrap();
    assert_eq!((dia.total.cantidad, dia.total.sin_costo), (2, 1));
    assert_eq!(dia.total.total, 5_712_000);
    assert_eq!(
        dia.cobros[0].resultado,
        ResultadoCosto::NoDisponible {
            error: ErrorMotor::TasaAusente {
                moneda: Moneda::PEN
            }
        },
    );
}

#[test]
fn la_subida_se_marca_solo_en_el_primer_cobro_mas_caro() {
    let mut s = con_cargos("a", Ciclo::Mensual, "2026-10-10");
    s.suscripcion =
        registrar_cambio_de_precio(&s.suscripcion, precio("2026-12-01", 1_500, Moneda::USD))
            .unwrap();
    let meses = agenda(&[s], &contexto("2026-12-08"), 2).unwrap();
    let subio = |mes: usize| meses[mes].dias[0].cobros[0].subio_desde.map(|p| p.monto);
    assert_eq!((subio(0), subio(1)), (Some(1_200), None));
}

#[test]
fn los_gastos_se_reparten_por_categoria() {
    let mut anual = con_cargos("a", Ciclo::Anual, "2026-03-01");
    anual.suscripcion.precios[0].monto = 14_400;
    anual.suscripcion.categoria = "nube".to_owned();
    let mut pausada = con_cargos("c", Ciclo::Mensual, "2026-01-01");
    pausada.suscripcion.estado = Estado::Pausada;
    let lista = [
        anual,
        con_cargos("b", Ciclo::Mensual, "2026-01-05"),
        pausada,
    ];
    let gastos = resumen_de_gastos(&lista, &contexto("2026-12-08")).unwrap();
    assert_eq!(gastos.mes.total, 5_712_000);
    assert_eq!(gastos.mensual.total, 2 * 5_712_000);
    let porcentajes: Vec<_> = gastos
        .categorias
        .iter()
        .map(|g| g.porcentaje.unwrap().to_string())
        .collect();
    assert_eq!(porcentajes, ["50.0", "50.0"]);
    assert_eq!(gastos.suscripciones.len(), 2);
    let vacio = resumen_de_gastos(&[], &contexto("2026-12-08")).unwrap();
    assert!(vacio.categorias.is_empty());
}

#[test]
fn solo_se_guarda_la_tasa_de_cobros_recientes() {
    let s = suscripcion("a", Ciclo::Mensual, "2026-10-07");
    let fechas = |hoy| -> Vec<_> {
        poner_al_dia(&s, &contexto(hoy))
            .unwrap()
            .tasas_de_cobros
            .iter()
            .map(|t| t.fecha.to_string())
            .collect()
    };
    assert_eq!(fechas("2026-12-10"), ["2026-12-07"]);
    assert!(fechas("2026-12-11").is_empty());
    let una = poner_al_dia(&s, &contexto("2026-12-08")).unwrap();
    assert_eq!(poner_al_dia(&una, &contexto("2026-12-08")).unwrap(), una);
}

#[test]
fn se_dividen_los_cobros_que_faltan() {
    let mut s = con_cargos("a", Ciclo::Mensual, "2026-10-07");
    let ids = ["yo".to_owned(), "ana".to_owned()];
    s.suscripcion.participantes = ids
        .iter()
        .map(|id| Participante {
            id: id.clone(),
            nombre: id.clone(),
        })
        .collect();
    s.suscripcion.repartos = vec![Reparto {
        desde: fecha("2026-11-01"),
        pagador: "yo".to_owned(),
        division: Division::PartesIguales {
            participantes: ids.to_vec(),
        },
    }];
    let hoy = contexto("2026-12-08");
    let todo = dividir_pendientes(&s, &hoy, &[]).unwrap();
    assert_eq!(todo.divididos.len(), 2);
    let resto = dividir_pendientes(&s, &hoy, &[fecha("2026-11-07")]).unwrap();
    assert_eq!(resto.divididos[0].fecha, fecha("2026-12-07"));
    let sin_tasas = Contexto {
        tasas: Vec::new(),
        ..hoy
    };
    let fallo = dividir_pendientes(&s, &sin_tasas, &[]).unwrap();
    assert_eq!((fallo.divididos.len(), fallo.sin_dividir.len()), (0, 2));
    assert!(validar_suscripciones(&[s.suscripcion.clone()]).is_ok());
    s.suscripcion.participantes.pop();
    assert!(validar_suscripciones(&[s.suscripcion]).is_err());
}

#[test]
fn adelantar_el_primer_cobro_conserva_un_precio_vigente() {
    let s = suscripcion("a", Ciclo::Mensual, "2026-12-10");
    let antes = corregir_primer_cobro(&s, fecha("2026-11-10"), s.ciclo, &[])
        .unwrap()
        .suscripcion;
    assert_eq!(antes.precios[0].desde, fecha("2026-11-10"));
    assert_eq!(precio_actual(&s, fecha("2026-01-01")).unwrap().monto, 1_200);
}

#[test]
fn el_calendario_cubre_12_meses_con_identificadores_estables() {
    let eventos = |s: &SuscripcionConCargos, hoy| -> Vec<(String, String)> {
        cobros_para_calendario(std::slice::from_ref(s), &contexto(hoy), 12)
            .unwrap()
            .into_iter()
            .map(|e| (e.identificador, e.cobro.fecha.to_string()))
            .collect()
    };
    let mensual = con_cargos("a", Ciclo::Mensual, "2026-10-31");
    let lista = eventos(&mensual, "2026-12-08");
    assert_eq!(lista.len(), 12);
    assert_eq!(
        lista[2],
        ("a-2027-02-1".to_owned(), "2027-02-28".to_owned()),
    );
    assert_eq!(lista[11].1, "2027-11-30");
    let mut corrida = mensual.clone();
    corrida.suscripcion = cambiar_ritmo(
        &mensual.suscripcion,
        Ciclo::CadaNDias { dias: 30 },
        fecha("2026-12-08"),
    )
    .unwrap();
    let movida = eventos(&corrida, "2026-12-08");
    assert_eq!(movida[0].0, lista[0].0);
    assert_ne!(movida[0].1, lista[0].1);
    let semanal = con_cargos("b", Ciclo::Semanal, "2026-12-01");
    let antes = eventos(&semanal, "2026-12-01");
    let despues = eventos(&semanal, "2026-12-10");
    assert_eq!(despues[0], antes[2]);
    let unicos: std::collections::HashSet<_> = antes.iter().map(|(id, _)| id).collect();
    assert_eq!(unicos.len(), antes.len());
}

#[test]
fn los_avisos_programados_cubren_60_dias_con_numeros_estables() {
    let mut s = con_cargos("a", Ciclo::Mensual, "2026-12-10");
    s.suscripcion.empezo_como_prueba = true;
    s.suscripcion =
        registrar_cambio_de_precio(&s.suscripcion, precio("2027-01-01", 1_500, Moneda::USD))
            .unwrap();
    let lista = [s];
    let avisos = avisos_programados(&lista, &contexto("2026-12-08"), 60, &[2, 0, 2]).unwrap();
    let resumen: Vec<_> = avisos
        .iter()
        .map(|a| {
            (
                a.fecha_aviso.to_string(),
                a.dias_anticipacion,
                a.cobro.fin_de_prueba,
                a.subio_desde.is_some(),
            )
        })
        .collect();
    assert_eq!(
        resumen,
        [
            ("2026-12-08".to_owned(), 2, true, false),
            ("2026-12-10".to_owned(), 0, true, false),
            ("2027-01-08".to_owned(), 2, false, true),
            ("2027-01-10".to_owned(), 0, false, true),
        ],
    );
    let despues = avisos_programados(&lista, &contexto("2026-12-09"), 60, &[2, 0]).unwrap();
    assert_eq!(despues[0].numero, avisos[1].numero);
    assert_eq!(despues.len(), 3);
    assert!(
        avisos_programados(&lista, &contexto("2026-12-08"), 60, &[])
            .unwrap()
            .is_empty()
    );
    assert!(avisos_programados(&lista, &contexto("2026-12-08"), 60, &[366]).is_err());
}

#[test]
fn los_avisos_programados_tienen_tope_y_no_repiten_numero() {
    let lista: Vec<_> = (0..60)
        .map(|n| con_cargos(&n.to_string(), Ciclo::Semanal, "2026-12-01"))
        .collect();
    let avisos = avisos_programados(&lista, &contexto("2026-12-08"), 60, &[0, 1, 3]).unwrap();
    assert_eq!(avisos.len(), MAX_AVISOS_PROGRAMADOS);
    let numeros: std::collections::HashSet<_> = avisos.iter().map(|a| a.numero).collect();
    assert_eq!(numeros.len(), avisos.len());
    assert!(numeros.iter().all(|n| (1..=0x7fff_ffff).contains(n)));
    assert!(avisos.is_sorted_by_key(|a| a.fecha_aviso));
}

#[test]
fn montos_escritos_por_personas() {
    let leer = |texto, separador| leer_monto(texto, Moneda::USD, separador).ok();
    for (texto, separador, esperado) in [
        ("8,99", ',', Some(899)),
        ("8.99", ',', Some(899)),
        ("8.99", '.', Some(899)),
        ("8,5", '.', Some(850)),
        ("1.250.000", ',', Some(125_000_000)),
        ("1,250,000.50", '.', Some(125_000_050)),
        ("1,250,000", ',', Some(125_000_000)),
        ("1.250", ',', Some(125_000)),
        ("0.500", ',', Some(50)),
        (" 1 250 ", ',', Some(125_000)),
        ("007", ',', Some(700)),
        (",5", ',', Some(50)),
        ("", ',', None),
        ("-5", ',', None),
        ("abc", ',', None),
        ("1.2.3", ',', None),
        ("1,2,3", ',', None),
        (",", ',', None),
        ("1e5", '.', None),
    ] {
        assert_eq!(leer(texto, separador), esperado, "{texto} {separador}");
    }
    assert_eq!(
        leer_monto("10,5", Moneda::CLP, ','),
        Err(ErrorMotor::DecimalesDeMas {
            moneda: Moneda::CLP
        }),
    );
    assert_eq!(
        leer_decimal("3.863,25", ',').unwrap().to_string(),
        "3863.25"
    );
}

proptest! {
    #[test]
    fn el_importe_se_vuelve_a_leer_igual(monto in 0_i64..=i64::MAX) {
        for moneda in [Moneda::USD, Moneda::CLP] {
            let texto = importe(monto, moneda).unwrap().to_string();
            prop_assert_eq!(leer_monto(&texto, moneda, '.').unwrap(), monto);
        }
    }
}
