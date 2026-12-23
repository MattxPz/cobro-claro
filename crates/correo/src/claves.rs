use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use hmac::{Hmac, KeyInit, Mac};
use sha2::{Digest, Sha256};

const BYTES: usize = 32;
const LARGO: usize = 43;

pub fn nueva() -> Result<String, getrandom::Error> {
    let mut bytes = [0u8; BYTES];
    getrandom::fill(&mut bytes)?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

pub fn huella(clave: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(clave.as_bytes()))
}

pub fn derivar(secreto: &str, uso: &str, valor: &str) -> Option<String> {
    let mut mac = Hmac::<Sha256>::new_from_slice(secreto.as_bytes()).ok()?;
    mac.update(uso.as_bytes());
    mac.update(&[0]);
    mac.update(valor.as_bytes());
    Some(URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes()))
}

pub fn tiene_forma(clave: &str) -> bool {
    clave.len() == LARGO
        && clave
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn las_claves_son_distintas_y_tienen_la_forma_esperada() {
        let (una, otra) = (nueva().unwrap(), nueva().unwrap());
        assert_ne!(una, otra);
        assert!(tiene_forma(&una) && tiene_forma(&otra));
    }

    #[test]
    fn la_huella_no_contiene_la_clave() {
        let clave = nueva().unwrap();
        assert_ne!(huella(&clave), clave);
        assert_eq!(huella(&clave), huella(&clave));
    }

    #[test]
    fn cada_uso_y_cada_secreto_dan_claves_distintas() {
        let baja = derivar("secreto", "baja", "a").unwrap();
        assert!(tiene_forma(&baja));
        assert_eq!(derivar("secreto", "baja", "a").unwrap(), baja);
        assert_ne!(derivar("secreto", "confirmar", "a").unwrap(), baja);
        assert_ne!(derivar("otro", "baja", "a").unwrap(), baja);
        assert_ne!(derivar("secreto", "baj", "a\0a").unwrap(), baja);
    }

    #[test]
    fn rechaza_claves_con_otra_forma() {
        for mala in [
            "",
            "corta",
            &"a".repeat(44),
            &format!("{}'", "a".repeat(42)),
        ] {
            assert!(!tiene_forma(mala));
        }
    }
}
