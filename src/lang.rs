//! Los dos idiomas de la app. Cada texto se escribe en ambos, en el lugar donde se usa:
//! así no puede quedar uno sin traducir.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    #[default]
    Es,
    En,
}

impl Lang {
    pub fn t<T>(self, es: T, en: T) -> T {
        match self {
            Lang::Es => es,
            Lang::En => en,
        }
    }

    /// Porcentaje: «62 %» en español, «62%» en inglés.
    pub fn pct(self, n: impl std::fmt::Display) -> String {
        format!("{n}{}", self.t(" %", "%"))
    }
}

/// `format!` en el idioma pedido: `say!(l, "Usá {name}", "Use {name}")`.
#[macro_export]
macro_rules! say {
    ($l:expr, $es:literal, $en:literal $(, $a:expr)* $(,)?) => {
        match $l {
            $crate::lang::Lang::Es => format!($es $(, $a)*),
            $crate::lang::Lang::En => format!($en $(, $a)*),
        }
    };
}
