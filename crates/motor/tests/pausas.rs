mod comun;

use comun::{fecha, precio, suscripcion};
use motor::{
    CambioDeFecha, Cargo, CargoIncluido, Ciclo, ClaseCargo, CobroCompartido, Contexto, Division,
    ErrorMotor, Estado, Fecha, Moneda, Participante, Pausa, Reparto, ResultadoCosto, Suscripcion,
    SuscripcionConCargos, Tasa, TasasDeCobro, cobros_entre, corregir_primer_cobro,
    dividir_pendientes, fechas_al_reanudar, leer_porcentaje, pausar, proximo_cobro,
    proximo_con_costo, reanudar, reconocer_pausa, resumen_de_gastos, siguientes_con_ciclo,
    validar_suscripciones,
};

fn contexto(hoy: &str) -> Contexto {
    Contexto {
        hoy: fecha(hoy),
        moneda: Moneda::USD,
        tasas: Vec::new(),
        cargos: Vec::new(),
    }
}

fn con_cargos(suscripcion: &Suscripcion) -> SuscripcionConCargos {
    SuscripcionConCargos {
        suscripcion: suscripcion.clone(),
        cargos_incluidos_en_precio: Vec::new(),
    }
}

fn compartida(primer_cobro: &str) -> Suscripcion {
    let persona = |id: &str| Participante {
        id: id.to_owned(),
        nombre: id.to_owned(),
    };
    Suscripcion {
        participantes: vec![persona("yo"), persona("ana")],
        repartos: vec![Reparto {
            desde: fecha(primer_cobro),
            pagador: "yo".to_owned(),
            division: Division::PartesIguales {
                participantes: vec!["yo".to_owned(), "ana".to_owned()],
            },
        }],
        ..suscripcion("a", Ciclo::Mensual, primer_cobro)
    }
}

fn dividir(suscripcion: &Suscripcion, hoy: &str, ya: &[Fecha]) -> Vec<CobroCompartido> {
    dividir_pendientes(&con_cargos(suscripcion), &contexto(hoy), ya)
        .unwrap()
        .divididos
}

fn dias(cobros: &[CobroCompartido]) -> Vec<String> {
    cobros.iter().map(|cobro| cobro.fecha.to_string()).collect()
}

fn textos(fechas: &[Fecha]) -> Vec<String> {
    fechas.iter().map(Fecha::to_string).collect()
}

fn en_pausa() -> (Suscripcion, Vec<Fecha>) {
    let s = compartida("2026-08-10");
    let ya = dividir(&s, "2026-09-15", &[])
        .iter()
        .map(|cobro| cobro.fecha)
        .collect();
    (
        pausar(&s, Estado::Pausada, fecha("2026-09-15")).unwrap(),
        ya,
    )
}

#[test]
fn saltarse_unos_meses_no_crea_deudas_y_conserva_el_dia() {
    let (pausada, ya) = en_pausa();
    assert_eq!(textos(&ya), ["2026-08-10", "2026-09-10"]);
    assert_eq!(
        textos(&fechas_al_reanudar(&pausada, fecha("2026-12-15")).unwrap()),
        ["2027-01-10", "2027-02-10"]
    );
    let activa = reanudar(&pausada, None, fecha("2026-12-15")).unwrap();
    assert!(dividir(&activa, "2026-12-15", &ya).is_empty());
    assert_eq!(
        dias(&dividir(&activa, "2027-02-11", &ya)),
        ["2027-01-10", "2027-02-10"]
    );
}

#[test]
fn volver_otro_dia_empieza_un_calendario_nuevo() {
    let (pausada, ya) = en_pausa();
    let activa = reanudar(&pausada, Some(fecha("2026-12-18")), fecha("2026-12-15")).unwrap();
    assert!(dividir(&activa, "2026-12-15", &ya).is_empty());
    assert_eq!(
        dias(&dividir(&activa, "2027-02-20", &ya)),
        ["2026-12-18", "2027-01-18", "2027-02-18"]
    );
}

#[test]
fn si_ya_cobraron_el_dia_de_siempre_solo_cuenta_ese_cobro() {
    let (pausada, ya) = en_pausa();
    let activa = reanudar(&pausada, Some(fecha("2026-12-10")), fecha("2026-12-15")).unwrap();
    assert_eq!(activa.calendarios, []);
    assert_eq!(dias(&dividir(&activa, "2026-12-15", &ya)), ["2026-12-10"]);
}

