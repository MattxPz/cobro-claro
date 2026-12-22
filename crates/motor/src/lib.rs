pub fn saludo() -> String {
    String::from("El motor de Cobro Claro está funcionando.")
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn saludo_devuelve_el_texto_esperado() {
        assert_eq!(saludo(), "El motor de Cobro Claro está funcionando.");
    }
}
