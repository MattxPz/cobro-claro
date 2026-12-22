mod comun;

use comun::{fecha, suscripcion};
use motor::{
    Ciclo, ErrorMotor, Estado, Fecha, MAX_DIAS_ANTICIPACION, Moneda, Suscripcion,
    avisos_pendientes, cobros_entre, proximo_cobro, pruebas_por_terminar, totales_del_mes,
};

fn fechas(suscripcion: &Suscripcion, desde: &str, hasta: &str) -> Vec<String> {
    cobros_entre(
        std::slice::from_ref(suscripcion),
        fecha(desde),
        fecha(hasta),
    )
    .unwrap()
    .iter()
    .map(|cobro| cobro.fecha.to_string())
    .collect()
}

#[test]
fn dia_31_cae_al_final_de_los_meses_cortos_y_vuelve_al_31() {
    let s = suscripcion("a", Ciclo::Mensual, "2026-01-31");
    assert_eq!(
        fechas(&s, "2026-01-01", "2026-05-31"),
        [
            "2026-01-31",
            "2026-02-28",
            "2026-03-31",
            "2026-04-30",
            "2026-05-31"
        ],
    );
}

#[test]
fn dias_29_y_30_recuperan_su_dia_despues_de_febrero() {
    let s29 = suscripcion("a", Ciclo::Mensual, "2026-01-29");
    let s30 = suscripcion("b", Ciclo::Mensual, "2026-01-30");
    assert_eq!(
        fechas(&s29, "2026-02-01", "2026-03-31"),
        ["2026-02-28", "2026-03-29"],
    );
    assert_eq!(
        fechas(&s30, "2028-02-01", "2028-03-31"),
        ["2028-02-29", "2028-03-30"],
    );
}

#[test]
fn anual_del_29_de_febrero() {
    let s = suscripcion("a", Ciclo::Anual, "2024-02-29");
    assert_eq!(
        fechas(&s, "2024-01-01", "2028-12-31"),
        [
            "2024-02-29",
            "2025-02-28",
            "2026-02-28",
            "2027-02-28",
            "2028-02-29"
        ],
    );
}

#[test]
fn anio_2100_no_es_bisiesto() {
    let s = suscripcion("a", Ciclo::Mensual, "2099-12-31");
    assert_eq!(fechas(&s, "2100-02-01", "2100-02-28"), ["2100-02-28"]);
}

#[test]
fn cambio_de_anio() {
    let semanal = suscripcion("a", Ciclo::Semanal, "2026-12-28");
    let mensual = suscripcion("b", Ciclo::Mensual, "2026-12-15");
    assert_eq!(
        fechas(&semanal, "2026-12-28", "2027-01-11"),
        ["2026-12-28", "2027-01-04", "2027-01-11"],
    );
    assert_eq!(fechas(&mensual, "2026-12-16", "2027-01-15"), ["2027-01-15"],);
}

#[test]
fn ciclos_largos() {
    let dias = suscripcion("a", Ciclo::CadaNDias { dias: 1_000 }, "2026-01-01");
    let meses = suscripcion("b", Ciclo::CadaNMeses { meses: 18 }, "2026-08-31");
    assert_eq!(
        fechas(&dias, "2026-01-02", "2031-12-31"),
        ["2028-09-27", "2031-06-24"],
    );
    assert_eq!(
        fechas(&meses, "2026-09-01", "2031-12-31"),
        ["2028-02-29", "2029-08-31", "2031-02-28"],
    );
}

#[test]
fn ciclo_mayor_que_el_calendario_solo_tiene_el_primer_cobro() {
    let s = suscripcion("a", Ciclo::CadaNMeses { meses: u32::MAX }, "2026-01-01");
    assert_eq!(fechas(&s, "2026-01-01", "9999-12-31"), ["2026-01-01"]);
    assert_eq!(
        proximo_cobro(&s, fecha("2026-01-02")),
        Err(ErrorMotor::FechaFueraDeRango),
    );
}

