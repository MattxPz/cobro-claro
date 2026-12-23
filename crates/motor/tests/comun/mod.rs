use motor::{Ciclo, Estado, Fecha, Moneda, PrecioVigente, Suscripcion};

pub fn fecha(texto: &str) -> Fecha {
    texto.parse().unwrap()
}

pub fn precio(desde: &str, monto: i64, moneda: Moneda) -> PrecioVigente {
    PrecioVigente {
        desde: fecha(desde),
        monto,
        moneda,
    }
}

pub fn suscripcion(id: &str, ciclo: Ciclo, primer_cobro: &str) -> Suscripcion {
    Suscripcion {
        id: id.to_owned(),
        nombre: "Servicio".to_owned(),
        categoria: "video".to_owned(),
        precios: vec![precio(primer_cobro, 1_200, Moneda::USD)],
        ciclo,
        primer_cobro: fecha(primer_cobro),
        calendarios: Vec::new(),
        pausas: Vec::new(),
        empezo_como_prueba: false,
        estado: Estado::Activa,
        enlace_cancelacion: None,
        tasas_de_cobros: Vec::new(),
        participantes: Vec::new(),
        repartos: Vec::new(),
    }
}
