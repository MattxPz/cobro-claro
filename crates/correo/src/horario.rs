use jiff::civil::Date;
use jiff::tz::TimeZone;
use jiff::{Timestamp, ToSpan};

pub const HORA: i64 = 60 * 60 * 1000;
pub const DIA: i64 = 24 * HORA;
const PRIMERA_HORA: i8 = 8;
const ULTIMA_HORA: i8 = 12;
const LARGO_ZONA: usize = 64;

pub fn zona_conocida(nombre: &str) -> Option<String> {
    if nombre.is_empty() || nombre.len() > LARGO_ZONA {
        return None;
    }
    let zona = TimeZone::get(nombre).ok()?;
    zona.iana_name().map(str::to_owned)
}

pub fn dia_utc(ahora: i64) -> Option<Date> {
    Some(
        Timestamp::from_millisecond(ahora)
            .ok()?
            .to_zoned_datetime(TimeZone::UTC)
            .date(),
    )
}

pub fn dia_si_es_de_manana(ahora: i64, zona: &str) -> Option<Date> {
    let local = Timestamp::from_millisecond(ahora)
        .ok()?
        .to_zoned_datetime(TimeZone::get(zona).ok()?);
    (PRIMERA_HORA..ULTIMA_HORA)
        .contains(&local.hour())
        .then(|| local.date())
}

pub fn sumar_dias(fecha: Date, dias: i64) -> Option<Date> {
    fecha.checked_add(dias.days()).ok()
}

pub fn leer_fecha(texto: &str) -> Option<Date> {
    let fecha: Date = (texto.len() == 10).then(|| texto.parse().ok())??;
    (fecha.to_string() == texto).then_some(fecha)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn instante(texto: &str) -> i64 {
        texto.parse::<Timestamp>().unwrap().as_millisecond()
    }

    #[test]
    fn solo_es_la_manana_local_entre_las_ocho_y_las_doce() {
        for (momento, zona, esperado) in [
            ("2026-12-08T12:59:59Z", "America/Bogota", None),
            ("2026-12-08T13:00:00Z", "America/Bogota", Some("2026-12-08")),
            ("2026-12-08T16:59:59Z", "America/Bogota", Some("2026-12-08")),
            ("2026-12-08T17:00:00Z", "America/Bogota", None),
            (
                "2026-12-08T11:00:00Z",
                "America/Santiago",
                Some("2026-12-08"),
            ),
            ("2026-07-08T11:00:00Z", "America/Santiago", None),
            (
                "2026-07-08T12:00:00Z",
                "America/Santiago",
                Some("2026-07-08"),
            ),
            (
                "2026-12-08T22:00:00Z",
                "Pacific/Auckland",
                Some("2026-12-09"),
            ),
            (
                "2026-12-08T13:00:00Z",
                "America/Buenos_Aires",
                Some("2026-12-08"),
            ),
        ] {
            assert_eq!(
                dia_si_es_de_manana(instante(momento), zona).map(|dia| dia.to_string()),
                esperado.map(str::to_owned),
                "{momento} {zona}"
            );
        }
    }

    #[test]
    fn solo_acepta_zonas_que_existen() {
        assert_eq!(
            zona_conocida("america/bogota").as_deref(),
            Some("America/Bogota")
        );
        for mala in [
            "",
            "Marte/Base",
            "../../etc/passwd",
            "'; DROP TABLE personas",
        ] {
            assert_eq!(zona_conocida(mala), None, "{mala}");
        }
        assert_eq!(zona_conocida(&"a".repeat(1000)), None);
    }

    #[test]
    fn solo_acepta_fechas_escritas_como_ano_mes_y_dia() {
        assert!(leer_fecha("2028-02-29").is_some());
        for mala in [
            "2026-02-29",
            "2026-2-9",
            "20260209",
            "2026-02-09T00:00",
            "hoy",
            "",
        ] {
            assert!(leer_fecha(mala).is_none(), "{mala}");
        }
    }
}