#[test]
fn no_se_reanuda_antes_del_ultimo_cobro_ni_sin_pausa() {
    let (pausada, _) = en_pausa();
    for dia in ["2026-09-10", "2026-08-20"] {
        assert_eq!(
            reanudar(&pausada, Some(fecha(dia)), fecha("2026-12-15")),
            Err(ErrorMotor::ReanudacionInvalida { fecha: fecha(dia) })
        );
    }
    let activa = compartida("2026-08-10");
    assert!(matches!(
        reanudar(&activa, None, fecha("2026-12-15")),
        Err(ErrorMotor::PausaInvalida { .. })
    ));
}

#[test]
fn deshacer_la_pausa_el_mismo_dia_no_deja_rastro() {
    let s = compartida("2026-08-10");
    let hoy = fecha("2026-09-15");
    let pausada = pausar(&s, Estado::Cancelada, hoy).unwrap();
    assert_eq!(reanudar(&pausada, None, hoy).unwrap(), s);
}

#[test]
fn dos_pausas_seguidas_conservan_cada_hueco() {
    let (pausada, _) = en_pausa();
    let activa = reanudar(&pausada, None, fecha("2026-11-05")).unwrap();
    let otra = pausar(&activa, Estado::Pausada, fecha("2026-11-20")).unwrap();
    let activa = reanudar(&otra, None, fecha("2027-01-20")).unwrap();
    let cobros = cobros_entre(&[activa], fecha("2026-08-01"), fecha("2027-03-01")).unwrap();
    let dias: Vec<_> = cobros.iter().map(|cobro| cobro.fecha.to_string()).collect();
    assert_eq!(
        dias,
        ["2026-08-10", "2026-09-10", "2026-11-10", "2027-02-10"]
    );
}

#[test]
fn pausar_antes_de_que_empiece_una_reanudacion_la_anula() {
    let (pausada, _) = en_pausa();
    let futura = reanudar(&pausada, Some(fecha("2027-01-20")), fecha("2026-12-15")).unwrap();
    let otra = pausar(&futura, Estado::Cancelada, fecha("2026-12-16")).unwrap();
    assert_eq!(
        otra.pausas,
        [Pausa {
            desde: fecha("2026-09-16"),
            hasta: None
        }]
    );
}

#[test]
fn cancelar_el_dia_que_termina_la_prueba_evita_el_cobro() {
    let mut s = suscripcion("a", Ciclo::Mensual, "2026-12-15");
    s.empezo_como_prueba = true;
    let gasto = |s: &Suscripcion| {
        resumen_de_gastos(&[con_cargos(s)], &contexto("2026-12-20"))
            .unwrap()
            .mes
            .cantidad
    };
    let hoy = fecha("2026-12-15");
    assert_eq!(gasto(&pausar(&s, Estado::Cancelada, hoy).unwrap()), 0);
    s.empezo_como_prueba = false;
    assert_eq!(gasto(&pausar(&s, Estado::Cancelada, hoy).unwrap()), 1);
}

#[test]
fn cancelar_no_oculta_lo_que_ya_se_cobro_este_mes() {
    let s = suscripcion("a", Ciclo::Mensual, "2026-01-10");
    let cancelada = pausar(&s, Estado::Cancelada, fecha("2026-12-15")).unwrap();
    let resumen = resumen_de_gastos(&[con_cargos(&cancelada)], &contexto("2026-12-15")).unwrap();
    assert_eq!((resumen.mes.total, resumen.mes.cantidad), (1_200, 1));
    assert_eq!(resumen.mensual.cantidad, 0);
    let enero = resumen_de_gastos(&[con_cargos(&cancelada)], &contexto("2027-01-15")).unwrap();
    assert_eq!(enero.mes.cantidad, 0);
    assert_eq!(proximo_cobro(&cancelada, fecha("2026-12-15")), Ok(None));
}

#[test]
fn las_pausas_antiguas_empiezan_tras_la_ultima_deuda_conocida() {
    let mut s = compartida("2026-08-10");
    s.estado = Estado::Pausada;
    let hoy = fecha("2026-12-15");
    let inicio = |s: &Suscripcion, ya: &[Fecha]| reconocer_pausa(s, ya, hoy).unwrap().pausas[0];
    assert_eq!(
        inicio(&s, &[fecha("2026-09-10")]).desde,
        fecha("2026-09-11")
    );
    assert_eq!(inicio(&s, &[]).desde, fecha("2026-08-10"));
    s.repartos.clear();
    assert_eq!(inicio(&s, &[]).desde, fecha("2026-12-01"));
    assert!(validar_suscripciones(&[s]).is_err());
}

