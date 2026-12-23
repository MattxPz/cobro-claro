mod comun;

use comun::{fecha, suscripcion};
use motor::{
    AjusteDeCobro, Calendario, Ciclo, ErrorMotor, Fecha, Moneda, OpcionDeAjuste, Suscripcion, Tasa,
    TasasDeCobro, cambiar_ritmo, cobros_entre, corregir_primer_cobro, deducir_ciclos, mover_cobro,
    opciones_de_ajuste, proximo_cobro, pruebas_por_terminar, siguientes_fechas, totales_del_mes,
    ultimo_cobro,
};
use proptest::prelude::*;

const TREINTA: Ciclo = Ciclo::CadaNDias { dias: 30 };

fn fechas(s: &Suscripcion, desde: &str, hasta: &str) -> Vec<String> {
    cobros_entre(std::slice::from_ref(s), fecha(desde), fecha(hasta))
        .unwrap()
        .iter()
        .map(|cobro| cobro.fecha.to_string())
        .collect()
}

fn textos(lista: &[Fecha]) -> Vec<String> {
    lista.iter().map(ToString::to_string).collect()
}

fn ajuste(s: &Suscripcion, real: &str, hoy: &str) -> AjusteDeCobro {
    opciones_de_ajuste(s, fecha(real), fecha(hoy)).unwrap()
}

fn mover(
    s: &Suscripcion,
    real: &str,
    hoy: &str,
    elegir: impl Fn(&OpcionDeAjuste) -> bool,
) -> Suscripcion {
    let opciones = ajuste(s, real, hoy).opciones;
    let eleccion = opciones.into_iter().find(elegir).unwrap();
    mover_cobro(s, fecha(real), fecha(hoy), &eleccion).unwrap()
}

#[test]
fn tigo_cada_30_dias_y_spotify_el_mismo_dia() {
    let muestra = |ciclo| textos(&siguientes_fechas(fecha("2026-12-10"), ciclo, 3).unwrap());
    assert_eq!(muestra(TREINTA), ["2027-01-09", "2027-02-08", "2027-03-10"]);
    assert_eq!(
        muestra(Ciclo::Mensual),
        ["2027-01-10", "2027-02-10", "2027-03-10"],
    );
}

#[test]
fn el_ciclo_se_deduce_de_dos_fechas() {
    let deducir = |a, b| deducir_ciclos(fecha(a), fecha(b)).unwrap();
    assert_eq!(deducir("2026-12-10", "2027-01-10"), [Ciclo::Mensual]);
    assert_eq!(deducir("2026-12-10", "2027-01-09"), [TREINTA]);
    assert_eq!(
        deducir("2026-11-10", "2026-12-10"),
        [Ciclo::Mensual, TREINTA]
    );
    assert_eq!(
        deducir("2027-02-10", "2027-03-10"),
        [Ciclo::Mensual, Ciclo::CadaNDias { dias: 28 }],
    );
    assert_eq!(deducir("2026-01-31", "2026-02-28")[0], Ciclo::Mensual);
    assert_eq!(deducir("2026-12-10", "2026-12-17"), [Ciclo::Semanal]);
    assert_eq!(deducir("2026-12-10", "2027-12-10"), [Ciclo::Anual]);
    assert_eq!(
        deducir("2026-12-10", "2027-03-10"),
        [Ciclo::CadaNMeses { meses: 3 }],
    );
    assert_eq!(
        deducir_ciclos(fecha("2026-12-10"), fecha("2026-12-10")),
        Err(ErrorMotor::RangoInvalido),
    );
}

#[test]
fn cambiar_el_ritmo_cuenta_desde_el_ultimo_cobro_y_respeta_el_pasado() {
    let s = suscripcion("a", Ciclo::Mensual, "2026-09-10");
    let nueva = cambiar_ritmo(&s, TREINTA, fecha("2026-12-22")).unwrap();
    assert_eq!(
        fechas(&nueva, "2026-09-01", "2027-02-28"),
        [
            "2026-09-10",
            "2026-10-10",
            "2026-11-10",
            "2026-12-10",
            "2027-01-09",
            "2027-02-08"
        ],
    );
    let vuelta = cambiar_ritmo(&nueva, Ciclo::Mensual, fecha("2026-12-22")).unwrap();
    assert_eq!(vuelta.calendarios.len(), 1);
    assert_eq!(fechas(&vuelta, "2027-01-01", "2027-01-31"), ["2027-01-10"]);
    let futura = suscripcion("b", Ciclo::Mensual, "2027-01-05");
    let futura = cambiar_ritmo(&futura, TREINTA, fecha("2026-12-22")).unwrap();
    assert!(futura.calendarios.is_empty());
    assert_eq!(futura.ciclo, TREINTA);
}