#[test]
fn proximo_cobro_incluye_la_fecha_de_partida() {
    let s = suscripcion("a", Ciclo::Mensual, "2026-01-31");
    let proximo = |desde| proximo_cobro(&s, fecha(desde)).unwrap().unwrap().fecha;
    assert_eq!(proximo("2020-01-01"), fecha("2026-01-31"));
    assert_eq!(proximo("2026-02-28"), fecha("2026-02-28"));
    assert_eq!(proximo("2026-03-01"), fecha("2026-03-31"));
}

#[test]
fn listas_vacias() {
    let hoy = fecha("2026-12-22");
    assert!(cobros_entre(&[], hoy, hoy).unwrap().is_empty());
    assert!(pruebas_por_terminar(&[], hoy, 7).unwrap().is_empty());
    assert!(avisos_pendientes(&[], hoy, &[7, 1]).unwrap().is_empty());
    assert!(totales_del_mes(&[], 2026, 12).unwrap().is_empty());
    let s = suscripcion("a", Ciclo::Mensual, "2026-12-22");
    assert!(avisos_pendientes(&[s], hoy, &[]).unwrap().is_empty());
}

#[test]
fn pausadas_y_canceladas_no_generan_nada() {
    let hoy = fecha("2026-12-22");
    for estado in [Estado::Pausada, Estado::Cancelada] {
        let mut s = suscripcion("a", Ciclo::Mensual, "2026-12-23");
        s.estado = estado;
        s.empezo_como_prueba = true;
        assert_eq!(proximo_cobro(&s, hoy).unwrap(), None);
        let lista = [s];
        assert!(
            cobros_entre(&lista, hoy, fecha("2027-12-31"))
                .unwrap()
                .is_empty()
        );
        assert!(pruebas_por_terminar(&lista, hoy, 30).unwrap().is_empty());
        assert!(avisos_pendientes(&lista, hoy, &[7]).unwrap().is_empty());
        assert!(totales_del_mes(&lista, 2026, 12).unwrap().is_empty());
    }
}

#[test]
fn pruebas_que_terminan_pronto() {
    let hoy = fecha("2026-12-28");
    let prueba = |id, primer| {
        let mut s = suscripcion(id, Ciclo::Mensual, primer);
        s.empezo_como_prueba = true;
        s
    };
    let lista = [
        prueba("lejos", "2027-01-05"),
        prueba("limite", "2027-01-04"),
        prueba("hoy", "2026-12-28"),
        prueba("pasada", "2026-12-27"),
        suscripcion("sin-prueba", Ciclo::Mensual, "2026-12-29"),
    ];
    let resultado: Vec<_> = pruebas_por_terminar(&lista, hoy, 7)
        .unwrap()
        .into_iter()
        .map(|p| (p.suscripcion_id, p.dias_restantes))
        .collect();
    assert_eq!(resultado, [("hoy".to_owned(), 0), ("limite".to_owned(), 7)]);
}

#[test]
fn solo_el_primer_cobro_marca_el_fin_de_la_prueba() {
    let mut s = suscripcion("a", Ciclo::Mensual, "2026-12-01");
    s.empezo_como_prueba = true;
    let cobros = cobros_entre(&[s], fecha("2026-12-01"), fecha("2027-01-01")).unwrap();
    let marcas: Vec<_> = cobros.iter().map(|c| c.fin_de_prueba).collect();
    assert_eq!(marcas, [true, false]);
}

#[test]
fn avisos_pendientes_segun_la_anticipacion() {
    let lista = [suscripcion("a", Ciclo::Mensual, "2027-01-01")];
    let ids = |hoy| -> Vec<String> {
        avisos_pendientes(&lista, fecha(hoy), &[1, 7, 7])
            .unwrap()
            .into_iter()
            .map(|aviso| aviso.id)
            .collect()
    };
    assert!(ids("2026-12-24").is_empty());
    assert_eq!(ids("2026-12-25"), ["a|2027-01-01|7"]);
    assert_eq!(ids("2026-12-31"), ["a|2027-01-01|7", "a|2027-01-01|1"]);
    assert_eq!(ids("2027-01-01"), ["a|2027-01-01|7", "a|2027-01-01|1"]);
    assert!(ids("2027-01-02").is_empty());
}

