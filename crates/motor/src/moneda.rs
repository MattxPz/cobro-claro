use serde::{Deserialize, Serialize};

macro_rules! monedas {
    ($($codigo:ident => $decimales:literal),+ $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[cfg_attr(feature = "typescript", derive(tsify::Tsify))]
        pub enum Moneda {
            $($codigo),+
        }

        impl Moneda {
            pub const TODAS: &[Self] = &[$(Self::$codigo),+];

            pub const fn decimales(self) -> u8 {
                match self {
                    $(Self::$codigo => $decimales),+
                }
            }
        }
    };
}

monedas! {
    USD => 2,
    ARS => 2,
    COP => 2,
    CLP => 0,
    VES => 2,
    MXN => 2,
    PEN => 2,
    BRL => 2,
    UYU => 2,
    BOB => 2,
}