#[test]
fn un_retraso_de_una_vez_no_cambia_los_siguientes() {
    let s = suscripcion("a", Ciclo::Mensual, "2026-10-31");
    let datos = ajuste(&s, "2026-12-02", "2026-12-03");
    assert_eq!(datos.esperado, fecha("2026-11-30"));
    assert!(datos.opciones[0].como_siempre);
    let movida = mover(&s, "2026-12-02", "2026-12-03", |o| o.como_siempre);
    assert_eq!(
        fechas(&movida, "2026-10-01", "2027-03-31"),
        [
            "2026-10-31",
            "2026-12-02",
            "2026-12-31",
            "2027-01-31",
            "2027-02-28",
            "2027-03-31"
        ],
    );
    let corregida = mover(&movida, "2026-12-01", "2026-12-03", |o| o.como_siempre);
    assert_eq!(
        fechas(&corregida, "2026-11-01", "2027-01-31"),
        ["2026-12-01", "2026-12-31", "2027-01-31"],
    );
}

#[test]
fn si_cobran_a_los_30_dias_se_sugiere_esa_regla() {
    let s = suscripcion("a", Ciclo::Mensual, "2026-12-10");
    let datos = ajuste(&s, "2027-01-09", "2027-01-09");
    assert_eq!(datos.esperado, fecha("2027-01-10"));
    assert_eq!(datos.opciones[0].ciclo, TREINTA);
    assert_eq!(
        textos(&datos.opciones[0].siguientes),
        ["2027-02-08", "2027-03-10"],
    );
    let movida = mover(&s, "2027-01-09", "2027-01-09", |o| o.ciclo == TREINTA);
    assert_eq!(
        fechas(&movida, "2026-12-01", "2027-02-28"),
        ["2026-12-10", "2027-01-09", "2027-02-08"],
    );
    assert_eq!(
        totales_del_mes(&[movida], 2027, 1).unwrap()[0].prorrateado,
        1_217
    );
}

#[test]
fn el_dia_nuevo_puede_quedarse() {
    let s = suscripcion("a", Ciclo::Mensual, "2026-10-10");
    let movida = mover(&s, "2026-12-15", "2026-12-20", |o| {
        !o.como_siempre && o.ciclo == Ciclo::Mensual
    });
    assert_eq!(
        fechas(&movida, "2026-11-01", "2027-01-31"),
        ["2026-11-10", "2026-12-15", "2027-01-15"],
    );
    let ultimo = ultimo_cobro(&movida, fecha("2026-12-20")).unwrap().unwrap();
    assert_eq!(ultimo.fecha, fecha("2026-12-15"));
}

#[test]
fn mover_el_primer_cobro_conserva_prueba_precio_y_tasas() {
    let mut s = suscripcion("a", Ciclo::Mensual, "2026-12-10");
    s.empezo_como_prueba = true;
    s.tasas_de_cobros = vec![TasasDeCobro {
        fecha: fecha("2026-12-10"),
        tasas: vec![Tasa {
            moneda: Moneda::COP,
            por_dolar: "4000".parse().unwrap(),
            cargos_incluidos: Vec::new(),
        }],
    }];
    let antes = mover(&s, "2026-12-08", "2026-12-08", |o| o.como_siempre);
    let cobros = cobros_entre(
        std::slice::from_ref(&antes),
        fecha("2026-12-01"),
        fecha("2027-01-31"),
    )
    .unwrap();
    let marcas: Vec<_> = cobros.iter().map(|c| c.fin_de_prueba).collect();
    assert_eq!(marcas, [true, false]);
    assert_eq!(cobros[0].tasas.len(), 1);
    let prueba = pruebas_por_terminar(&[antes], fecha("2026-12-08"), 7).unwrap();
    assert_eq!(prueba[0].fecha_fin, fecha("2026-12-08"));
}

