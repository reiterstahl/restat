//! Los temas. El color de nivel nunca se confunde con los de «queda poco» y «agotada».
use crate::canvas::{hex, Rgba};

#[derive(Clone, Copy)]
pub struct Theme {
    /// Lo que se guarda en los ajustes: no cambiarlo.
    pub id: &'static str,
    /// En español y en inglés.
    pub name: [&'static str; 2],
    pub light: bool,
    pub bg: Rgba,
    pub raised: Rgba,
    pub hover: Rgba,
    pub line: Rgba,
    pub edge: Rgba,
    pub track: Rgba,
    pub text: Rgba,
    pub muted: Rgba,
    pub accent: Rgba,
    pub on_accent: Rgba,
    pub low: Rgba,
    pub out: Rgba,
    pub codex: Rgba,
    pub claude: Rgba,
    /// Degradado del arco, de vacío a lleno.
    pub level: [Rgba; 3],
}

/// Cómo se pinta el logo: siempre sobre una placa oscura, también en los temas claros.
pub struct Skin {
    pub tile: [Rgba; 3],
    pub edge: Rgba,
    pub track: Rgba,
    pub level: [Rgba; 3],
    pub letter: Rgba,
    /// Para el gesto de «agotada»: claro, porque la placa es oscura.
    pub out: Rgba,
}

/// El logo oficial, el del ícono del programa.
pub const BRAND: Skin = Skin {
    tile: [hex(0x0B1522), hex(0x112029), hex(0x172D36)],
    edge: hex(0x42616A),
    track: hex(0x39555C),
    level: [hex(0x23D3BC), hex(0x78F2CC), hex(0xDAFF9C)],
    letter: hex(0xEFFAF7),
    out: hex(0xFF9482),
};

impl Theme {
    /// El tema guardado; si no existe, el de siempre.
    pub fn find(id: &str) -> &'static Theme {
        THEMES.iter().find(|t| t.id == id).unwrap_or(&THEMES[0])
    }

    pub fn skin(&self) -> Skin {
        if matches!(self.id, "restat" | "claro") {
            return BRAND;
        }
        if !self.light {
            return Skin { tile: [self.bg, self.hover, self.raised], edge: self.edge, track: self.track, level: self.level, letter: self.text, out: self.out };
        }
        let pale = |c: Rgba| c.mix(self.bg, 0.45);
        Skin {
            tile: [self.text, self.text, self.text.mix(self.accent, 0.3)],
            edge: self.edge,
            track: self.text.mix(self.bg, 0.3),
            level: self.level.map(pale),
            letter: self.bg,
            out: pale(self.out),
        }
    }
}

