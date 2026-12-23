use std::collections::BTreeSet;
use std::net::{IpAddr, Ipv6Addr};

use jiff::civil::Date;
use serde::{Deserialize, Serialize};

use crate::horario::{leer_fecha, sumar_dias, zona_conocida};

pub const MAX_CUERPO: usize = 96 * 1024;
pub const MAX_AVISOS: usize = 200;
pub const MAX_SERVICIO: usize = 80;
const MAX_DIAS: i64 = 62;
const MAX_CORREO: usize = 254;
const MAX_LOCAL: usize = 64;
const MAX_ETIQUETA: usize = 63;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AvisoRecibido {
    fecha: String,
    servicio: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RegistroRecibido {
    correo: String,
    zona: String,
    avisos: Vec<AvisoRecibido>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ListaRecibida {
    zona: String,
    avisos: Vec<AvisoRecibido>,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Aviso {
    pub fecha: String,
    pub servicio: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Lista {
    pub zona: String,
    pub avisos: BTreeSet<Aviso>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Registro {
    pub correo: String,
    pub lista: Lista,
}

pub fn leer_registro(cuerpo: &[u8], hoy: Date) -> Option<Registro> {
    let recibido: RegistroRecibido = serde_json::from_slice(cuerpo).ok()?;
    Some(Registro {
        correo: leer_correo(&recibido.correo)?,
        lista: validar_lista(&recibido.zona, recibido.avisos, hoy)?,
    })
}

pub fn leer_lista(cuerpo: &[u8], hoy: Date) -> Option<Lista> {
    let recibida: ListaRecibida = serde_json::from_slice(cuerpo).ok()?;
    validar_lista(&recibida.zona, recibida.avisos, hoy)
}

fn validar_lista(zona: &str, avisos: Vec<AvisoRecibido>, hoy: Date) -> Option<Lista> {
    if avisos.len() > MAX_AVISOS {
        return None;
    }
    let validas = sumar_dias(hoy, -1)?..=sumar_dias(hoy, MAX_DIAS)?;
    let avisos = avisos
        .into_iter()
        .map(|AvisoRecibido { fecha, servicio }| {
            let servicio = servicio.trim();
            (validas.contains(&leer_fecha(&fecha)?) && nombre_valido(servicio)).then(|| Aviso {
                servicio: servicio.to_owned(),
                fecha,
            })
        })
        .collect::<Option<_>>()?;
    Some(Lista {
        zona: zona_conocida(zona)?,
        avisos,
    })
}

fn nombre_valido(nombre: &str) -> bool {
    !nombre.is_empty()
        && nombre.chars().count() <= MAX_SERVICIO
        && !nombre.chars().any(|letra| {
            letra.is_control()
                || matches!(letra,
                    '\u{200b}'..='\u{200f}'
                    | '\u{2028}'..='\u{202e}'
                    | '\u{2060}'..='\u{206f}'
                    | '\u{feff}')
        })
}

pub fn leer_correo(texto: &str) -> Option<String> {
    let correo = texto.trim().to_ascii_lowercase();
    if correo.len() > MAX_CORREO {
        return None;
    }
    let (local, dominio) = correo.split_once('@')?;
    let local_valido = !local.is_empty()
        && local.len() <= MAX_LOCAL
        && !local.starts_with('.')
        && !local.ends_with('.')
        && !local.contains("..")
        && local
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"!#$%&'*+-/=?^_`{|}~.".contains(&byte));
    let etiquetas: Vec<&str> = dominio.split('.').collect();
    let dominio_valido = etiquetas.len() >= 2
        && etiquetas.iter().all(|etiqueta| {
            !etiqueta.is_empty()
                && etiqueta.len() <= MAX_ETIQUETA
                && !etiqueta.starts_with('-')
                && !etiqueta.ends_with('-')
                && etiqueta
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        })
        && etiquetas
            .last()
            .is_some_and(|final_| final_.bytes().any(|byte| byte.is_ascii_alphabetic()));
    (local_valido && dominio_valido).then_some(correo)
}

pub fn buzon(correo: &str) -> String {
    let Some((local, dominio)) = correo.split_once('@') else {
        return correo.to_owned();
    };
    let base = local.split('+').next().unwrap_or(local);
    if matches!(dominio, "gmail.com" | "googlemail.com") {
        format!("{}@gmail.com", base.replace('.', ""))
    } else {
        format!("{base}@{dominio}")
    }
}

pub fn origen_de_red(direccion: Option<&str>) -> String {
    match direccion.and_then(|texto| texto.trim().parse::<IpAddr>().ok()) {
        Some(IpAddr::V4(direccion)) => direccion.to_string(),
        Some(IpAddr::V6(direccion)) => {
            let [a, b, c, d, ..] = direccion.segments();
            Ipv6Addr::new(a, b, c, d, 0, 0, 0, 0).to_string()
        }
        None => "desconocido".to_owned(),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn hoy() -> Date {
        leer_fecha("2026-12-08").unwrap()
    }

    fn registro(correo: &str, zona: &str, fecha: &str, servicio: &str) -> Option<Registro> {
        let cuerpo = serde_json::json!({
            "correo": correo,
            "zona": zona,
            "avisos": [{ "fecha": fecha, "servicio": servicio }],
        });
        leer_registro(cuerpo.to_string().as_bytes(), hoy())
    }

    #[test]
    fn acepta_correos_normales() {
        for (escrito, esperado) in [
            (" Ana@Example.COM ", "ana@example.com"),
            ("a.b+c@sub.example.co", "a.b+c@sub.example.co"),
            ("o'neil@example.com", "o'neil@example.com"),
        ] {
            assert_eq!(leer_correo(escrito).as_deref(), Some(esperado));
        }
    }

    #[test]
    fn rechaza_correos_peligrosos_o_mal_escritos() {
        let largo = format!("{}@example.com", "a".repeat(65));
        for malo in [
            "",
            "ana",
            "ana@",
            "@example.com",
            "ana@localhost",
            "ana@127.0.0.1",
            "ana@example..com",
            "ana@-example.com",
            "ana@example.com,beto@example.com",
            "ana@example.com\r\nBcc: beto@example.com",
            "Ana <ana@example.com>",
            "ana@example.com beto@example.com",
            "a\"b@example.com",
            ".ana@example.com",
            "ana@@example.com",
            "añá@example.com",
            &largo,
        ] {
            assert_eq!(leer_correo(malo), None, "{malo}");
        }
    }

    #[test]
    fn las_variantes_de_un_buzon_cuentan_como_uno() {
        assert_eq!(buzon("a.n.a+1@gmail.com"), "ana@gmail.com");
        assert_eq!(buzon("ana@googlemail.com"), "ana@gmail.com");
        assert_eq!(buzon("a.n.a+1@example.com"), "a.n.a@example.com");
    }

    #[test]
    fn una_red_ipv6_cuenta_como_un_solo_origen() {
        assert_eq!(
            origen_de_red(Some("2001:db8:1:2:aaaa::1")),
            origen_de_red(Some("2001:db8:1:2:bbbb::2"))
        );
        assert_ne!(
            origen_de_red(Some("2001:db8:1:2::1")),
            origen_de_red(Some("2001:db8:1:3::1"))
        );
        assert_eq!(origen_de_red(Some("203.0.113.7")), "203.0.113.7");
        assert_eq!(origen_de_red(Some("x")), "desconocido");
    }

    #[test]
    fn valida_zona_fechas_y_nombres() {
        let bueno = registro(
            "ana@example.com",
            "America/Lima",
            "2026-12-09",
            " Música & más ",
        );
        let avisos = bueno.unwrap().lista.avisos;
        assert_eq!(avisos.first().unwrap().servicio, "Música & más");
        for (zona, fecha, servicio) in [
            ("Marte/Base", "2026-12-09", "Cine"),
            ("America/Lima", "2026-12-06", "Cine"),
            ("America/Lima", "2027-02-09", "Cine"),
            ("America/Lima", "2026-13-09", "Cine"),
            ("America/Lima", "2026-12-09", "  "),
            ("America/Lima", "2026-12-09", "Cine\r\nBcc: x@example.com"),
            ("America/Lima", "2026-12-09", "Cine\u{202e}gpj"),
            ("America/Lima", "2026-12-09", &"a".repeat(81)),
        ] {
            assert_eq!(
                registro("ana@example.com", zona, fecha, servicio),
                None,
                "{zona} {fecha} {servicio}"
            );
        }
    }

    #[test]
    fn rechaza_campos_que_no_debe_guardar() {
        for cuerpo in [
            r#"{"correo":"ana@example.com","zona":"UTC","avisos":[],"moneda":"COP"}"#,
            r#"{"correo":"ana@example.com","zona":"UTC","avisos":[{"fecha":"2026-12-09","servicio":"Cine","precio":"10"}]}"#,
            r#"{"correo":["ana@example.com"],"zona":"UTC","avisos":[]}"#,
            "no es json",
        ] {
            assert_eq!(leer_registro(cuerpo.as_bytes(), hoy()), None, "{cuerpo}");
        }
    }

    #[test]
    fn limita_la_cantidad_y_une_los_repetidos() {
        let lista = |cantidad: usize, distintos: bool| {
            let avisos: Vec<_> = (0..cantidad)
                .map(|numero| {
                    let servicio = if distintos { numero } else { 0 };
                    serde_json::json!({ "fecha": "2026-12-09", "servicio": format!("s{servicio}") })
                })
                .collect();
            let cuerpo = serde_json::json!({ "zona": "UTC", "avisos": avisos }).to_string();
            leer_lista(cuerpo.as_bytes(), hoy()).map(|lista| lista.avisos.len())
        };
        assert_eq!(lista(MAX_AVISOS, true), Some(MAX_AVISOS));
        assert_eq!(lista(MAX_AVISOS + 1, true), None);
        assert_eq!(lista(3, false), Some(1));
    }
}
