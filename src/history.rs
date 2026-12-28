//! Lo que se usó de cada semana, armado con las mismas lecturas que muestra la ventana.
use crate::quota::{day_number, Reading, Window};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

const HOUR: i64 = 3600;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Week {
    pub resets_at: i64,
    /// Lo más alto que se vio usado, de 0 a 100.
    pub used: f64,
    /// Cuándo se leyó por última vez.
    pub seen: i64,
}

impl Week {
    /// Si la última lectura fue mucho antes del cierre, pudo usarse más sin que restat lo viera.
    pub fn is_exact(&self) -> bool {
        self.used >= 100.0 || self.resets_at - self.seen <= 6 * HOUR
    }

    pub fn closed(&self, now: i64) -> bool {
        self.resets_at <= now
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Log {
    pub dir: PathBuf,
    /// Si en la misma carpeta se entra con otro correo, empieza un historial aparte.
    pub who: Option<String>,
    pub weeks: Vec<Week>,
    /// Día y porcentaje de la semana que se gastó en él. Un día sin lecturas no aparece.
    pub days: Vec<(i32, f64)>,
    /// Lo usado según la última lectura.
    pub last: f64,
}

impl Log {
    fn add(&mut self, w: &Window, now: i64) {
        // Sin uso todavía, hay servicios que corren la renovación con cada lectura.
        let Some(reset) = w.resets_at.filter(|r| *r > now) else { return };
        let today = day_number(now);
        let before = self.weeks.last().map(|w| day_number(w.seen));
        let spent = match self.weeks.last_mut() {
            Some(p) if (p.resets_at - reset).abs() <= HOUR => {
                (p.used, p.seen) = (p.used.max(w.used), now);
                match w.used - self.last {
                    d if d >= 0.0 => d,
                    // Una baja chica es redondeo; una grande, un reset a mitad de semana.
                    d if d > -2.0 => 0.0,
                    _ => w.used,
                }
            }
            _ if w.used <= 0.0 => 0.0,
            _ => {
                self.weeks.push(Week { resets_at: reset, used: w.used, seen: now });
                w.used
            }
        };
        self.last = w.used;
        // Lo gastado con restat cerrado varios días no se sabe de qué día fue.
        if before.is_some_and(|d| today - d <= 1) {
            match self.days.last_mut() {
                Some(d) if d.0 == today => d.1 += spent,
                _ => self.days.push((today, spent)),
            }
        }
        self.weeks.drain(..self.weeks.len().saturating_sub(26));
        self.days.drain(..self.days.len().saturating_sub(60));
    }

    /// Promedio de lo que se venció sin usar en las semanas cerradas que se conocen bien.
    pub fn wasted(&self, now: i64) -> Option<f64> {
        let all: Vec<f64> = self.weeks.iter().filter(|w| w.closed(now) && w.is_exact()).map(|w| 100.0 - w.used).collect();
        (all.len() >= 2).then(|| all.iter().sum::<f64>() / all.len() as f64)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct History(pub Vec<Log>);

impl History {
    pub fn load(dir: &Path) -> History {
        crate::profiles::read_json(&dir.join("historial.json")).unwrap_or_default()
    }

    pub fn save(&self, dir: &Path) {
        crate::profiles::write_json(&dir.join("historial.json"), self);
    }

    pub fn of(&self, dir: &Path, who: Option<&str>) -> Option<&Log> {
        self.0.iter().rev().find(|l| l.dir == dir && (who.is_none() || l.who.is_none() || l.who.as_deref() == who))
    }

    pub fn add(&mut self, dir: &Path, r: &Reading, now: i64) {
        let Some(w) = &r.week else { return };
        let who = r.who.as_deref();
        let at = self.0.iter().rposition(|l| l.dir == dir && (who.is_none() || l.who.is_none() || l.who.as_deref() == who));
        let i = at.unwrap_or_else(|| {
            self.0.push(Log { dir: dir.to_path_buf(), ..Log::default() });
            self.0.len() - 1
        });
        if who.is_some() {
            self.0[i].who = r.who.clone();
        }
        self.0[i].add(w, now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quota::WEEK_MIN;

    const T: i64 = 1_798_407_600;
    const DAY: i64 = 86_400;

    fn read(used: f64, resets_at: i64, who: &str) -> Reading {
        Reading { week: Some(Window { used, resets_at: Some(resets_at), span_min: WEEK_MIN }), who: Some(who.into()), ..Default::default() }
    }

    #[test]
    fn splits_use_by_day_and_closes_weeks() {
        let (mut h, dir) = (History::default(), Path::new("/a"));
        let end = T + 2 * DAY;
        for (at, used, reset) in [
            (T, 40.0, end),
            (T + 300, 43.0, end + 2),
            (T + DAY, 60.0, end),
            (T + 2 * DAY - 600, 70.0, end),
            (T + 2 * DAY + 600, 0.0, end + 7 * DAY),
            (T + 2 * DAY + 900, 5.0, end + 7 * DAY),
        ] {
            h.add(dir, &read(used, reset, "ana@x.com"), at);
        }
        let l = h.of(dir, Some("ana@x.com")).unwrap();
        assert_eq!(l.weeks.iter().map(|w| w.used).collect::<Vec<_>>(), [70.0, 5.0]);
        assert!(l.weeks[0].is_exact() && l.weeks[0].closed(T + 3 * DAY));
        // Los primeros 40 ya estaban: no se sabe de qué día son.
        let spent: Vec<f64> = l.days.iter().map(|d| d.1).collect();
        assert_eq!(spent, [3.0, 17.0, 15.0]);
    }

    #[test]
    fn a_gap_is_not_charged_to_the_day_it_was_noticed() {
        let mut h = History::default();
        h.add(Path::new("/a"), &read(10.0, T + 6 * DAY, "a"), T);
        h.add(Path::new("/a"), &read(50.0, T + 6 * DAY, "a"), T + 4 * DAY);
        let l = &h.0[0];
        assert!(l.weeks[0].used == 50.0 && l.days.is_empty());
        assert!(!l.weeks[0].is_exact());
        assert_eq!(l.wasted(T + 9 * DAY), None);
    }

    #[test]
    fn another_mail_in_the_same_folder_has_its_own_history() {
        let mut h = History::default();
        h.add(Path::new("/a"), &read(10.0, T + DAY, "ana"), T);
        h.add(Path::new("/a"), &read(80.0, T + DAY, "beto"), T);
        assert_eq!(h.of(Path::new("/a"), Some("ana")).unwrap().weeks[0].used, 10.0);
        assert_eq!(h.of(Path::new("/a"), Some("beto")).unwrap().weeks[0].used, 80.0);
        assert!(h.of(Path::new("/b"), None).is_none());
    }

    #[test]
    fn an_idle_week_that_keeps_sliding_leaves_no_trace() {
        let mut h = History::default();
        for i in 0..5 {
            h.add(Path::new("/a"), &read(0.0, T + 7 * DAY + i * 7200, "a"), T + i * 7200);
        }
        assert!(h.0[0].weeks.is_empty());
    }
}