pub const THEMES: [Theme; 12] = [
    Theme {
        id: "restat",
        name: ["restat", "restat"],
        light: false,
        bg: hex(0x0F1F2A),
        raised: hex(0x1C343F),
        hover: hex(0x172C37),
        line: hex(0x2A434D),
        edge: hex(0x42616A),
        track: hex(0x2F4A54),
        text: hex(0xEFFAF7),
        muted: hex(0xA3BCC1),
        accent: hex(0x6BEBCB),
        on_accent: hex(0x07211F),
        low: hex(0xFFC163),
        out: hex(0xFF9482),
        codex: hex(0x9CBCFF),
        claude: hex(0xF5AE8C),
        level: [hex(0x23D3BC), hex(0x78F2CC), hex(0xDAFF9C)],
    },
    Theme {
        id: "reiterstahl",
        name: ["Reiterstahl", "Reiterstahl"],
        light: false,
        bg: hex(0x0C0B0F),
        raised: hex(0x26222C),
        hover: hex(0x19171D),
        line: hex(0x2E2A34),
        edge: hex(0x5A4238),
        track: hex(0x38323D),
        text: hex(0xEFE9E4),
        muted: hex(0xA79EA4),
        accent: hex(0xFC6121),
        on_accent: hex(0x1A0A03),
        low: hex(0xE9FF4A),
        out: hex(0xFF5FA8),
        codex: hex(0x21BCFB),
        claude: hex(0xFFB792),
        level: [hex(0xFC6121), hex(0xFF8F55), hex(0xFFD0A6)],
    },
    Theme {
        id: "medianoche",
        name: ["Medianoche", "Midnight"],
        light: false,
        bg: hex(0x0E1428),
        raised: hex(0x1D2747),
        hover: hex(0x161E38),
        line: hex(0x28345A),
        edge: hex(0x45558A),
        track: hex(0x2E3A63),
        text: hex(0xEEF2FF),
        muted: hex(0xA5B1D6),
        accent: hex(0x7FA8FF),
        on_accent: hex(0x081230),
        low: hex(0xFFC766),
        out: hex(0xFF8F9A),
        codex: hex(0x8FE0FF),
        claude: hex(0xF7B58F),
        level: [hex(0x4F7DFF), hex(0x7FB0FF), hex(0xB5E3FF)],
    },
    Theme {
        id: "violeta",
        name: ["Violeta", "Violet"],
        light: false,
        bg: hex(0x17112A),
        raised: hex(0x2A2148),
        hover: hex(0x201838),
        line: hex(0x372C5C),
        edge: hex(0x5E4E92),
        track: hex(0x40356A),
        text: hex(0xF4F0FF),
        muted: hex(0xB7ABD8),
        accent: hex(0xB69CFF),
        on_accent: hex(0x1A0E3A),
        low: hex(0xFFD066),
        out: hex(0xFF8C9E),
        codex: hex(0x8CC8FF),
        claude: hex(0xFFB38A),
        level: [hex(0x8F6BFF), hex(0xB794FF), hex(0xF0B8FF)],
    },
    Theme {
        id: "cereza",
        name: ["Cereza", "Cherry"],
        light: false,
        bg: hex(0x24101A),
        raised: hex(0x3F1F2E),
        hover: hex(0x311725),
        line: hex(0x522B3D),
        edge: hex(0x834A62),
        track: hex(0x5A3145),
        text: hex(0xFFF1F5),
        muted: hex(0xD6AEBD),
        accent: hex(0xFF8FB4),
        on_accent: hex(0x3A0A1E),
        low: hex(0xFFCB66),
        out: hex(0xFF8A5E),
        codex: hex(0x9DBEFF),
        claude: hex(0xF7B892),
        level: [hex(0xF2558A), hex(0xFF8FB4), hex(0xFFD0DC)],
    },
    Theme {
        id: "bosque",
        name: ["Bosque", "Forest"],
        light: false,
        bg: hex(0x10201A),
        raised: hex(0x1F362C),
        hover: hex(0x172B23),
        line: hex(0x2B463A),
        edge: hex(0x476B5A),
        track: hex(0x31503F),
        text: hex(0xF0F7EC),
        muted: hex(0xA9C2B0),
        accent: hex(0xA6DE7B),
        on_accent: hex(0x0E2410),
        low: hex(0xFFC95C),
        out: hex(0xFF937A),
        codex: hex(0x9CC4FF),
        claude: hex(0xF5B08C),
        level: [hex(0x4FBF74), hex(0x8FDB74), hex(0xDDF28A)],
    },
    Theme {
        id: "grafito",
        name: ["Grafito", "Graphite"],
        light: false,
        bg: hex(0x1B1C1F),
        raised: hex(0x303237),
        hover: hex(0x26282C),
        line: hex(0x3A3D43),
        edge: hex(0x5E626A),
        track: hex(0x45484F),
        text: hex(0xF5F6F7),
        muted: hex(0xB3B7BE),
        accent: hex(0xE3E6EA),
        on_accent: hex(0x1B1C1F),
        low: hex(0xFFC766),
        out: hex(0xFF8E85),
        codex: hex(0x9DBEFF),
        claude: hex(0xF3B08F),
        level: [hex(0xA9AFB8), hex(0xD2D6DB), hex(0xFFFFFF)],
    },
    Theme {
        id: "negro",
        name: ["Negro", "Black"],
        light: false,
        bg: hex(0x000000),
        raised: hex(0x1C2022),
        hover: hex(0x121415),
        line: hex(0x26292B),
        edge: hex(0x454C50),
        track: hex(0x2C3133),
        text: hex(0xFFFFFF),
        muted: hex(0xA8B0B3),
        accent: hex(0x35E0FF),
        on_accent: hex(0x00222A),
        low: hex(0xFFC95C),
        out: hex(0xFF8080),
        codex: hex(0x9FB0FF),
        claude: hex(0xF5AE8C),
        level: [hex(0x00A8F0), hex(0x35E0FF), hex(0xC2FBFF)],
    },
    Theme {
        id: "claro",
        name: ["Claro", "Light"],
        light: true,
        bg: hex(0xF5FAF8),
        raised: hex(0xE0ECE8),
        hover: hex(0xEBF3F0),
        line: hex(0xC4D6D1),
        edge: hex(0xA9C0BA),
        track: hex(0xCCDCD7),
        text: hex(0x10232C),
        muted: hex(0x475F66),
        accent: hex(0x0A7568),
        on_accent: hex(0xFFFFFF),
        low: hex(0x8F5400),
        out: hex(0xB33422),
        codex: hex(0x345FC0),
        claude: hex(0xA34E2B),
        level: [hex(0x0A7568), hex(0x12907F), hex(0x4E9A2E)],
    },
    Theme {
        id: "papel",
        name: ["Papel", "Paper"],
        light: true,
        bg: hex(0xFAF5EA),
        raised: hex(0xEDE4D0),
        hover: hex(0xF3ECDC),
        line: hex(0xDACEB4),
        edge: hex(0xC2B38F),
        track: hex(0xDDD2BA),
        text: hex(0x2E2618),
        muted: hex(0x6B5D43),
        accent: hex(0x2F5D8A),
        on_accent: hex(0xFFFFFF),
        low: hex(0x8F5400),
        out: hex(0xB33422),
        codex: hex(0x4B52B8),
        claude: hex(0xA34E2B),
        level: [hex(0x2F5D8A), hex(0x3A79A6), hex(0x4F96B0)],
    },
    Theme {
        id: "cielo",
        name: ["Cielo", "Sky"],
        light: true,
        bg: hex(0xF2F7FE),
        raised: hex(0xDDE8F8),
        hover: hex(0xE9F0FB),
        line: hex(0xC2D2EA),
        edge: hex(0xA0B7D8),
        track: hex(0xCBD9EE),
        text: hex(0x12233D),
        muted: hex(0x4A5F80),
        accent: hex(0x1D5FD0),
        on_accent: hex(0xFFFFFF),
        low: hex(0x8F5400),
        out: hex(0xB52A3A),
        codex: hex(0x5A48C4),
        claude: hex(0xA34E2B),
        level: [hex(0x1D5FD0), hex(0x2F86E0), hex(0x2A9CCB)],
    },
    Theme {
        id: "rosa",
        name: ["Rosa", "Pink"],
        light: true,
        bg: hex(0xFFF4F7),
        raised: hex(0xF8DFE7),
        hover: hex(0xFBEAF0),
        line: hex(0xEFC8D5),
        edge: hex(0xD9A2B5),
        track: hex(0xF0D0DB),
        text: hex(0x3A1423),
        muted: hex(0x7D4E60),
        accent: hex(0xB3205F),
        on_accent: hex(0xFFFFFF),
        low: hex(0x855200),
        out: hex(0xBF2A12),
        codex: hex(0x345FC0),
        claude: hex(0x96481E),
        level: [hex(0xB3205F), hex(0xD6427F), hex(0xE2608A)],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    fn contrast(a: Rgba, b: Rgba) -> f32 {
        let l = |c: Rgba| {
            let f = |v: u8| {
                let v = v as f32 / 255.0;
                if v <= 0.04045 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * f(c.0) + 0.7152 * f(c.1) + 0.0722 * f(c.2)
        };
        let (a, b) = (l(a), l(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn every_theme_is_readable_and_unique() {
        for (i, t) in THEMES.iter().enumerate() {
            assert!(THEMES[..i].iter().all(|o| o.id != t.id && o.name[0] != t.name[0] && o.name[1] != t.name[1]));
            let pairs = [
                ("texto", t.text, t.raised, 7.0),
                ("secundario", t.muted, t.bg, 4.5),
                ("secundario al pasar el mouse", t.muted, t.hover, 4.5),
                ("secundario en botones", t.muted, t.raised, 4.5),
                ("botón", t.on_accent, t.accent, 4.5),
                ("enlace", t.accent, t.bg, 4.5),
                ("queda poco", t.low, t.hover, 4.5),
                ("agotada", t.out, t.hover, 4.5),
                ("marca de Codex", t.codex, t.bg, 3.0),
                ("marca de Claude", t.claude, t.bg, 3.0),
                ("nivel", t.level[0], t.bg, 3.0),
                ("nivel lleno", t.level[2], t.bg, 2.5),
            ];
            for (what, a, b, min) in pairs {
                let c = contrast(a, b);
                assert!(c >= min, "{}: {what} tiene contraste {c:.2}, hace falta {min}", t.id);
            }
        }
        for t in &THEMES {
            let s = t.skin();
            assert!(contrast(s.out, s.tile[0]) >= 3.0 && contrast(s.out, s.track) >= 1.5, "{}: el latido del ícono no se nota", t.id);
        }
        assert_eq!(Theme::find("no existe").id, "restat");
    }
}
