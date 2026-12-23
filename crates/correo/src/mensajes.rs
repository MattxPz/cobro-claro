use jiff::civil::Date;
use serde::Serialize;

use crate::horario::sumar_dias;
use crate::textos::{DIAS, MESES, TITULO, aviso, confirmacion};

#[derive(Debug, Serialize)]
pub struct Mensaje {
    pub from: String,
    pub to: [String; 1],
    pub subject: String,
    pub html: String,
    pub text: String,
    pub headers: Cabeceras,
}

#[derive(Debug, Serialize)]
pub struct Cabeceras {
    #[serde(rename = "List-Unsubscribe")]
    baja: String,
    #[serde(rename = "List-Unsubscribe-Post")]
    baja_en_un_clic: &'static str,
}

impl Cabeceras {
    fn nuevas(enlace: &str) -> Self {
        Self {
            baja: format!("<{enlace}>"),
            baja_en_un_clic: "List-Unsubscribe=One-Click",
        }
    }
}

const ESTILO: &str = ":root{color-scheme:light dark}\
@media (prefers-color-scheme:dark){\
.fondo{background:#10191e!important}\
.tinta{color:#e8eef0!important}\
.suave{color:#a4b5bc!important}\
.raya{border-color:#2b3a42!important}\
.boton{background:#ffe6d3!important;color:#43230d!important}}";

pub fn escapar(texto: &str) -> String {
    let mut limpio = String::with_capacity(texto.len());
    for letra in texto.chars() {
        match letra {
            '&' => limpio.push_str("&amp;"),
            '<' => limpio.push_str("&lt;"),
            '>' => limpio.push_str("&gt;"),
            '"' => limpio.push_str("&quot;"),
            '\'' => limpio.push_str("&#39;"),
            _ => limpio.push(letra),
        }
    }
    limpio
}

pub fn fecha_escrita(fecha: Date) -> String {
    let dia = usize::from(fecha.weekday().to_monday_zero_offset().unsigned_abs());
    let mes = usize::from(fecha.month().unsigned_abs()).saturating_sub(1);
    format!(
        "{} {} de {}",
        DIAS.get(dia).unwrap_or(&""),
        fecha.day(),
        MESES.get(mes).unwrap_or(&"")
    )
}

fn plantilla(titulo: &str, contenido: &str, pie: &str) -> String {
    format!(
        "<!doctype html><html lang=\"es\"><head><meta charset=\"utf-8\">\
<meta name=\"viewport\" content=\"width=device-width\">\
<meta name=\"color-scheme\" content=\"light dark\">\
<meta name=\"supported-color-schemes\" content=\"light dark\">\
<title>{TITULO}</title><style>{ESTILO}</style></head>\
<body class=\"fondo\" style=\"margin:0;background:#f7f9f9\">\
<div class=\"fondo tinta\" style=\"background:#f7f9f9;color:#16242b;padding:24px 16px;\
font-family:Overpass,system-ui,-apple-system,'Segoe UI',Roboto,Arial,sans-serif;\
font-size:16px;line-height:1.5\">\
<div style=\"max-width:32rem\">\
<p style=\"margin:0 0 24px;font-weight:800\">{TITULO}</p>\
<h1 style=\"margin:0 0 16px;font-size:24px;line-height:1.2\">{titulo}</h1>\
{contenido}\
<div class=\"suave raya\" style=\"margin-top:32px;padding-top:16px;\
border-top:1px solid #d5dddf;color:#4d5f68;font-size:14px\">{pie}</div>\
</div></div></body></html>"
    )
}

pub fn de_aviso(
    remitente: &str,
    correo: &str,
    dia: Date,
    servicios: &[String],
    enlace_baja: &str,
) -> Option<Mensaje> {
    let titulo = aviso::titulo(&fecha_escrita(sumar_dias(dia, 1)?));
    let asunto = match servicios {
        [] => return None,
        [unico] => aviso::asunto_uno(unico),
        varios => aviso::asunto_varios(varios.len()),
    };
    let filas: String = servicios
        .iter()
        .map(|servicio| {
            format!(
                "<li class=\"raya\" style=\"padding:12px 0;border-top:1px solid #d5dddf;\
font-weight:600\">{}</li>",
                escapar(servicio)
            )
        })
        .collect();
    let lista: String = servicios
        .iter()
        .map(|servicio| format!("- {servicio}\n"))
        .collect();
    let baja = escapar(enlace_baja);
    Some(Mensaje {
        from: remitente.to_owned(),
        to: [correo.to_owned()],
        subject: asunto,
        html: plantilla(
            &titulo,
            &format!(
                "<ul style=\"margin:0 0 16px;padding:0;list-style:none\">{filas}</ul>\
<p style=\"margin:0\">{}</p>",
                aviso::CANCELAR
            ),
            &format!(
                "<p style=\"margin:0 0 8px\">{}</p>\
<p style=\"margin:0\"><a class=\"suave\" style=\"color:#4d5f68\" href=\"{baja}\">{}</a></p>",
                aviso::MOTIVO,
                aviso::BAJA
            ),
        ),
        text: format!(
            "{titulo}\n\n{lista}\n{}\n\n{}\n{}: {enlace_baja}\n",
            aviso::CANCELAR,
            aviso::MOTIVO,
            aviso::BAJA
        ),
        headers: Cabeceras::nuevas(enlace_baja),
    })
}

