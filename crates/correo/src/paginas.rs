use worker::{Response, Result};

use crate::textos::{TITULO, paginas};

pub const ESTILO: &str = ":root{color-scheme:light dark;--fondo:#f7f9f9;--tinta:#16242b;\
--boton:#1d1206;--sobre-boton:#ffffff;--foco:#0b5c86}\
@media (prefers-color-scheme:dark){:root{--fondo:#10191e;--tinta:#e8eef0;\
--boton:#ffe6d3;--sobre-boton:#43230d;--foco:#8fd0f5}}\
body{margin:0;padding:1.25rem 1rem;background:var(--fondo);color:var(--tinta);\
font:1.0625rem/1.5 system-ui,sans-serif}\
main{max-width:32rem}\
.marca{margin:0 0 2rem;font-weight:800}\
h1{margin:0 0 .75rem;font-size:1.75rem;line-height:1.15}\
p{margin:0 0 1.5rem}\
button{min-height:3rem;padding:0 1.25rem;border:0;border-radius:1.5rem;font:inherit;\
font-weight:600;cursor:pointer;background:var(--boton);color:var(--sobre-boton)}\
button:focus-visible{outline:3px solid var(--foco);outline-offset:2px}";

const POLITICA: &str = "default-src 'none'; style-src 'self'; form-action 'self'; \
frame-ancestors 'none'; base-uri 'none'";

pub struct Pagina {
    estado: u16,
    titulo: &'static str,
    detalle: &'static str,
    boton: Option<&'static str>,
}

pub const CONFIRMAR: Pagina = Pagina {
    estado: 200,
    titulo: paginas::CONFIRMAR_TITULO,
    detalle: paginas::CONFIRMAR_DETALLE,
    boton: Some(paginas::CONFIRMAR_BOTON),
};
pub const CONFIRMADO: Pagina = Pagina {
    estado: 200,
    titulo: paginas::CONFIRMADO_TITULO,
    detalle: paginas::CONFIRMADO_DETALLE,
    boton: None,
};
pub const VENCIDO: Pagina = Pagina {
    estado: 410,
    titulo: paginas::VENCIDO_TITULO,
    detalle: paginas::VENCIDO_DETALLE,
    boton: None,
};
pub const BAJA: Pagina = Pagina {
    estado: 200,
    titulo: paginas::BAJA_TITULO,
    detalle: paginas::BAJA_DETALLE,
    boton: Some(paginas::BAJA_BOTON),
};
pub const DADO_DE_BAJA: Pagina = Pagina {
    estado: 200,
    titulo: paginas::DADO_DE_BAJA_TITULO,
    detalle: paginas::DADO_DE_BAJA_DETALLE,
    boton: None,
};
pub const FALLA: Pagina = Pagina {
    estado: 503,
    titulo: paginas::FALLA_TITULO,
    detalle: paginas::FALLA_DETALLE,
    boton: None,
};
pub const PERDIDA: Pagina = Pagina {
    estado: 404,
    titulo: paginas::PERDIDA_TITULO,
    detalle: paginas::PERDIDA_DETALLE,
    boton: None,
};

impl Pagina {
    pub fn responder(&self) -> Result<Response> {
        let boton = self.boton.map_or_else(String::new, |boton| {
            format!("<form method=\"post\"><button type=\"submit\">{boton}</button></form>")
        });
        let html = format!(
            "<!doctype html><html lang=\"es\"><head><meta charset=\"utf-8\">\
<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
<title>{} · {TITULO}</title><link rel=\"stylesheet\" href=\"/estilo.css\"></head>\
<body><main><p class=\"marca\">{TITULO}</p><h1>{}</h1><p>{}</p>{boton}</main></body></html>",
            self.titulo, self.titulo, self.detalle
        );
        let respuesta = Response::from_html(html)?.with_status(self.estado);
        let cabeceras = respuesta.headers();
        cabeceras.set("Content-Security-Policy", POLITICA)?;
        cabeceras.set("Cache-Control", "no-store")?;
        cabeceras.set("Referrer-Policy", "no-referrer")?;
        cabeceras.set("X-Content-Type-Options", "nosniff")?;
        cabeceras.set("X-Robots-Tag", "noindex")?;
        Ok(respuesta)
    }
}

pub fn estilo() -> Result<Response> {
    let respuesta = Response::ok(ESTILO)?;
    let cabeceras = respuesta.headers();
    cabeceras.set("Content-Type", "text/css; charset=utf-8")?;
    cabeceras.set("Cache-Control", "public, max-age=3600")?;
    cabeceras.set("X-Content-Type-Options", "nosniff")?;
    Ok(respuesta)
}
