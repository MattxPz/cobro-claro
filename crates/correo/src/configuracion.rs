use worker::Env;

use crate::base::Topes;

pub struct Configuracion {
    pub direccion: String,
    pub remitente: String,
    pub origenes: Vec<String>,
    pub limite_diario: i64,
    pub limite_mensual: i64,
    pub secreto: String,
    pub clave_proveedor: String,
}

const LARGO_SECRETO: usize = 32;

impl Configuracion {
    pub fn leer(env: &Env) -> Option<Self> {
        let variable = |nombre: &str| {
            let valor = env.var(nombre).ok()?.to_string();
            (!valor.trim().is_empty()).then(|| valor.trim().to_owned())
        };
        let limite = |nombre: &str| variable(nombre)?.parse().ok().filter(|&limite| limite > 0);
        let secreto = env.secret("SECRETO").ok()?.to_string().trim().to_owned();
        Some(Self {
            direccion: variable("DIRECCION_PUBLICA")?
                .trim_end_matches('/')
                .to_owned(),
            remitente: variable("REMITENTE")?,
            origenes: variable("ORIGENES")?
                .split(',')
                .map(|origen| origen.trim().to_owned())
                .collect(),
            limite_diario: limite("LIMITE_DIARIO")?,
            limite_mensual: limite("LIMITE_MENSUAL")?,
            secreto: (secreto.len() >= LARGO_SECRETO).then_some(secreto)?,
            clave_proveedor: env
                .secret("RESEND_API_KEY")
                .ok()?
                .to_string()
                .trim()
                .to_owned(),
        })
    }

    pub fn topes(&self) -> Topes {
        Topes {
            diario: self.limite_diario,
            mensual: self.limite_mensual,
        }
    }

    pub fn topes_de_registro(&self) -> Topes {
        Topes {
            diario: self.limite_diario * 4 / 5,
            mensual: self.limite_mensual * 4 / 5,
        }
    }
}
