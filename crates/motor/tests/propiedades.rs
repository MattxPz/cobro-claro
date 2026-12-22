mod comun;

use std::collections::HashSet;

use comun::suscripcion;
use motor::{Ciclo, Fecha, Suscripcion, avisos_pendientes, cobros_entre, proximo_cobro};
use proptest::prelude::*;

fn fechas() -> impl Strategy<Value = Fecha> {
    (1990_i16..2100, 1_i8..=12, 1_i8..=31)
        .prop_filter_map("fecha inexistente", |(a, m, d)| Fecha::nueva(a, m, d).ok())
}

fn ciclos() -> impl Strategy<Value = Ciclo> {
    prop_oneof![
        Just(Ciclo::Semanal),
        Just(Ciclo::Mensual),
        Just(Ciclo::Anual),
        (1_u32..2_000).prop_map(|dias| Ciclo::CadaNDias { dias }),
        (1_u32..60).prop_map(|meses| Ciclo::CadaNMeses { meses }),
    ]
}

fn suscripciones() -> impl Strategy<Value = Vec<Suscripcion>> {
    prop::collection::vec((ciclos(), fechas()), 0..6).prop_map(|datos| {
        datos
            .into_iter()
            .enumerate()
            .map(|(indice, (ciclo, primero))| {
                suscripcion(&indice.to_string(), ciclo, &primero.to_string())
            })
            .collect()
    })
}

proptest! {
    #[test]
    fn cobros_ordenados_unicos_y_dentro_del_rango(
        lista in suscripciones(),
        a in fechas(),
        b in fechas(),
    ) {
        let (desde, hasta) = (a.min(b), a.max(b));
        let cobros = cobros_entre(&lista, desde, hasta).unwrap();
        for par in cobros.windows(2) {
            prop_assert!(
                (par[0].fecha, &par[0].suscripcion_id) < (par[1].fecha, &par[1].suscripcion_id)
            );
        }
        for cobro in &cobros {
            prop_assert!(desde <= cobro.fecha && cobro.fecha <= hasta);
        }
    }

    #[test]
    fn el_proximo_cobro_es_el_primero_del_rango(
        ciclo in ciclos(),
        primero in fechas(),
        desde in fechas(),
    ) {
        let s = suscripcion("a", ciclo, &primero.to_string());
        let proximo = proximo_cobro(&s, desde).unwrap().unwrap();
        prop_assert!(proximo.fecha >= desde);
        let lista = cobros_entre(&[s], desde, proximo.fecha).unwrap();
        prop_assert_eq!(lista, vec![proximo]);
    }

    #[test]
    fn avisos_con_identificadores_unicos_y_estables(
        lista in suscripciones(),
        hoy in fechas(),
        dias in prop::collection::vec(0_u32..40, 0..4),
    ) {
        let avisos = avisos_pendientes(&lista, hoy, &dias).unwrap();
        let ids: HashSet<_> = avisos.iter().map(|aviso| &aviso.id).collect();
        prop_assert_eq!(ids.len(), avisos.len());
        let mut invertida = lista.clone();
        invertida.reverse();
        prop_assert_eq!(avisos_pendientes(&invertida, hoy, &dias).unwrap(), avisos);
    }
}
