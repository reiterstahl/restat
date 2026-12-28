//! Modelo de cuota, ritmo de consumo y formatos de tiempo.
use crate::lang::Lang;
use crate::say;
use chrono::{Datelike, Local, TimeZone, Timelike};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const SESSION_MIN: i64 = 300;
pub const WEEK_MIN: i64 = 10_080;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    Codex,
    Claude,
}

impl Provider {
    pub fn label(self) -> &'static str {
        match self {
            Provider::Codex => "Codex",
            Provider::Claude => "Claude",
        }
    }
}

/// Una ventana de uso tal como la informa el proveedor.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Window {
    pub used: f64,
    /// Segundos Unix.
    pub resets_at: Option<i64>,
    pub span_min: i64,
}

/// Uso por fuera del plan. Se guarda sin redactar, para mostrarlo en cualquiera de los dos idiomas.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Extra {
    Unlimited,
    Credits(f64),
    Spent { currency: String, used: f64, limit: Option<f64> },
}

impl Extra {
    pub fn text(&self, l: Lang) -> String {
        let n = |v: f64| amount(v, l);
        match self {
            Extra::Unlimited => l.t("Créditos sin límite", "Unlimited credits").into(),
            Extra::Credits(c) => say!(l, "{} créditos extra", "{} extra credits", n(*c)),
            Extra::Spent { currency, used, limit } => {
                let cur = match (currency.as_str(), l) {
                    ("USD", Lang::Es) => "US$ ".to_string(),
                    ("USD", Lang::En) => "US$".to_string(),
                    (c, _) => format!("{c} "),
                };
                match limit {
                    Some(m) => say!(l, "{cur}{} de {cur}{} en uso extra", "{cur}{} of {cur}{} extra usage", n(*used), n(*m)),
                    None => say!(l, "{cur}{} en uso extra", "{cur}{} extra usage", n(*used)),
                }
            }
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Reading {
    pub session: Option<Window>,
    pub week: Option<Window>,
    /// Límites semanales por modelo: nombre y porcentaje usado.
    #[serde(default)]
    pub models: Vec<(String, f64)>,
    pub plan: Option<String>,
    /// Con qué cuenta se entró: el correo y, si es de un equipo, la organización.
    pub who: Option<String>,
    /// Resets guardados y vencimiento del más próximo.
    pub resets: Option<(i64, Option<i64>)>,
    #[serde(default)]
    pub extra_use: Option<Extra>,
    /// Renovación de la sesión y de la semana por las que ya se avisó que se cortaban.
    #[serde(default)]
    pub warned: [i64; 2],
    pub read_at: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    /// La cuenta no tiene un ingreso válido.
    Login,
    /// No está instalado el CLI del proveedor.
    MissingCli,
    /// El CLI es anterior a la interfaz que usamos.
    OldCli,
    /// Sin red, tiempo agotado o respuesta que no entendemos.
    Unreachable,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pace {
    Unknown,
    Enough,
    /// Minutos hasta quedarse sin cuota, si seguís igual.
    CutsIn(f64),
    Out,
}

/// Una ventana vista desde un momento dado.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Now {
    pub free: f64,
    /// Minutos hasta la renovación.
    pub left: Option<f64>,
    pub span: f64,
    pub pace: Pace,
}

impl Window {
    pub fn at(&self, now: i64) -> Now {
        let span = self.span_min.max(1) as f64;
        let mut free = (100.0 - self.used).clamp(0.0, 100.0);
        let mut left = self.resets_at.map(|r| (r - now) as f64 / 60.0);
        if left.is_some_and(|l| l <= 0.0) {
            // Ya se renovó; hasta la próxima lectura no sabemos cuándo vuelve a hacerlo.
            free = 100.0;
            left = None;
        }
        let left = left.map(|l| l.min(span));
        Now { free, left, span, pace: pace(free, left, span) }
    }
}

pub fn pace(free: f64, left: Option<f64>, span: f64) -> Pace {
    if free <= 0.0 {
        return Pace::Out;
    }
    let Some(left) = left else { return Pace::Unknown };
    let (used, elapsed) = (100.0 - free, span - left);
    if used <= 0.0 || elapsed < 1.0 {
        return Pace::Enough;
    }
    let to_empty = free / (used / elapsed);
    if to_empty >= left {
        Pace::Enough
    } else {
        Pace::CutsIn(to_empty)
    }
}

impl Reading {
    /// Lo que la cuenta puede usar ya: manda la ventana más apretada.
    pub fn usable(&self, now: i64) -> f64 {
        [&self.session, &self.week].into_iter().flatten().map(|w| w.at(now).free).fold(100.0, f64::min)
    }

    /// Minutos hasta volver a tener cuota. Si hay varias ventanas agotadas, manda la última.
    pub fn back_in(&self, now: i64) -> Option<f64> {
        let out = [&self.session, &self.week].into_iter().flatten().map(|w| w.at(now)).filter(|n| n.free <= 0.0);
        let mut worst: Option<f64> = None;
        for n in out {
            worst = Some(worst.unwrap_or(0.0).max(n.left?));
        }
        worst
    }

    pub fn is_out(&self, now: i64) -> bool {
        self.usable(now) <= 0.0
    }

    /// Próxima renovación de cualquiera de sus ventanas, en segundos Unix.
    pub fn next_reset(&self, now: i64) -> Option<i64> {
        [&self.session, &self.week].into_iter().flatten().filter_map(|w| w.resets_at).filter(|r| *r > now).min()
    }
}

// ---------------------------------------------------------------- respuestas de los CLI

fn iso(v: &Value) -> Option<i64> {
    chrono::DateTime::parse_from_rfc3339(v.as_str()?).ok().map(|d| d.timestamp())
}

fn number(v: &Value) -> Option<f64> {
    v.as_f64().or_else(|| v.as_str()?.trim().parse().ok()).filter(|n: &f64| n.is_finite())
}

fn capital(s: &str) -> String {
    let mut c = s.trim().chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

/// Cantidad con dos decimales, o ninguno: 4,20 en español y 4.20 en inglés.
fn amount(n: f64, l: Lang) -> String {
    if n.fract().abs() < 0.005 {
        format!("{n:.0}")
    } else {
        format!("{n:.2}").replace('.', l.t(",", "."))
    }
}

/// Respuesta de `get_usage` de Claude Code.
pub fn parse_claude(r: &Value, now: i64) -> Result<Reading, Problem> {
    let limits = &r["rate_limits"];
    if limits.is_null() {
        // Sin sesión no informa plan; con sesión pero sin límites, falló la consulta.
        return Err(if r["subscription_type"].is_null() { Problem::Login } else { Problem::Unreachable });
    }
    let window = |v: &Value, span_min| {
        let used = number(&v["utilization_precise"]).or_else(|| number(&v["utilization"]))?;
        Some(Window { used: used.clamp(0.0, 100.0), resets_at: iso(&v["resets_at"]), span_min })
    };
    let (session, week) = (window(&limits["five_hour"], SESSION_MIN), window(&limits["seven_day"], WEEK_MIN));
    if session.is_none() && week.is_none() {
        return Err(Problem::Unreachable);
    }
    let mut models = Vec::new();
    for (key, name) in [("seven_day_opus", "Opus"), ("seven_day_sonnet", "Sonnet")] {
        if let Some(u) = number(&limits[key]["utilization"]) {
            models.push((name.to_string(), u));
        }
    }
    for m in limits["model_scoped"].as_array().into_iter().flatten() {
        if let (Some(name), Some(u)) = (m["display_name"].as_str(), number(&m["utilization"])) {
            if !models.iter().any(|(n, _)| n == name) {
                models.push((name.to_string(), u));
            }
        }
    }
    let x = &limits["extra_usage"];
    let extra_use = (x["is_enabled"] == true).then(|| {
        let unit = 10f64.powi(x["decimal_places"].as_i64().unwrap_or(2) as i32);
        Extra::Spent {
            currency: x["currency"].as_str().unwrap_or("USD").into(),
            used: number(&x["used_credits"]).unwrap_or(0.0) / unit,
            limit: number(&x["monthly_limit"]).map(|l| l / unit),
        }
    });
    let ember = &limits["cedar_ember"];
    let resets = (ember["eligible"] == true).then(|| {
        let (mut count, mut next) = (0, None::<i64>);
        for g in ember["grants"].as_array().into_iter().flatten() {
            let (left, ends) = (g["resets_left"].as_i64().unwrap_or(0), iso(&g["ends_at"]));
            let started = iso(&g["starts_at"]).is_none_or(|s| s <= now);
            if g["paused"] == true || left <= 0 || !started || ends.is_some_and(|e| e <= now) {
                continue;
            }
            count += left;
            next = [next, ends].into_iter().flatten().min();
        }
        (count, next)
    });
    let plan = r["subscription_type"].as_str().map(|p| format!("Claude {}", capital(p)));
    Ok(Reading { session, week, models, plan, who: None, resets: resets.filter(|r| r.0 > 0), extra_use, warned: [0; 2], read_at: now })
}

/// Quién es, según `claude auth status`. El mismo correo puede tener cuenta propia y de equipo.
pub fn who_claude(v: &Value) -> Option<String> {
    let mail = v["email"].as_str().filter(|m| !m.is_empty())?;
    // La organización de una cuenta personal solo repite el correo.
    match v["orgName"].as_str().map(str::trim).filter(|o| !o.is_empty() && !o.contains(mail)) {
        Some(org) => Some(format!("{mail} · {org}")),
        None => Some(mail.into()),
    }
}

/// Respuesta de `account/rateLimits/read` de Codex.
pub fn parse_codex(r: &Value, now: i64) -> Result<Reading, Problem> {
    let limits = &r["rateLimits"];
    let (mut session, mut week) = (None, None);
    for key in ["primary", "secondary"] {
        let v = &limits[key];
        let Some(used) = number(&v["usedPercent"]) else { continue };
        // Se clasifica por duración: hay planes cuya ventana principal es semanal.
        let default = if key == "primary" { SESSION_MIN } else { WEEK_MIN };
        let span_min = v["windowDurationMins"].as_i64().filter(|m| *m > 0).unwrap_or(default);
        let w = Window { used: used.clamp(0.0, 100.0), resets_at: v["resetsAt"].as_i64(), span_min };
        let slot = if span_min <= 1440 { &mut session } else { &mut week };
        if slot.is_none() {
            *slot = Some(w);
        }
    }
    if session.is_none() && week.is_none() {
        return Err(Problem::Unreachable);
    }
    let c = &limits["credits"];
    let extra_use = if c["unlimited"] == true { Some(Extra::Unlimited) } else { number(&c["balance"]).filter(|b| *b > 0.0).map(Extra::Credits) };
    let rc = &r["rateLimitResetCredits"];
    let resets = rc["availableCount"].as_i64().filter(|n| *n > 0).map(|n| {
        let next = rc["credits"].as_array().into_iter().flatten();
        let next = next.filter(|c| c["status"].as_str().is_none_or(|s| s.eq_ignore_ascii_case("available")));
        (n, next.filter_map(|c| c["expiresAt"].as_i64()).filter(|e| *e > now).min())
    });
    let plan = limits["planType"].as_str().filter(|p| *p != "unknown").map(|p| format!("Codex {}", capital(p)));
    Ok(Reading { session, week, models: vec![], plan, who: None, resets, extra_use, warned: [0; 2], read_at: now })
}

// ---------------------------------------------------------------- formatos

/// «41 min», «2 h 05», «2 d 19 h».
pub fn duration(minutes: f64) -> String {
    let m = minutes.max(0.0).ceil() as i64;
    if m < 60 {
        return format!("{m} min");
    }
    let (h, r) = (m / 60, m % 60);
    if h < 24 {
        return if r == 0 { format!("{h} h") } else { format!("{h} h {r:02}") };
    }
    if h % 24 == 0 {
        format!("{} d", h / 24)
    } else {
        format!("{} d {} h", h / 24, h % 24)
    }
}

/// Una proyección es una estimación: se redondea a 10 minutos o a la hora.
pub fn rough(minutes: f64) -> String {
    let step = if minutes > 1440.0 {
        60.0
    } else if minutes > 60.0 {
        10.0
    } else {
        1.0
    };
    duration(((minutes / step).round() * step).max(1.0))
}

/// Cuenta regresiva mínima para la cinta: «1:05», «41m», «2d».
pub fn tiny(minutes: f64) -> String {
    let m = minutes.max(0.0).ceil() as i64;
    match m {
        0..=59 => format!("{m}m"),
        60..=599 => format!("{}:{:02}", m / 60, m % 60),
        600..=1439 => format!("{}h", m / 60),
        _ => format!("{}d", m / 1440),
    }
}

const DAYS: [[&str; 7]; 2] = [["lun", "mar", "mié", "jue", "vie", "sáb", "dom"], ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]];
const MONTHS: [[&str; 12]; 2] = [
    ["ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic"],
    ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"],
];

fn weekday(t: &chrono::DateTime<Local>, l: Lang) -> &'static str {
    DAYS[l as usize][t.weekday().num_days_from_monday() as usize]
}

fn half(pm: bool, l: Lang) -> &'static str {
    match pm {
        true => l.t("p. m.", "PM"),
        false => l.t("a. m.", "AM"),
    }
}

/// Días corridos en hora local, para agrupar por día.
pub fn day_number(ts: i64) -> i32 {
    local(ts).num_days_from_ce()
}

/// Día del mes de un `day_number`.
pub fn day_of_month(n: i32) -> u32 {
    chrono::NaiveDate::from_num_days_from_ce_opt(n).map_or(0, |d| d.day())
}

fn local(ts: i64) -> chrono::DateTime<Local> {
    Local.timestamp_opt(ts, 0).single().unwrap_or_else(Local::now)
}

/// «5:54 p. m.», «5:54 PM»; con el día adelante si no es hoy.
pub fn clock(ts: i64, now: i64, l: Lang) -> String {
    let (t, n) = (local(ts), local(now));
    let (pm, h) = t.hour12();
    let hour = format!("{h}:{:02} {}", t.minute(), half(pm, l));
    if t.date_naive() == n.date_naive() {
        hour
    } else {
        format!("{} {}, {hour}", weekday(&t, l), t.day())
    }
}

/// «3 ene», «Jan 3».
pub fn day(ts: i64, l: Lang) -> String {
    let t = local(ts);
    let m = MONTHS[l as usize][t.month0() as usize];
    say!(l, "{1} {0}", "{0} {1}", m, t.day())
}

/// Marcas del eje del Horizonte: posición de 0 a 1 y texto.
pub fn ticks(now: i64, span_min: i64, l: Lang) -> Vec<(f32, String)> {
    let n = local(now);
    let week = span_min > 1440;
    let mut out = vec![(0.0, if week { l.t("hoy", "today") } else { l.t("ahora", "now") }.to_string())];
    let (step, gap) = if week { (86_400, 0.24) } else { (3_600, 0.27) };
    let into = if week { n.num_seconds_from_midnight() as i64 } else { (n.minute() * 60 + n.second()) as i64 };
    let (mut ts, end) = (now - into + step, now + span_min * 60);
    let mut last = -0.06;
    while ts < end {
        let x = (ts - now) as f32 / (span_min * 60) as f32;
        if x - last >= gap && x <= 0.86 {
            let t = local(ts + 60);
            let text = if week { weekday(&t, l).to_string() } else { format!("{} {}", t.hour12().1, half(t.hour12().0, l)) };
            out.push((x, text));
            last = x;
        }
        ts += step;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const T: i64 = 1_798_407_600;

    #[test]
    fn pace_projects_the_cut() {
        assert_eq!(pace(62.0, Some(134.0), 300.0), Pace::Enough);
        assert_eq!(pace(0.0, Some(65.0), 300.0), Pace::Out);
        assert_eq!(pace(50.0, None, 300.0), Pace::Unknown);
        assert_eq!(pace(100.0, Some(300.0), 300.0), Pace::Enough);
        let Pace::CutsIn(m) = pace(12.0, Some(1335.0), 10_080.0) else { panic!() };
        assert_eq!(rough(m), "19 h 50");
    }

    #[test]
    fn a_window_past_its_reset_is_full() {
        let w = Window { used: 100.0, resets_at: Some(T - 5), span_min: 300 };
        assert_eq!((w.at(T).free, w.at(T).left), (100.0, None));
        assert_eq!(w.at(T - 65).free, 0.0);
    }

    #[test]
    fn an_exhausted_week_blocks_a_full_session() {
        let r = Reading {
            session: Some(Window { used: 0.0, resets_at: Some(T + 60), span_min: 300 }),
            week: Some(Window { used: 100.0, resets_at: Some(T + 7200), span_min: WEEK_MIN }),
            ..Default::default()
        };
        assert!(r.is_out(T));
        assert_eq!(r.back_in(T), Some(120.0));
        assert_eq!(r.next_reset(T), Some(T + 60));
    }

    #[test]
    fn unknown_reset_of_a_blocking_window_gives_no_forecast() {
        let r = Reading { week: Some(Window { used: 100.0, resets_at: None, span_min: WEEK_MIN }), ..Default::default() };
        assert_eq!(r.back_in(T), None);
    }

    /// Forma real devuelta por Claude Code 2.1.328, con otros números.
    #[test]
    fn claude_real_shape() {
        let v = json!({"subscription_type":"pro","rate_limits_available":true,"rate_limits":{
            "five_hour":{"utilization":8,"resets_at":"2026-12-28T02:20:00+00:00","utilization_precise":7.6},
            "seven_day":{"utilization":28,"resets_at":"2027-01-01T18:00:00+00:00","utilization_precise":27.6},
            "seven_day_opus":null,"seven_day_sonnet":null,
            "extra_usage":{"is_enabled":true,"monthly_limit":2000,"used_credits":420,"currency":"USD","decimal_places":2},
            "cedar_ember":{"eligible":true,"grants":[
              {"resets_left":2,"paused":false,"ends_at":"2027-01-09T00:00:00Z"},{"resets_left":1,"paused":true}]}}});
        let r = parse_claude(&v, T).unwrap();
        assert_eq!(r.session.unwrap().used, 7.6);
        assert_eq!(r.week.unwrap().resets_at, Some(1_798_826_400));
        assert_eq!(r.plan.as_deref(), Some("Claude Pro"));
        let extra = r.extra_use.unwrap();
        assert_eq!(extra.text(Lang::Es), "US$ 4,20 de US$ 20 en uso extra");
        assert_eq!(extra.text(Lang::En), "US$4.20 of US$20 extra usage");
        assert_eq!(r.resets.unwrap().0, 2);
    }

    #[test]
    fn claude_without_login_or_network() {
        let out = json!({"subscription_type":null,"rate_limits_available":false,"rate_limits":null});
        assert_eq!(parse_claude(&out, T), Err(Problem::Login));
        let net = json!({"subscription_type":"max","rate_limits_available":true,"rate_limits":null});
        assert_eq!(parse_claude(&net, T), Err(Problem::Unreachable));
    }

    #[test]
    fn codex_windows_are_sorted_by_length() {
        let v = json!({"rateLimits":{"planType":"plus","credits":{"hasCredits":true,"unlimited":false,"balance":"12.5"},
            "primary":{"usedPercent":38,"windowDurationMins":300,"resetsAt":T+8040},
            "secondary":{"usedPercent":52,"windowDurationMins":10080,"resetsAt":T+241200}},
            "rateLimitResetCredits":{"availableCount":2,"credits":[
              {"id":"a","status":"available","expiresAt":T+900},{"id":"b","status":"redeemed","expiresAt":T+10}]}});
        let r = parse_codex(&v, T).unwrap();
        assert_eq!(r.usable(T), 48.0);
        assert_eq!(r.resets, Some((2, Some(T + 900))));
        assert_eq!(r.extra_use.unwrap().text(Lang::Es), "12,50 créditos extra");
        let weekly = json!({"rateLimits":{"primary":{"usedPercent":5,"windowDurationMins":10080,"resetsAt":T+9}}});
        let r = parse_codex(&weekly, T).unwrap();
        assert!(r.session.is_none() && r.week.is_some());
    }

    #[test]
    fn dates_in_both_languages() {
        let s = |l| (clock(T, T, l), clock(T, T - 200_000, l), day(T, l));
        let (es, en) = (s(Lang::Es), s(Lang::En));
        assert!(es.0.ends_with(" m.") && (en.0.ends_with(" AM") || en.0.ends_with(" PM")), "{es:?} {en:?}");
        assert!(es.1.contains(", ") && en.1.contains(", ") && es.2.ends_with(" dic") && en.2.starts_with("Dec "));
    }

    #[test]
    fn durations() {
        assert_eq!(duration(41.0), "41 min");
        assert_eq!(duration(125.0), "2 h 05");
        assert_eq!(duration(4020.0), "2 d 19 h");
        let t = [65.0, 41.0, 4020.0, 900.0].map(tiny);
        assert_eq!(t, ["1:05", "41m", "2d", "15h"]);
    }

    #[test]
    fn claude_says_who_it_is() {
        let who = |org: Value| who_claude(&json!({"loggedIn":true,"email":"ana@x.com","orgName":org}));
        assert_eq!(who(json!("ana@x.com's Organization")).as_deref(), Some("ana@x.com"));
        assert_eq!(who(json!("Cliente S. A.")).as_deref(), Some("ana@x.com · Cliente S. A."));
        assert_eq!(who(Value::Null).as_deref(), Some("ana@x.com"));
        assert_eq!(who_claude(&json!({"loggedIn":false})), None);
    }
}
