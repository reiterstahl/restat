//! El gesto del ícono junto al reloj cuando una cuenta se agota o recupera su cuota.
use crate::themes::{Skin, Theme};

/// Cómo se ve el arco en un instante. En reposo solo importa `level`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Look {
    /// De 0 a 1.
    pub level: f64,
    /// Cuánto toma el color de «agotada».
    pub out: f64,
    /// Latido de la pista.
    pub beat: f64,
    /// Brillo al terminar de llenarse.
    pub shine: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Wink {
    /// Volvió la cuota; si no, se agotó.
    back: bool,
    start: u64,
    from: f64,
}

fn ease(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Wink {
    /// `from` es el nivel que mostraba el ícono.
    pub fn new(back: bool, start: u64, from: f64) -> Wink {
        Wink { back, start, from }
    }

    pub fn running(&self, ms: u64) -> bool {
        ms < self.start + if self.back { 1700 } else { 2600 }
    }

    /// El arco en el milisegundo `ms`; termina en `to`, el nivel de la mejor cuenta.
    pub fn at(&self, ms: u64, to: f64) -> Look {
        let t = ms.saturating_sub(self.start) as f64;
        if !self.running(ms) {
            return Look { level: to, ..Look::default() };
        }
        if self.back {
            // Si el nivel casi no cambia, arranca de cero: el barrido se tiene que ver.
            let from = if to - self.from > 0.15 { self.from } else { 0.0 };
            let shine = if t > 1000.0 { ((t - 1000.0) / 700.0 * std::f64::consts::PI).sin() } else { 0.0 };
            return Look { level: from + (to - from) * ease(t / 1000.0), shine, ..Look::default() };
        }
        if t < 800.0 {
            Look { level: self.from * (1.0 - ease(t / 800.0)), out: (t / 250.0).min(1.0), ..Look::default() }
        } else if t < 1900.0 {
            Look { out: 1.0, beat: ((t - 800.0) / 1100.0 * std::f64::consts::TAU).sin().powi(2), ..Look::default() }
        } else {
            Look { level: to * (1.0 - (1.0 - (t - 1900.0) / 700.0).powi(3)), ..Look::default() }
        }
    }
}

impl Look {
    /// El logo del tema con los colores de este instante.
    pub fn skin(&self, t: &Theme) -> Skin {
        let mut s = t.skin();
        let out = s.out;
        s.level = s.level.map(|c| c.mix(out, self.out as f32).mix(crate::canvas::hex(0xFFFFFF), self.shine as f32 * 0.65));
        s.track = s.track.mix(out, self.beat as f32 * 0.9);
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn running_out_empties_beats_twice_and_lands_on_the_next_best() {
        let w = Wink::new(false, 100, 0.62);
        assert_eq!(w.at(100, 0.44).level, 0.62);
        assert_eq!(w.at(900, 0.44).level, 0.0);
        let beats: Vec<f64> = (900..2000).map(|m| w.at(m, 0.44).beat).collect();
        assert_eq!(beats.windows(3).filter(|b| b[1] > b[0] && b[1] >= b[2]).count(), 2);
        assert!(w.running(2699) && !w.running(2700));
        assert_eq!(w.at(2700, 0.44), Look { level: 0.44, ..Look::default() });
    }

    #[test]
    fn coming_back_always_shows_a_sweep_that_never_goes_down() {
        for (from, to) in [(0.0, 1.0), (0.44, 1.0), (0.9, 0.9), (1.0, 0.7)] {
            let w = Wink::new(true, 0, from);
            let l: Vec<f64> = (0..=1700).map(|m| w.at(m, to).level).collect();
            assert!(l.windows(2).all(|p| p[1] >= p[0]) && l[1700] == to && to - l[0] > 0.15);
        }
    }
}