#[test]
fn anticipacion_cero_y_anticipacion_excesiva() {
    let lista = [suscripcion("a", Ciclo::Mensual, "2027-01-01")];
    let hoy = fecha("2027-01-01");
    assert_eq!(avisos_pendientes(&lista, hoy, &[0]).unwrap().len(), 1);
    assert_eq!(
        avisos_pendientes(&lista, hoy, &[MAX_DIAS_ANTICIPACION + 1]),
        Err(ErrorMotor::AnticipacionInvalida {
            dias: MAX_DIAS_ANTICIPACION + 1
        }),
    );
}

#[test]
fn totales_por_moneda_con_y_sin_decimales() {
    let mut semanal = suscripcion("a", Ciclo::Semanal, "2026-12-01");
    semanal.precios[0].monto = 100;
    let mut anual = suscripcion("b", Ciclo::Anual, "2026-03-15");
    anual.precios[0].moneda = Moneda::CLP;
    anual.precios[0].monto = 10_000;
    let futura = suscripcion("c", Ciclo::Mensual, "2027-01-01");
    let totales = totales_del_mes(&[anual, semanal, futura], 2026, 12).unwrap();
    let resumen: Vec<_> = totales
        .iter()
        .map(|t| (t.moneda, t.cobrado, t.prorrateado))
        .collect();
    assert_eq!(resumen, [(Moneda::USD, 500, 435), (Moneda::CLP, 0, 833)]);
    assert_eq!(Moneda::CLP.decimales(), 0);
    assert_eq!(Moneda::USD.decimales(), 2);
}

#[test]
fn prorrateo_redondea_la_mitad_hacia_arriba() {
    let mut s = suscripcion("a", Ciclo::CadaNMeses { meses: 2 }, "2026-01-01");
    s.precios[0].monto = 5;
    assert_eq!(totales_del_mes(&[s], 2026, 1).unwrap()[0].prorrateado, 3);
}

#[test]
fn las_sumas_que_se_desbordan_devuelven_error() {
    let grande = |id| {
        let mut s = suscripcion(id, Ciclo::Mensual, "2026-01-01");
        s.precios[0].monto = i64::MAX;
        s
    };
    assert_eq!(
        totales_del_mes(&[grande("a"), grande("b")], 2026, 1),
        Err(ErrorMotor::Desbordamiento {
            moneda: Moneda::USD
        }),
    );
    let mut diaria = grande("c");
    diaria.ciclo = Ciclo::CadaNDias { dias: 1 };
    assert!(totales_del_mes(&[diaria], 2026, 1).is_err());
}

#[test]
fn entradas_invalidas() {
    let hoy = fecha("2026-12-22");
    let mut negativa = suscripcion("a", Ciclo::Mensual, "2026-12-22");
    negativa.precios[0].monto = -1;
    assert_eq!(
        proximo_cobro(&negativa, hoy),
        Err(ErrorMotor::PrecioNegativo {
            suscripcion_id: "a".to_owned()
        }),
    );
    let sin_ciclo = suscripcion("b", Ciclo::CadaNDias { dias: 0 }, "2026-12-22");
    assert_eq!(
        proximo_cobro(&sin_ciclo, hoy),
        Err(ErrorMotor::CicloInvalido {
            suscripcion_id: "b".to_owned()
        }),
    );
    let repetida = suscripcion("c", Ciclo::Mensual, "2026-12-22");
    assert_eq!(
        cobros_entre(&[repetida.clone(), repetida], hoy, hoy),
        Err(ErrorMotor::IdDuplicado {
            suscripcion_id: "c".to_owned()
        }),
    );
    assert_eq!(
        cobros_entre(&[], hoy, fecha("2026-12-21")),
        Err(ErrorMotor::RangoInvalido),
    );
    assert_eq!(
        totales_del_mes(&[], 2026, 13),
        Err(ErrorMotor::MesInvalido {
            anio: 2026,
            mes: 13
        }),
    );
    for texto in ["2026-02-30", "2026-1-01", "2026-12-22T10:00:00", "hoy"] {
        assert!(texto.parse::<Fecha>().is_err(), "{texto}");
    }
}