#[test]
fn ajustes_que_no_proceden() {
    let s = suscripcion("a", Ciclo::Mensual, "2026-09-10");
    let error = |real, hoy| opciones_de_ajuste(&s, fecha(real), fecha(hoy)).unwrap_err();
    assert!(matches!(
        error("2026-12-23", "2026-12-22"),
        ErrorMotor::CobroFuturo { .. }
    ));
    assert!(matches!(
        error("2026-12-10", "2026-12-22"),
        ErrorMotor::CobroSinCambio { .. }
    ));
    assert!(matches!(
        error("2026-11-12", "2026-12-22"),
        ErrorMotor::CobroNoReciente { .. }
    ));
    let inventada = OpcionDeAjuste {
        siguientes: Vec::new(),
        ciclo: Ciclo::Anual,
        como_siempre: false,
    };
    let hoy = fecha("2026-12-22");
    assert_eq!(
        mover_cobro(&s, fecha("2026-12-12"), hoy, &inventada),
        Err(ErrorMotor::AjusteInvalido),
    );
    let mut rota = s.clone();
    let calendario = Calendario {
        desde: hoy,
        ancla: hoy,
        ciclo: TREINTA,
    };
    rota.calendarios = vec![calendario, calendario];
    assert!(matches!(
        proximo_cobro(&rota, hoy),
        Err(ErrorMotor::CalendarioInvalido { .. })
    ));
}

#[test]
fn cambiar_la_primera_fecha_reinicia_el_calendario() {
    let s = suscripcion("a", Ciclo::Mensual, "2026-09-10");
    let s = cambiar_ritmo(&s, TREINTA, fecha("2026-12-22")).unwrap();
    let s = corregir_primer_cobro(&s, fecha("2026-12-01"), s.ciclo, &[])
        .unwrap()
        .suscripcion;
    assert!(s.calendarios.is_empty());
}

proptest! {
    #[test]
    fn mover_un_cobro_solo_sustituye_ese_cobro(
        dia in 1_i8..=31,
        retraso in -12_i64..=12,
        opcion in 0_usize..3,
        diario in any::<bool>(),
    ) {
        let primero = Fecha::nueva(2026, 1, dia).unwrap();
        let ciclo = if diario { TREINTA } else { Ciclo::Mensual };
        let s = suscripcion("a", ciclo, &primero.to_string());
        let todas = |s: &Suscripcion| -> Vec<Fecha> {
            cobros_entre(std::slice::from_ref(s), fecha("2026-01-01"), fecha("2027-06-30"))
                .unwrap()
                .iter()
                .map(|c| c.fecha)
                .collect()
        };
        let antes = todas(&s);
        let vecina = |f: Fecha, d: i64| {
            let base = siguientes_fechas(f, Ciclo::CadaNDias { dias: 1 }, 12).unwrap();
            match d {
                0 => f,
                d if d > 0 => base[usize::try_from(d).unwrap() - 1],
                d => {
                    let otra = cobros_entre(
                        &[suscripcion("d", Ciclo::CadaNDias { dias: 1 }, "2025-01-01")],
                        fecha("2025-01-01"),
                        f,
                    ).unwrap();
                    otra[otra.len() - 1 - usize::try_from(-d).unwrap()].fecha
                }
            }
        };
        let esperado = antes[5];
        let real = vecina(esperado, retraso);
        let hoy = real.max(esperado);
        let datos = opciones_de_ajuste(&s, real, hoy);
        prop_assume!(datos.is_ok());
        let datos = datos.unwrap();
        prop_assert_eq!(datos.esperado, esperado);
        let eleccion = &datos.opciones[opcion];
        let movida = mover_cobro(&s, real, hoy, eleccion).unwrap();
        let despues = todas(&movida);
        prop_assert!(despues.is_sorted_by(|a, b| a < b));
        prop_assert_eq!(&despues[..5], &antes[..5]);
        prop_assert_eq!(despues[5], real);
        prop_assert_eq!(&despues[6..8], &eleccion.siguientes[..]);
        if eleccion.como_siempre {
            prop_assert_eq!(&despues[6..], &antes[6..]);
        }
    }
}