pub fn de_confirmacion(remitente: &str, correo: &str, enlace: &str, enlace_baja: &str) -> Mensaje {
    Mensaje {
        from: remitente.to_owned(),
        to: [correo.to_owned()],
        subject: confirmacion::ASUNTO.to_owned(),
        html: plantilla(
            confirmacion::TITULO,
            &format!(
                "<p style=\"margin:0 0 24px\">{}</p>\
<p style=\"margin:0\"><a class=\"boton\" style=\"display:inline-block;padding:12px 20px;\
border-radius:24px;background:#1d1206;color:#ffffff;font-weight:600;text-decoration:none\" \
href=\"{}\">{}</a></p>",
                confirmacion::EXPLICA,
                escapar(enlace),
                confirmacion::BOTON
            ),
            &format!(
                "<p style=\"margin:0 0 8px\">{}</p>\
<p style=\"margin:0\"><a class=\"suave\" style=\"color:#4d5f68\" href=\"{}\">{}</a></p>",
                confirmacion::VENCE,
                escapar(enlace_baja),
                confirmacion::BAJA
            ),
        ),
        text: format!(
            "{}\n\n{}\n\n{}: {enlace}\n\n{}\n{}: {enlace_baja}\n",
            confirmacion::TITULO,
            confirmacion::EXPLICA,
            confirmacion::BOTON,
            confirmacion::VENCE,
            confirmacion::BAJA
        ),
        headers: Cabeceras::nuevas(enlace_baja),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::horario::leer_fecha;

    const BAJA: &str = "https://correo.example/baja?clave=abc";

    fn mensaje(servicios: &[&str]) -> Mensaje {
        let servicios: Vec<String> = servicios.iter().map(|&nombre| nombre.to_owned()).collect();
        let dia = leer_fecha("2026-12-31").unwrap();
        de_aviso(
            "Cobro Claro <a@b.co>",
            "ana@example.com",
            dia,
            &servicios,
            BAJA,
        )
        .unwrap()
    }

    #[test]
    fn agrupa_los_cobros_y_escribe_la_fecha_del_dia_siguiente() {
        let varios = mensaje(&["Cine", "Música"]);
        assert_eq!(varios.subject, "Mañana tienes 2 cobros");
        assert!(
            varios
                .text
                .starts_with("Mañana, viernes 1 de enero, te cobran:\n\n- Cine\n- Música\n")
        );
        assert_eq!(mensaje(&["Cine"]).subject, "Mañana te cobran Cine");
    }

    #[test]
    fn escapa_los_nombres_en_el_html() {
        let ataque = "<img src=x onerror=\"alert('1')\"> & </li><a href=//malo>";
        let html = mensaje(&[ataque]).html;
        assert!(!html.contains("<img") && !html.contains("<a href=//malo"));
        assert!(html.contains(
            "&lt;img src=x onerror=&quot;alert(&#39;1&#39;)&quot;&gt; &amp; &lt;/li&gt;"
        ));
    }

    #[test]
    fn no_lleva_imagenes_ni_recursos_externos_y_permite_la_baja_en_un_clic() {
        let confirmacion =
            de_confirmacion("a@b.co", "ana@example.com", "https://c.example/x", BAJA);
        for mensaje in [mensaje(&["Cine"]), confirmacion] {
            for prohibido in ["<img", "<script", "url(", "@import", "<link", "src="] {
                assert!(!mensaje.html.contains(prohibido), "{prohibido}");
            }
            assert!(mensaje.html.contains("prefers-color-scheme:dark"));
            assert!(mensaje.html.contains(BAJA) && mensaje.text.contains(BAJA));
            let cabeceras = serde_json::to_value(&mensaje.headers).unwrap();
            assert_eq!(cabeceras["List-Unsubscribe"], format!("<{BAJA}>"));
            assert_eq!(
                cabeceras["List-Unsubscribe-Post"],
                "List-Unsubscribe=One-Click"
            );
        }
    }

    #[test]
    fn sin_cobros_no_hay_mensaje() {
        let dia = leer_fecha("2026-12-31").unwrap();
        assert!(de_aviso("a@b.co", "ana@example.com", dia, &[], BAJA).is_none());
    }
}
