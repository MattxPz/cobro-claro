pub const TITULO: &str = "Cobro Claro";

pub const DIAS: [&str; 7] = [
    "lunes",
    "martes",
    "miércoles",
    "jueves",
    "viernes",
    "sábado",
    "domingo",
];

pub const MESES: [&str; 12] = [
    "enero",
    "febrero",
    "marzo",
    "abril",
    "mayo",
    "junio",
    "julio",
    "agosto",
    "septiembre",
    "octubre",
    "noviembre",
    "diciembre",
];

pub mod aviso {
    pub fn asunto_uno(servicio: &str) -> String {
        format!("Mañana te cobran {servicio}")
    }
    pub fn asunto_varios(cantidad: usize) -> String {
        format!("Mañana tienes {cantidad} cobros")
    }
    pub fn titulo(fecha: &str) -> String {
        format!("Mañana, {fecha}, te cobran:")
    }
    pub const CANCELAR: &str = "Si no quieres seguir con alguno, cancélalo hoy.";
    pub const MOTIVO: &str =
        "Recibes este correo porque activaste los avisos por correo en Cobro Claro.";
    pub const BAJA: &str = "Darme de baja y borrar mis datos";
}

pub mod confirmacion {
    pub const ASUNTO: &str = "Confirma tus avisos de Cobro Claro";
    pub const TITULO: &str = "¿Quieres recibir avisos de tus cobros?";
    pub const EXPLICA: &str = "Alguien escribió este correo en Cobro Claro para recibir un aviso el día antes de cada cobro. Si fuiste tú, confírmalo.";
    pub const BOTON: &str = "Revisar y confirmar";
    pub const VENCE: &str =
        "El enlace vence en 24 horas. Si no fuiste tú, no hagas nada: borraremos la solicitud.";
    pub const BAJA: &str = "Borrar la solicitud ahora";
}

pub mod paginas {
    pub const CONFIRMAR_TITULO: &str = "Confirma tus avisos";
    pub const CONFIRMAR_DETALLE: &str = "Te enviaremos un correo la mañana anterior a tus cobros. Guardamos tu correo, tu zona horaria y la fecha y el nombre de cada aviso.";
    pub const CONFIRMAR_BOTON: &str = "Confirmar y recibir avisos";
    pub const CONFIRMADO_TITULO: &str = "Listo, avisos activados";
    pub const CONFIRMADO_DETALLE: &str = "Ya puedes cerrar esta página. Si antes usabas otro dispositivo con este correo, ahora los avisos salen de este.";
    pub const VENCIDO_TITULO: &str = "Este enlace ya no sirve";
    pub const VENCIDO_DETALLE: &str =
        "Venció o ya lo usaste. Si no recibes avisos, vuelve a escribir tu correo en Cobro Claro.";
    pub const BAJA_TITULO: &str = "¿Dejar de recibir avisos por correo?";
    pub const BAJA_DETALLE: &str = "Borraremos tu correo, tu zona horaria y tus avisos de nuestro servidor. Lo que tienes en la app no cambia.";
    pub const BAJA_BOTON: &str = "Darme de baja";
    pub const DADO_DE_BAJA_TITULO: &str = "Listo, no recibirás más avisos";
    pub const DADO_DE_BAJA_DETALLE: &str = "No quedan datos asociados a este enlace.";
    pub const FALLA_TITULO: &str = "No pudimos hacerlo";
    pub const FALLA_DETALLE: &str = "Espera unos minutos y vuelve a intentarlo.";
    pub const PERDIDA_TITULO: &str = "No encontramos esta página";
    pub const PERDIDA_DETALLE: &str = "Revisa que el enlace del correo esté completo.";
}