#[test]
fn rechaza_pausas_que_se_contradicen() {
    let pausa = |desde: &str, hasta: Option<&str>| Pausa {
        desde: fecha(desde),
        hasta: hasta.map(fecha),
    };
    for pausas in [
        vec![pausa("2026-09-01", None)],
        vec![pausa("2026-09-01", Some("2026-09-01"))],
        vec![
            pausa("2026-09-01", Some("2026-11-01")),
            pausa("2026-10-01", Some("2026-12-01")),
        ],
    ] {
        let s = Suscripcion {
            pausas,
            ..suscripcion("a", Ciclo::Mensual, "2026-01-10")
        };
        assert!(matches!(
            proximo_cobro(&s, fecha("2026-12-15")),
            Err(ErrorMotor::PausaInvalida { .. })
        ));
    }
}

fn corregir(s: &Suscripcion, nuevo: &str, ya: &[Fecha]) -> (Suscripcion, Vec<Fecha>) {
    let correccion = corregir_primer_cobro(s, fecha(nuevo), s.ciclo, ya).unwrap();
    let movidas = ya
        .iter()
        .map(|dia| {
            correccion
                .fechas
                .iter()
                .find(|CambioDeFecha { antes, .. }| antes == dia)
                .map_or(*dia, |cambio| cambio.despues)
        })
        .collect();
    (correccion.suscripcion, movidas)
}

#[test]
fn corregir_el_primer_cobro_mueve_las_deudas_sin_duplicarlas() {
    let s = compartida("2026-08-10");
    let ya: Vec<_> = dividir(&s, "2026-12-15", &[])
        .iter()
        .map(|cobro| cobro.fecha)
        .collect();
    for (nuevo, esperadas, creadas) in [
        ("2026-08-12", "12", 0),
        ("2026-08-28", "28", 0),
        ("2026-08-02", "02", 0),
    ] {
        let (corregida, movidas) = corregir(&s, nuevo, &ya);
        let previstas: Vec<_> = (8..=12)
            .map(|mes| format!("2026-{mes:02}-{esperadas}"))
            .collect();
        assert_eq!(textos(&movidas), previstas);
        assert_eq!(
            dividir(&corregida, "2026-12-15", &movidas).len(),
            creadas,
            "{nuevo}"
        );
    }
}

#[test]
fn corregir_a_un_inicio_posterior_no_roba_deudas_de_otro_mes() {
    let s = compartida("2026-08-10");
    let ya = [
        fecha("2026-08-10"),
        fecha("2026-09-10"),
        fecha("2026-10-10"),
    ];
    let (_, movidas) = corregir(&s, "2026-10-12", &ya);
    assert_eq!(textos(&movidas), ["2026-08-10", "2026-09-10", "2026-10-12"]);
}

#[test]
fn corregir_un_ciclo_semanal_usa_la_fecha_mas_cercana() {
    let mut s = compartida("2026-12-01");
    s.ciclo = Ciclo::Semanal;
    let ya = [
        fecha("2026-12-01"),
        fecha("2026-12-08"),
        fecha("2026-12-15"),
    ];
    let (corregida, movidas) = corregir(&s, "2026-12-03", &ya);
    assert_eq!(textos(&movidas), ["2026-12-03", "2026-12-10", "2026-12-17"]);
    assert!(dividir(&corregida, "2026-12-17", &movidas).is_empty());
}

#[test]
fn corregir_durante_una_pausa_mueve_la_deuda_y_el_inicio_de_la_pausa() {
    let s = compartida("2026-08-10");
    let ya = [fecha("2026-08-10"), fecha("2026-09-10")];
    let pausada = pausar(&s, Estado::Pausada, fecha("2026-09-10")).unwrap();
    let (corregida, movidas) = corregir(&pausada, "2026-08-14", &ya);
    assert_eq!(textos(&movidas), ["2026-08-14", "2026-09-14"]);
    assert_eq!(corregida.pausas[0].desde, fecha("2026-09-15"));
    let activa = reanudar(&corregida, None, fecha("2026-12-01")).unwrap();
    assert_eq!(
        dias(&dividir(&activa, "2026-12-20", &movidas)),
        ["2026-12-14"]
    );
}

