use motor::{Ciclo, Estado, Fecha, Moneda, Suscripcion};

pub fn fecha(texto: &str) -> Fecha {
    texto.parse().unwrap()
}

pub fn suscripcion(id: &str, ciclo: Ciclo, primer_cobro: &str) -> Suscripcion {
    Suscripcion {
        id: id.to_owned(),
        nombre: "Servicio".to_owned(),
        categoria: "video".to_owned(),
        precio: 1_200,
        moneda: Moneda::USD,
        ciclo,
        primer_cobro: fecha(primer_cobro),
        empezo_como_prueba: false,
        estado: Estado::Activa,
        enlace_cancelacion: None,
    }
}