#[test]
fn corregir_mueve_tambien_las_tasas_guardadas() {
    let mut s = suscripcion("a", Ciclo::Mensual, "2026-11-10");
    s.tasas_de_cobros = vec![TasasDeCobro {
        fecha: fecha("2026-12-10"),
        tasas: Vec::new(),
    }];
    let (corregida, _) = corregir(&s, "2026-11-12", &[]);
    assert_eq!(corregida.tasas_de_cobros[0].fecha, fecha("2026-12-12"));
}

#[test]
fn la_comision_solo_se_suma_al_pagar_en_otra_moneda() {
    let contexto = |cargos_incluidos: Vec<CargoIncluido>| Contexto {
        moneda: Moneda::COP,
        tasas: vec![Tasa {
            moneda: Moneda::COP,
            por_dolar: "4000".parse().unwrap(),
            cargos_incluidos,
        }],
        cargos: vec![Cargo {
            id: "comision_tarjeta".to_owned(),
            nombre: "Comisión".to_owned(),
            clase: ClaseCargo::Comision,
            porcentaje: Some("3".parse().unwrap()),
            base: motor::BaseCargo::PrecioConImpuestos,
        }],
        ..contexto("2026-12-15")
    };
    let total = |s: &Suscripcion| {
        let proximo = proximo_con_costo(&con_cargos(s), &contexto(Vec::new()))
            .unwrap()
            .unwrap();
        match proximo.resultado {
            ResultadoCosto::Calculado { costo } => costo.total,
            ResultadoCosto::NoDisponible { error } => panic!("{error}"),
        }
    };
    let mut s = suscripcion("a", Ciclo::Mensual, "2026-01-10");
    s.precios = vec![precio("2026-01-10", 10_000_000, Moneda::COP)];
    assert_eq!(total(&s), 10_000_000);
    s.precios = vec![precio("2026-01-10", 1_000, Moneda::USD)];
    assert_eq!(total(&s), 4_120_000);
}

#[test]
fn una_tasa_guardada_con_un_cargo_que_ya_no_aplica_se_reemplaza_por_la_actual() {
    let mut s = suscripcion("a", Ciclo::Mensual, "2026-11-10");
    s.tasas_de_cobros = vec![TasasDeCobro {
        fecha: fecha("2026-12-10"),
        tasas: vec![Tasa {
            moneda: Moneda::ARS,
            por_dolar: "1900".parse().unwrap(),
            cargos_incluidos: vec![CargoIncluido {
                cargo_id: "percepcion".to_owned(),
                porcentaje: "30".parse().unwrap(),
            }],
        }],
    }];
    let contexto = Contexto {
        moneda: Moneda::ARS,
        tasas: vec![Tasa {
            moneda: Moneda::ARS,
            por_dolar: "1450".parse().unwrap(),
            cargos_incluidos: Vec::new(),
        }],
        ..contexto("2026-12-15")
    };
    let mes = resumen_de_gastos(&[con_cargos(&s)], &contexto).unwrap().mes;
    assert_eq!((mes.sin_costo, mes.total), (0, 1_740_000));
}

#[test]
fn cambiar_el_ciclo_en_febrero_conserva_el_dia_31() {
    let s = suscripcion("a", Ciclo::Mensual, "2026-01-31");
    let hoy = fecha("2026-02-28");
    let siguientes = |ciclo| textos(&siguientes_con_ciclo(&s, ciclo, hoy, 3).unwrap());
    assert_eq!(
        siguientes(Ciclo::CadaNMeses { meses: 2 }),
        ["2026-04-30", "2026-06-30", "2026-08-31"]
    );
    assert_eq!(
        siguientes(Ciclo::Mensual),
        ["2026-03-31", "2026-04-30", "2026-05-31"]
    );
    assert_eq!(
        siguientes(Ciclo::Anual),
        ["2027-02-28", "2028-02-28", "2029-02-28"]
    );
    assert_eq!(siguientes(Ciclo::CadaNDias { dias: 30 })[0], "2026-03-30");
}

#[test]
fn en_un_porcentaje_el_punto_y_la_coma_son_decimales() {
    for (texto, esperado) in [
        ("3.125", "3.125"),
        ("3,125", "3.125"),
        ("19", "19"),
        ("0,5", "0.5"),
        (" 07 ", "7"),
        ("21.", "21"),
    ] {
        assert_eq!(leer_porcentaje(texto).unwrap().to_string(), esperado);
    }
    for malo in ["", ",", ".5", "-3", "1.234,5", "3 %", "abc"] {
        assert!(leer_porcentaje(malo).is_err(), "{malo}");
    }
}
