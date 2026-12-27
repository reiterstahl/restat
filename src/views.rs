//! Dibujo de las vistas. El ancho es fijo; cada vista decide su alto.
use crate::app::{Action, App, Clock, Hit, LoginState, Row, Screen, Toggle};
use crate::canvas::{Align::*, Canvas, Fonts, Ink, Rgba, Weight::*};
use crate::profiles::View;
use crate::quota::{self, clock, day, duration, rough, tiny, Now, Pace, Problem, Provider};
use crate::themes::{Skin, Theme, THEMES};

pub const WIDTH: f32 = 356.0;
const HEAD: f32 = 35.0;

/// El logo, con el arco al nivel dado.
pub fn logo(c: &mut Canvas, x: f32, y: f32, size: f32, level: f32, s: &Skin) {
    let k = size / 128.0;
    c.rect(x + 4.0 * k, y + 4.0 * k, 120.0 * k, 120.0 * k, 29.0 * k, Ink::Logo(s.tile));
    c.frame(x + 4.0 * k, y + 4.0 * k, 120.0 * k, 120.0 * k, 29.0 * k, (2.0 * k).max(0.6), s.edge);
    let (cx, cy) = (x + 64.0 * k, y + 64.0 * k);
    c.gauge(cx, cy, 39.0 * k, 10.5 * k, 1.0, s.track);
    c.gauge(cx, cy, 39.0 * k, 10.5 * k, level, Ink::Logo(s.level));
    let p = |px: f32, py: f32| (px * k, py * k);
    // La curva de la r, aproximada con tramos cortos.
    let mut hook = vec![];
    for i in 0..=8 {
        let t = i as f32 / 8.0;
        let u = 1.0 - t;
        let f = |a: f32, b: f32, c: f32, d: f32| u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d;
        hook.push(p(f(54.0, 54.0, 60.75, 69.5), f(67.0, 58.75, 53.0, 53.0)));
    }
    hook.push(p(75.5, 53.0));
    c.lines((x, y), 11.0 * k, s.letter, &[&[p(54.0, 83.0), p(54.0, 53.0)], &hook]);
}

struct Ui<'a, 'f> {
    c: Canvas<'f>,
    app: &'a App,
    t: Theme,
    at: Clock,
    hits: Vec<Hit>,
}

/// Dibuja la ventana y devuelve el lienzo con sus zonas activas.
pub fn draw<'f>(app: &App, fonts: &'f Fonts, scale: f32, at: Clock) -> (Canvas<'f>, Vec<Hit>) {
    let ui = |c| Ui { c, app, t: *Theme::find(&app.settings.theme), at, hits: vec![] };
    // Primera pasada: solo mide el alto.
    let h = ui(Canvas::measuring(fonts)).body();
    let mut u = ui(Canvas::new(fonts, WIDTH, h, scale));
    u.c.rect(0.0, 0.0, WIDTH, h, 13.0, u.t.bg);
    u.body();
    let edge = u.t.edge;
    u.c.frame(0.0, 0.0, WIDTH, h, 13.0, 1.0, edge);
    (u.c, u.hits)
}

fn is_strip(app: &App) -> bool {
    app.screen == Screen::Main && app.settings.view == View::Strip && app.visible().next().is_some()
}

impl Ui<'_, '_> {
    fn body(&mut self) -> f32 {
        match self.app.screen {
            Screen::Main if self.app.visible().next().is_none() => self.empty(),
            Screen::Main if is_strip(self.app) => self.strip(),
            Screen::Main => {
                self.main_head();
                let y = match self.app.settings.view {
                    View::List => self.list(),
                    View::Horizon => self.horizon(),
                    _ => self.dials(),
                };
                self.foot(y)
            }
            Screen::Detail(i) => self.detail(i),
            Screen::Pick => self.pick(),
            Screen::Login => match self.app.login.clone() {
                Some(l) => self.login(&l),
                None => HEAD,
            },
            Screen::Settings => self.settings(),
        }
    }

    // ------------------------------------------------------------ piezas

    /// Registra una zona activa. Devuelve si tiene el mouse encima.
    fn hit(&mut self, x: f32, y: f32, w: f32, h: f32, action: Action, tip: impl Into<String>) -> bool {
        let i = self.hits.len();
        self.hits.push(Hit { x, y, w, h, action, tip: tip.into() });
        if self.app.focus == Some(i) {
            let c = self.t.accent;
            self.c.frame(x - 1.0, y - 1.0, w + 2.0, h + 2.0, 8.0, 1.5, c);
        }
        self.app.hover == Some(i)
    }

    fn mark(&mut self, p: Provider, x: f32, y: f32, d: f32) {
        // Forma y color: no se distinguen solo por el tono.
        match p {
            Provider::Codex => self.c.rect(x, y - d / 2.0, d, d, d * 0.28, self.t.codex),
            Provider::Claude => self.c.rect(x, y - d / 2.0, d, d, d / 2.0, self.t.claude),
        }
    }

    /// Botón lleno. Apagado queda sin zona activa.
    #[allow(clippy::too_many_arguments)]
    fn button(&mut self, x: f32, y: f32, w: f32, h: f32, text: &str, action: Action, on: bool) {
        let t = self.t;
        if on {
            let over = self.hit(x, y, w, h, action, "");
            self.c.rect(x, y, w, h, 9.0, if over { t.accent.alpha(0.88) } else { t.accent });
            self.c.text(x + w / 2.0, y + h / 2.0 + 4.5, text, 13.0, Semi, t.on_accent, Center);
        } else {
            self.c.rect(x, y, w, h, 9.0, t.raised);
            self.c.text(x + w / 2.0, y + h / 2.0 + 4.5, text, 13.0, Semi, t.muted, Center);
        }
    }

    fn link(&mut self, right: f32, base: f32, text: &str, action: Action, tip: &str) {
        let t = self.t;
        let w = self.c.width(text, 11.5, Semi);
        let over = self.hit(right - w - 4.0, base - 16.0, w + 8.0, 24.0, action, tip);
        self.c.text(right, base, text, 11.5, Semi, t.accent, Right);
        if over {
            self.c.hline(right - w, base + 2.0, w, t.accent);
        }
    }

    fn icon_button(&mut self, x: f32, w: f32, action: Action, tip: &str, on: bool, icon: &str) {
        let t = self.t;
        let over = self.hit(x, 5.0, w, 24.0, action, tip);
        if on || over {
            self.c.rect(x, 5.0, w, 24.0, 7.0, if on { t.raised } else { t.hover });
        }
        self.icon(icon, x + w / 2.0 - 8.0, 9.0, if on || over { t.text } else { t.muted });
    }

    /// Siempre en la misma esquina, en todas las pantallas.
    fn close_button(&mut self) {
        self.icon_button(327.0, 24.0, Action::Close, "Cerrar: sigue junto al reloj", false, "cerrar");
    }

    /// Íconos de 16 × 16.
    fn icon(&mut self, name: &str, x: f32, y: f32, c: Rgba) {
        let strokes: &[&[(f32, f32)]] = match name {
            "cinta" => &[&[(2.0, 6.0), (14.0, 6.0), (14.0, 10.0), (2.0, 10.0), (2.0, 6.0)]],
            "lista" => &[&[(2.0, 4.0), (14.0, 4.0)], &[(2.0, 8.0), (10.0, 8.0)], &[(2.0, 12.0), (12.0, 12.0)]],
            "horizonte" => &[&[(2.0, 12.5), (2.0, 7.0), (7.0, 10.5), (7.0, 3.5), (14.0, 8.5)], &[(2.0, 12.5), (14.0, 12.5)]],
            "mas" => &[&[(8.0, 3.0), (8.0, 13.0)], &[(3.0, 8.0), (13.0, 8.0)]],
            "ajustes" => &[
                &[(2.0, 5.0), (8.0, 5.0)],
                &[(12.0, 5.0), (14.0, 5.0)],
                &[(2.0, 11.0), (4.0, 11.0)],
                &[(8.0, 11.0), (14.0, 11.0)],
                &[(10.0, 3.0), (10.0, 7.0)],
                &[(6.0, 9.0), (6.0, 13.0)],
            ],
            "cerrar" => &[&[(4.0, 4.0), (12.0, 12.0)], &[(12.0, 4.0), (4.0, 12.0)]],
            "volver" => &[&[(9.5, 4.0), (5.5, 8.0), (9.5, 12.0)]],
            "bajar" => &[&[(4.5, 6.5), (8.0, 10.0), (11.5, 6.5)]],
            "lapiz" => &[&[(3.0, 13.0), (3.6, 10.2), (10.8, 3.0), (13.0, 5.2), (5.8, 12.4), (3.0, 13.0)], &[(9.2, 4.6), (11.4, 6.8)]],
            "ocultar" => &[
                &[(1.8, 8.0), (4.0, 5.4), (8.0, 4.0), (12.0, 5.4), (14.2, 8.0), (12.0, 10.6), (8.0, 12.0), (4.0, 10.6), (1.8, 8.0)],
                &[(3.0, 13.0), (13.0, 3.0)],
            ],
            _ => &[],
        };
        if name == "diales" {
            self.c.gauge(x + 8.0, y + 8.5, 5.5, 1.6, 1.0, c);
        }
        self.c.lines((x, y), 1.6, c, strokes);
    }

    fn pct(&self, free: f64) -> f64 {
        if self.app.settings.show_used {
            100.0 - free
        } else {
            free
        }
    }

    fn num(&self, free: f64) -> String {
        // Nunca «0 %» si queda algo, ni «100 %» si ya se gastó.
        let v = self.pct(free);
        let r = if v > 0.0 && v < 1.0 {
            1.0
        } else if v > 99.0 && v < 100.0 {
            99.0
        } else {
            v.round()
        };
        format!("{r:.0}")
    }

    fn tone(&self, n: Now) -> Rgba {
        if n.free <= 0.0 {
            self.t.out
        } else if n.free <= 20.0 {
            self.t.low
        } else {
            self.t.text
        }
    }

    fn ink(&self, n: Now) -> Ink {
        if n.free <= 0.0 {
            self.t.out.into()
        } else if n.free <= 20.0 {
            self.t.low.into()
        } else {
            Ink::Logo(self.t.level)
        }
    }

    fn arc(&mut self, x: f32, y: f32, r: f32, w: f32, n: Option<Now>, level: f64, dim: bool) {
        self.c.gauge(x, y, r, w, 1.0, self.t.track);
        if let Some(n) = n {
            let ink = if dim { self.t.accent.alpha(0.35).into() } else { self.ink(n) };
            self.c.gauge(x, y, r, w, (self.pct(level) / 100.0) as f32, ink);
        }
    }

    /// Ventana que manda en la cuenta y la que la acompaña, con su nivel animado.
    fn pair(&self, r: &Row) -> [Option<(Now, f64)>; 2] {
        let Some(q) = r.shown() else { return [None, None] };
        let s = q.session.as_ref().map(|w| (w.at(self.at.now), r.session.at(self.at.ms).clamp(0.0, 100.0)));
        let w = q.week.as_ref().map(|w| (w.at(self.at.now), r.week.at(self.at.ms).clamp(0.0, 100.0)));
        if s.is_some() {
            [s, w]
        } else {
            [w, None]
        }
    }

    fn dial(&mut self, r: &Row, x: f32, y: f32, size: f32, in_gap: Option<&str>) {
        let k = size / 84.0;
        let (cx, cy) = (x + 42.0 * k, y + 42.0 * k);
        let [main, side] = self.pair(r);
        let blocked = side.is_some_and(|s| s.0.free <= 0.0);
        self.arc(cx, cy, 35.0 * k, 7.0 * k, main.map(|m| m.0), main.map_or(0.0, |m| m.1), blocked);
        self.arc(cx, cy, 26.0 * k, 3.5 * k, side.map(|m| m.0), side.map_or(0.0, |m| m.1), false);
        let t = self.t;
        // Si la semana está agotada, lo que quede de sesión no se puede usar.
        let lead = if blocked { side } else { main };
        let Some((n, _)) = lead else {
            self.c.text(cx, cy + 8.0 * k, if r.busy { "…" } else { "?" }, 23.0 * k, Bold, t.muted, Center);
            return;
        };
        if let Some((Now { left: Some(l), span, .. }, _)) = main {
            let at = if self.app.settings.show_used { 1.0 - l / span } else { l / span };
            self.c.gauge_tick(cx, cy, 30.5 * k, 39.5 * k, at as f32, 2.0 * k, t.text);
        }
        let text = self.num(n.free);
        let (size, tone) = (if text.len() > 2 { 21.0 } else { 23.0 }, self.tone(n));
        self.c.text(cx, cy + 8.0 * k, &text, size * k, Bold, tone, Center);
        let below = match (in_gap, n.left) {
            (Some(w), _) => w.to_string(),
            (None, Some(l)) => duration(l),
            (None, None) => "libre".into(),
        };
        let c = if n.free <= 0.0 && in_gap.is_none() { t.out } else { t.muted };
        self.c.text(cx, y + 79.0 * k, &below, if in_gap.is_some() { 11.0 } else { 11.5 }, Medium, c, Center);
    }

    fn tip(&self, r: &Row) -> String {
        match (r.problem, r.shown()) {
            (Some(p), _) => problem_text(p, r.account.provider),
            (_, Some(q)) => q.who.clone().or(q.plan.clone()).unwrap_or_else(|| r.account.provider.label().into()),
            _ => "Leyendo…".into(),
        }
    }

    // ------------------------------------------------------------ cabeza y pie

    fn main_head(&mut self) {
        let t = self.t;
        self.hit(5.0, 4.0, 28.0, 26.0, Action::Refresh, "Actualizar ahora");
        let level = self.logo_level();
        logo(&mut self.c, 7.0, 5.0, 24.0, level, &self.t.skin());
        let view = self.app.settings.view;
        let tabs =
            [(View::Strip, "cinta", "Cinta"), (View::Dials, "diales", "Diales"), (View::List, "lista", "Lista"), (View::Horizon, "horizonte", "Horizonte")];
        for (i, (v, icon, tip)) in tabs.into_iter().enumerate() {
            self.icon_button(165.0 + 26.0 * i as f32, 25.0, Action::Show(v), tip, v == view, icon);
        }
        self.c.rect(272.0, 9.0, 1.0, 16.0, 0.0, t.line);
        self.icon_button(277.0, 24.0, Action::GoAdd, "Agregar cuenta", false, "mas");
        self.icon_button(302.0, 24.0, Action::GoSettings, "Ajustes", false, "ajustes");
        self.close_button();
        let max = 165.0 - 39.0 - 6.0;
        let say = |u: &mut Self, lead: &str, name: &str| {
            let x = u.c.text(39.0, 21.5, lead, 13.0, Regular, t.muted, Left);
            let name = u.c.fit(name, 13.0, Semi, max - (x - 39.0));
            u.c.text(x, 21.5, &name, 13.0, Semi, t.text, Left);
        };
        if let Some((i, _)) = self.app.best(self.at.now) {
            let name = self.app.rows[i].account.name.clone();
            say(self, "Usá ", &name);
        } else if let Some((_, m)) = self.app.next_back(self.at.now) {
            say(self, "Volvés en ", &duration(m));
        } else {
            say(self, "", "restat");
        }
        self.c.hline(0.0, HEAD - 1.0, WIDTH, t.line);
    }

    fn logo_level(&self) -> f32 {
        if self.app.sweeping() {
            return 0.45 + 0.35 * (self.at.ms as f32 / 260.0).sin();
        }
        self.app.best(self.at.now).map_or(0.02, |(i, _)| {
            let r = &self.app.rows[i];
            let v = self.pair(r)[0].map_or(0.0, |p| p.1);
            (v / 100.0).max(0.02) as f32
        })
    }

    fn sub_head(&mut self, title: &str, note: &str, right: f32) {
        let t = self.t;
        self.icon_button(7.0, 24.0, Action::Back, "Volver", true, "volver");
        self.close_button();
        let title = self.c.fit(title, 13.0, Semi, right - 39.0);
        let x = self.c.text(39.0, 21.5, &title, 13.0, Semi, t.text, Left);
        let note = self.c.fit(note, 13.0, Regular, right - x - 5.0);
        self.c.text(x + 5.0, 21.5, &note, 13.0, Regular, t.muted, Left);
        self.c.hline(0.0, HEAD - 1.0, WIDTH, t.line);
    }

    fn foot(&mut self, y: f32) -> f32 {
        let (t, now) = (self.t, self.at.now);
        self.c.hline(0.0, y, WIDTH, t.line);
        let right = if let Some((i, m)) = self.app.next_back(now) {
            format!("{} vuelve en {}", self.app.rows[i].account.name, duration(m))
        } else {
            let bad = self.app.visible().filter(|(_, r)| r.needs_login()).count();
            match bad {
                0 if self.app.visible().all(|(_, r)| r.shown().is_some()) => "Todas con cuota".into(),
                0 => String::new(),
                1 => "Una cuenta sin ingreso".into(),
                n => format!("{n} cuentas sin ingreso"),
            }
        };
        let tip = self.app.hover.and_then(|i| self.app.hits.get(i)).map(|h| h.tip.clone()).filter(|t| !t.is_empty());
        let oldest = self.app.visible().filter_map(|(_, r)| r.shown()).map(|r| r.read_at).min();
        let ago = |s: i64| if s < 60 { "ahora".to_string() } else { format!("hace {}", duration((s / 60) as f64)) };
        let offline = self.app.visible().any(|(_, r)| r.problem == Some(Problem::Unreachable));
        let left = match (tip, oldest) {
            (Some(t), _) => t,
            _ if self.app.busy() => "Leyendo…".into(),
            (_, Some(o)) if offline => format!("Sin respuesta, leído {}", ago(now - o)),
            (_, Some(o)) => format!("Leído {}", ago(now - o)),
            _ => String::new(),
        };
        let left = self.c.fit(&left, 11.5, Regular, WIDTH - 30.0);
        let x = self.c.text(10.0, y + 17.0, &left, 11.5, Regular, t.muted, Left);
        let right = self.c.fit(&right, 11.5, Regular, WIDTH - 10.0 - x - 12.0);
        self.c.text(WIDTH - 10.0, y + 17.0, &right, 11.5, Regular, t.muted, Right);
        y + 26.0
    }

    // ------------------------------------------------------------ vistas

    fn strip(&mut self) -> f32 {
        let (t, now) = (self.t, self.at.now);
        let n = self.app.visible().count();
        // Hasta cinco por renglón; con más, se reparten parejo.
        let rows = n.div_ceil(5);
        let cols = n.div_ceil(rows);
        let h = 44.0 + 38.0 * (rows - 1) as f32;
        self.hit(5.0, h / 2.0 - 15.0, 30.0, 30.0, Action::Refresh, "");
        let level = self.logo_level();
        logo(&mut self.c, 7.0, h / 2.0 - 14.0, 28.0, level, &self.t.skin());
        let (x0, x1) = (38.0, WIDTH - 24.0);
        let cw = (x1 - x0) / cols as f32;
        let best = self.app.best(now).map(|b| b.0);
        let all: Vec<_> = self.app.visible().collect();
        for (k, (i, r)) in all.into_iter().enumerate() {
            let (x, y) = (x0 + cw * (k % cols) as f32, 4.0 + 38.0 * (k / cols) as f32);
            let over = self.hit(x, y, cw - 1.0, 36.0, Action::Open(i), "");
            if over || best == Some(i) {
                self.c.rect(x, y, cw - 1.0, 36.0, 8.0, if best == Some(i) { t.raised } else { t.hover });
            }
            let (cx, cy) = (x + 14.0, y + 19.0);
            let [main, side] = self.pair(r);
            let blocked = side.is_some_and(|s| s.0.free <= 0.0);
            self.arc(cx, cy, 9.3, 2.9, main.map(|m| m.0), main.map_or(0.0, |m| m.1), blocked);
            self.arc(cx, cy, 5.0, 2.1, side.map(|m| m.0), side.map_or(0.0, |m| m.1), false);
            let (text, tone) = match (r.shown(), if blocked { side } else { main }) {
                _ if r.needs_login() => ("Entrar".to_string(), t.accent),
                (Some(q), Some((n, _))) if n.free <= 0.0 => (q.back_in(now).map_or("0".into(), tiny), t.out),
                (_, Some((n, _))) => (self.num(n.free), self.tone(n)),
                _ => (if r.busy { "…" } else { "?" }.to_string(), t.muted),
            };
            let (tx, room) = (x + 29.0, cw - 30.0);
            let size = if self.c.width(&text, 14.0, Bold) > room + 1.0 { 10.5 } else { 14.0 };
            self.c.text(tx, y + 15.0, &text, size, Bold, tone, Left);
            let mut name = self.c.fit(&r.account.name, 11.0, Regular, room);
            if name.chars().count() < 5 && name.ends_with('…') {
                // En lugares muy chicos, cuatro letras dicen más que tres y puntos.
                name = r.account.name.chars().take(4).collect();
            }
            self.c.text(tx, y + 28.5, &name, 11.0, Regular, t.muted, Left);
        }
        for (icon, action, y) in [("cerrar", Action::Close, h / 2.0 - 19.0), ("bajar", Action::Expand, h / 2.0 + 1.0)] {
            let over = self.hit(WIDTH - 23.0, y, 20.0, 18.0, action, "");
            self.icon(icon, WIDTH - 21.0, y + 1.0, if over { t.text } else { t.muted });
        }
        h
    }

    fn dials(&mut self) -> f32 {
        let t = self.t;
        let all: Vec<_> = self.app.visible().collect();
        let n = all.len();
        let cols = match n {
            0..=5 => n,
            6 => 3,
            7 | 8 => 4,
            _ => 5,
        };
        let size = if cols == 5 { 64.0 } else { 80.0 };
        let (cw, rh) = ((WIDTH - 12.0) / cols as f32, size + 40.0);
        for (k, (i, r)) in all.into_iter().enumerate() {
            let (x, y) = (6.0 + cw * (k % cols) as f32, HEAD + 8.0 + rh * (k / cols) as f32);
            let tip = self.tip(r);
            let over = self.hit(x + 1.0, y - 3.0, cw - 2.0, rh - 3.0, Action::Open(i), tip);
            if over {
                self.c.rect(x + 1.0, y - 3.0, cw - 2.0, rh - 3.0, 9.0, t.hover);
            }
            let cx = x + cw / 2.0;
            self.dial(r, cx - size / 2.0, y, size, r.needs_login().then_some(""));
            let name = self.c.fit(&r.account.name, 12.5, Semi, cw - 18.0);
            let w = self.c.width(&name, 12.5, Semi) + 12.0;
            self.mark(r.account.provider, cx - w / 2.0, y + size + 11.0, 7.0);
            self.c.text(cx - w / 2.0 + 12.0, y + size + 15.0, &name, 12.5, Semi, t.text, Left);
            let (note, c) = match self.pair(r) {
                _ if r.needs_login() => (if cols == 5 { "Entrar" } else { "Volver a entrar" }.to_string(), t.accent),
                [_, Some((n, _))] => (format!("Semana {} %", self.num(n.free)), if n.free <= 20.0 { self.tone(n) } else { t.muted }),
                [Some(_), None] => (if r.shown().is_some_and(|q| q.session.is_some()) { "Sesión" } else { "Semana" }.into(), t.muted),
                _ => (r.problem.map_or("Leyendo…".into(), |p| short_problem(p).to_string()), t.muted),
            };
            let note = self.c.fit(&note, 11.0, Regular, cw - 2.0);
            self.c.text(cx, y + size + 28.5, &note, 11.0, Regular, c, Center);
        }
        HEAD + 5.0 + rh * n.div_ceil(cols) as f32
    }

    fn row_name(&mut self, r: &Row, base: f32, max: f32) {
        self.mark(r.account.provider, 10.0, base - 4.5, 7.0);
        let name = self.c.fit(&r.account.name, 13.0, Semi, max);
        self.c.text(23.0, base, &name, 13.0, Semi, self.t.text, Left);
    }

    /// Lo que va en el lugar de los números cuando no hay lectura.
    fn row_problem(&mut self, i: usize, r: &Row, x: f32, y: f32) {
        let t = self.t;
        if r.needs_login() {
            self.c.text(x, y + 4.0, "Se venció el ingreso", 12.0, Regular, t.muted, Left);
            let w = self.c.width("Volver a entrar", 12.5, Semi) + 22.0;
            let over = self.hit(WIDTH - 10.0 - w, y - 13.0, w, 26.0, Action::Relogin(i), "");
            self.c.rect(WIDTH - 10.0 - w, y - 13.0, w, 26.0, 8.0, if over { t.accent.alpha(0.88) } else { t.accent });
            self.c.text(WIDTH - 10.0 - w / 2.0, y + 4.0, "Volver a entrar", 12.5, Semi, t.on_accent, Center);
        } else {
            let s = r.problem.map_or("Leyendo…".into(), |p| problem_text(p, r.account.provider));
            let s = self.c.fit(&s, 12.0, Regular, WIDTH - 10.0 - x);
            self.c.text(x, y + 4.0, &s, 12.0, Regular, t.muted, Left);
        }
    }

    fn list(&mut self) -> f32 {
        let t = self.t;
        let (x1, w) = (106.0, 113.0);
        let x2 = x1 + w + 14.0;
        self.c.text(x1, HEAD + 16.0, "Sesión", 11.0, Regular, t.muted, Left);
        self.c.text(x2, HEAD + 16.0, "Semana", 11.0, Regular, t.muted, Left);
        let mut y = HEAD + 21.0;
        let all: Vec<_> = self.app.visible().collect();
        for (i, r) in all {
            let tip = self.tip(r);
            if self.hit(4.0, y, WIDTH - 8.0, 33.0, Action::Open(i), tip) {
                self.c.rect(4.0, y, WIDTH - 8.0, 33.0, 8.0, t.hover);
            }
            self.row_name(r, y + 21.0, 78.0);
            match r.shown() {
                None => self.row_problem(i, r, x1, y + 17.0),
                Some(q) => {
                    let ms = self.at.ms;
                    for (x, win, level) in [(x1, &q.session, r.session.at(ms)), (x2, &q.week, r.week.at(ms))] {
                        match win {
                            Some(win) => self.bar(x, y, w, win.at(self.at.now), level),
                            None => {
                                self.c.text(x, y + 21.0, "Sin límite", 11.5, Regular, t.muted, Left);
                            }
                        }
                    }
                }
            }
            y += 34.0;
        }
        y + 4.0
    }

    fn bar(&mut self, x: f32, y: f32, w: f32, n: Now, level: f64) {
        let (t, tone) = (self.t, self.tone(n));
        let num = self.num(n.free);
        let e = self.c.text(x, y + 15.0, &num, 13.5, Bold, tone, Left);
        self.c.text(e + 2.5, y + 15.0, "%", 11.0, Medium, tone, Left);
        let c = if n.free <= 0.0 { t.out } else { t.muted };
        self.c.text(x + w, y + 15.0, &n.left.map_or("libre".into(), duration), 11.0, Regular, c, Right);
        self.c.rect(x, y + 21.0, w, 5.0, 2.5, t.track);
        let f = (self.pct(level).clamp(0.0, 100.0) / 100.0) as f32 * w;
        if f > 0.5 {
            let c = if n.free <= 0.0 {
                t.out
            } else if n.free <= 20.0 {
                t.low
            } else {
                t.accent
            };
            self.c.rect(x, y + 21.0, f.max(3.0), 5.0, 2.5, c);
        }
        if let Some(l) = n.left {
            let at = if self.app.settings.show_used { 1.0 - l / n.span } else { l / n.span };
            self.c.rect(x + w * at as f32 - 1.0, y + 18.0, 2.0, 11.0, 1.0, t.text);
        }
    }

    /// Selector de opciones; devuelve su ancho.
    fn choice(&mut self, x: f32, y: f32, cell: f32, opts: &[(&str, Action, bool)]) {
        let t = self.t;
        self.c.rect(x, y, cell * opts.len() as f32 + 4.0, 26.0, 8.0, t.raised);
        for (i, (text, action, on)) in opts.iter().enumerate() {
            let bx = x + 2.0 + cell * i as f32;
            let over = self.hit(bx, y + 2.0, cell, 22.0, *action, "");
            if *on {
                self.c.rect(bx, y + 2.0, cell, 22.0, 6.0, t.accent);
            }
            let c = if *on {
                t.on_accent
            } else if over {
                t.text
            } else {
                t.muted
            };
            self.c.text(bx + cell / 2.0, y + 17.0, text, 12.0, Semi, c, Center);
        }
    }

    /// La cuota que queda, bajando a tu ritmo, hasta que se renueva.
    fn horizon(&mut self) -> f32 {
        let (t, now) = (self.t, self.at.now);
        let week = self.app.settings.week_range;
        let span = if week { quota::WEEK_MIN } else { quota::SESSION_MIN };
        self.choice(10.0, HEAD + 5.0, 40.0, &[("5 h", Action::WeekRange(false), !week), ("7 d", Action::WeekRange(true), week)]);
        let (x0, w) = (122.0, WIDTH - 10.0 - 122.0);
        for (x, s) in quota::ticks(now, span) {
            self.c.text(x0 + w * x, HEAD + 22.0, &s, 11.0, Regular, t.muted, Left);
        }
        let mut y = HEAD + 34.0;
        let all: Vec<_> = self.app.visible().collect();
        for (i, r) in all {
            let tip = self.tip(r);
            if self.hit(4.0, y, WIDTH - 8.0, 33.0, Action::Open(i), tip) {
                self.c.rect(4.0, y, WIDTH - 8.0, 33.0, 8.0, t.hover);
            }
            let win = r.shown().map(|q| if week { &q.week } else { &q.session });
            match win {
                None => {
                    self.row_name(r, y + 21.0, 78.0);
                    self.row_problem(i, r, 106.0, y + 17.0);
                }
                Some(None) => {
                    self.row_name(r, y + 21.0, 90.0);
                    self.c.text(x0, y + 21.0, "Sin límite en este plazo", 11.5, Regular, t.muted, Left);
                }
                Some(Some(q)) => {
                    let n = q.at(now);
                    self.row_name(r, y + 14.0, 90.0);
                    // Con la semana agotada, la sesión no sirve aunque tenga margen.
                    let blocked = r.shown().and_then(|q| q.week.as_ref()).map(|w| w.at(now)).filter(|w| !week && w.free <= 0.0);
                    let n = blocked.unwrap_or(n);
                    let (note, c) = match (n.pace, n.left) {
                        (Pace::Out, Some(l)) => {
                            let s = clock(now + (l * 60.0) as i64, now);
                            (if s.contains(',') { format!("vuelve en {}", duration(l)) } else { format!("vuelve {s}") }, t.out)
                        }
                        (Pace::Out, None) => ("agotada".into(), t.out),
                        (Pace::CutsIn(m), _) => (format!("corta en {}", rough(m)), t.low),
                        (Pace::Enough, _) => ("te alcanza".into(), t.muted),
                        (Pace::Unknown, _) => ("sin empezar".into(), t.muted),
                    };
                    let note = self.c.fit(&note, 11.0, Regular, 97.0);
                    self.c.text(23.0, y + 27.0, &note, 11.0, Regular, c, Left);
                    self.curve(x0, y + 29.0, w, n, span as f64);
                }
            }
            y += 34.0;
        }
        y + 3.0
    }

    fn curve(&mut self, x0: f32, base: f32, w: f32, n: Now, span: f64) {
        let t = self.t;
        self.c.hline(x0, base, w, t.track);
        let x = |m: f64| x0 + w * (m.clamp(0.0, span) / span) as f32;
        let y = |q: f64| base - (q.clamp(0.0, 100.0) / 100.0) as f32 * 23.0;
        let reset = n.left.unwrap_or(span);
        let rate = (100.0 - n.free) / (n.span - reset).max(1.0);
        let lasts = |q: f64| if rate > 0.0 { q / rate } else { f64::INFINITY };
        let cut = lasts(n.free).min(reset);
        if n.free > 0.0 {
            let c = if n.free <= 20.0 || matches!(n.pace, Pace::CutsIn(_)) { t.low } else { t.accent };
            self.c.poly(&[(x0, base), (x0, y(n.free)), (x(cut), y(n.free - rate * cut)), (x(cut), base)], c);
        }
        if reset - cut > span / 200.0 {
            self.c.dashes(x(cut), x(reset) - 1.0, base - 1.2, 2.4, t.out);
        }
        if reset < span {
            // Lo que viene después de renovarse es pronóstico: va más suave.
            let end = lasts(100.0).min(span - reset);
            let a = x(reset) + 1.2;
            self.c.poly(&[(a, base), (a, y(100.0)), (x(reset + end).max(a), y(100.0 - rate * end)), (x(reset + end).max(a), base)], t.accent.alpha(0.42));
        }
    }

    // ------------------------------------------------------------ detalle

    fn detail(&mut self, i: usize) -> f32 {
        let (t, now) = (self.t, self.at.now);
        let r = &self.app.rows[i].clone();
        let plan = r.reading.as_ref().and_then(|q| q.plan.clone()).unwrap_or_else(|| r.account.provider.label().into());
        if self.app.renaming {
            self.icon_button(7.0, 24.0, Action::Back, "", true, "volver");
            self.field(39.0, 4.0, 236.0, 26.0, "Nombre");
            self.button(283.0, 4.0, 66.0, 26.0, "Listo", Action::FinishRename, true);
            self.c.hline(0.0, HEAD - 1.0, WIDTH, t.line);
        } else {
            self.sub_head(&r.account.name, &plan, 270.0);
            self.icon_button(277.0, 24.0, Action::StartRename, "Cambiar nombre", false, "lapiz");
            self.icon_button(302.0, 24.0, Action::Hide, "Ocultar esta cuenta", false, "ocultar");
        }
        let word = if self.app.settings.show_used { "usado" } else { "libre" };
        self.dial(r, 10.0, HEAD + 9.0, 96.0, Some(word));
        let Some(q) = r.shown() else {
            self.c.text(122.0, HEAD + 60.0, &self.tip(r), 12.0, Regular, t.muted, Left);
            return self.facts(i, r.who(), &[]);
        };
        let lines: Vec<_> = [("Sesión", &q.session), ("Semana", &q.week)].into_iter().filter_map(|(l, w)| Some((l, w.as_ref()?))).collect();
        let mut y = HEAD + 57.0 - 21.0 * lines.len() as f32;
        for (label, win) in lines {
            let n = win.at(now);
            let x = self.c.text(120.0, y + 14.0, label, 13.0, Regular, t.muted, Left);
            let tone = self.tone(n);
            self.c.text(x + 4.0, y + 14.0, &format!("{} %", self.num(n.free)), 13.0, Bold, tone, Left);
            self.c.text(WIDTH - 12.0, y + 14.0, &n.left.map_or("libre".into(), duration), 13.0, Medium, t.text, Right);
            let waits = label == "Sesión" && q.week.as_ref().is_some_and(|w| w.at(now).free <= 0.0);
            let (s, c) = match n.pace {
                _ if waits && n.free > 0.0 => ("Espera a la semana".to_string(), t.out),
                Pace::Out => ("Agotada".to_string(), t.out),
                Pace::CutsIn(m) => (format!("Se corta en {}", rough(m)), t.low),
                Pace::Enough => ("Te alcanza".into(), t.muted),
                Pace::Unknown => ("Sin empezar".into(), t.muted),
            };
            self.c.text(120.0, y + 29.5, &s, 11.5, Regular, c, Left);
            if let (Some(at), Some(_)) = (win.resets_at, n.left) {
                self.c.text(WIDTH - 12.0, y + 29.5, &clock(at, now), 11.5, Regular, t.muted, Right);
            }
            y += 42.0;
        }
        let mut facts: Vec<String> = vec![];
        if let Some((n, next)) = q.resets {
            let s = if n == 1 { "1 reset guardado".into() } else { format!("{n} resets guardados") };
            facts.push(match next {
                Some(e) if n == 1 => format!("{s}, vence el {}", day(e)),
                Some(e) => format!("{s}, uno vence el {}", day(e)),
                None => s,
            });
        }
        facts.extend(q.extra.clone());
        if !q.models.is_empty() {
            let m: Vec<_> = q.models.iter().map(|(n, u)| format!("{n} {} %", self.num(100.0 - u))).collect();
            facts.push(format!("En la semana: {}", m.join(", ")));
        }
        if let Some(p) = r.problem {
            facts.push(problem_text(p, r.account.provider));
        }
        self.facts(i, r.who(), &facts)
    }

    /// Pie del detalle: de quién es la cuenta y lo demás que se sepa.
    fn facts(&mut self, i: usize, who: Option<&str>, facts: &[String]) -> f32 {
        let (t, mut y) = (self.t, HEAD + 114.0);
        self.c.hline(0.0, y, WIDTH, t.line);
        let who = self.c.fit(who.unwrap_or("El CLI no dice de qué cuenta es"), 12.5, Medium, WIDTH - 126.0);
        self.link(WIDTH - 12.0, y + 19.0, "Volver a entrar", Action::Relogin(i), "");
        self.c.text(12.0, y + 19.0, &who, 12.5, Medium, t.text, Left);
        y += 19.0;
        for f in facts {
            let f = self.c.fit(f, 11.5, Regular, WIDTH - 24.0);
            self.c.text(12.0, y + 17.0, &f, 11.5, Regular, t.muted, Left);
            y += 17.0;
        }
        y + 10.0
    }

    // ------------------------------------------------------------ cuentas nuevas

    fn field(&mut self, x: f32, y: f32, w: f32, h: f32, label: &str) {
        let t = self.t;
        self.hit(x, y, w, h, Action::Field, "");
        self.c.rect(x, y, w, h, 9.0, t.raised);
        self.c.frame(x, y, w, h, 9.0, 1.0, t.edge);
        let base = y + h / 2.0 + 4.5;
        let x0 = if self.app.renaming { x + 10.0 } else { self.c.text(x + 10.0, base, label, 12.5, Regular, t.muted, Left) + 8.0 };
        let room = x + w - 10.0 - x0;
        let f = &self.app.field;
        // Si no entra, se ve el tramo que termina en el cursor.
        let chars: Vec<char> = f.text.chars().collect();
        let mut from = 0;
        let width = |c: &Canvas, a: usize, b: usize| c.width(&chars[a..b].iter().collect::<String>(), 13.0, Regular);
        while width(&self.c, from, f.caret) > room {
            from += 1;
        }
        let mut to = f.caret;
        while to < chars.len() && width(&self.c, from, to + 1) <= room {
            to += 1;
        }
        if f.all {
            let w = width(&self.c, from, to);
            self.c.rect(x0 - 2.0, base - 13.0, w + 4.0, 18.0, 4.0, t.accent.alpha(0.35));
        }
        self.c.text(x0, base, &chars[from..to].iter().collect::<String>(), 13.0, Regular, t.text, Left);
        let cx = x0 + width(&self.c, from, f.caret);
        self.c.rect(cx, base - 11.5, 1.2, 15.0, 0.0, t.accent);
    }

    fn empty(&mut self) -> f32 {
        let t = self.t;
        logo(&mut self.c, 14.0, 14.0, 48.0, 0.7, &self.t.skin());
        self.close_button();
        self.c.text(76.0, 34.0, "Todavía no hay cuentas", 14.0, Semi, t.text, Left);
        self.c.text(76.0, 52.0, "Entrá con Codex o Claude y mirá tu cuota acá.", 11.5, Regular, t.muted, Left);
        let hidden = self.app.hidden_count();
        self.button(14.0, 74.0, if hidden > 0 { 158.0 } else { 328.0 }, 34.0, "Agregar cuenta", Action::GoAdd, true);
        if hidden > 0 {
            let over = self.hit(184.0, 74.0, 158.0, 34.0, Action::ShowHidden, "");
            self.c.rect(184.0, 74.0, 158.0, 34.0, 9.0, if over { t.line } else { t.raised });
            self.c.text(263.0, 95.5, "Mostrar ocultas", 13.0, Semi, t.text, Center);
        }
        122.0
    }

    fn pick(&mut self) -> f32 {
        let t = self.t;
        self.sub_head("Agregar cuenta", "", 321.0);
        for (i, (p, label)) in [(Provider::Codex, "Codex"), (Provider::Claude, "Claude Code")].into_iter().enumerate() {
            let (x, y, on) = (12.0 + 170.0 * i as f32, HEAD + 11.0, self.app.picked == p);
            let over = self.hit(x, y, 162.0, 38.0, Action::Pick(p), "");
            if on || over {
                self.c.rect(x, y, 162.0, 38.0, 10.0, if on { t.raised } else { t.hover });
            }
            self.c.frame(x, y, 162.0, 38.0, 10.0, 1.5, if on { t.accent } else { t.line });
            self.mark(p, x + 12.0, y + 19.0, 9.0);
            self.c.text(x + 29.0, y + 23.5, label, 13.5, Semi, t.text, Left);
        }
        self.field(12.0, HEAD + 59.0, 252.0, 32.0, "Nombre");
        self.button(272.0, HEAD + 59.0, 72.0, 32.0, "Entrar", Action::Connect, true);
        HEAD + 103.0
    }

    fn login(&mut self, l: &LoginState) -> f32 {
        let (t, p) = (self.t, l.account.provider);
        let title = if l.is_again() { format!("Volver a entrar: {}", l.account.name) } else { format!("Entrar a {}", p.label()) };
        // Para no entrar con otra cuenta por error.
        let who = self.app.rows.iter().find(|r| l.is_again() && r.account.dir == l.account.dir).and_then(|r| r.who()).unwrap_or("");
        self.sub_head(&title, who, 321.0);
        let y = HEAD + 11.0;
        let help = |u: &mut Self, s: &str, c: Rgba| {
            u.c.text(12.0, y + 12.0, s, 12.5, Regular, c, Left);
        };
        if let Some(e) = l.failed.filter(|e| matches!(e, Problem::MissingCli | Problem::OldCli)) {
            let name = if p == Provider::Codex { "Codex" } else { "Claude Code" };
            let s = if e == Problem::MissingCli { format!("No encuentro {name} en esta PC.") } else { format!("Hay que actualizar {name}.") };
            help(self, &s, t.text);
            self.button(12.0, y + 24.0, 158.0, 34.0, "Cómo instalarlo", Action::Install(p), true);
            let over = self.hit(182.0, y + 24.0, 162.0, 34.0, Action::OpenBrowser, "");
            self.c.rect(182.0, y + 24.0, 162.0, 34.0, 9.0, if over { t.line } else { t.raised });
            self.c.text(263.0, y + 45.5, "Probar de nuevo", 13.0, Semi, t.text, Center);
            return y + 70.0;
        }
        let failed = l.failed.is_some();
        let by_browser = p == Provider::Codex && l.url.is_some() && l.code.is_none();
        match p {
            Provider::Codex => {
                help(self, if by_browser { "Entrá en el navegador con esa cuenta." } else { "Pegá este código en la página que se abre." }, t.muted);
                self.c.rect(12.0, y + 26.0, 212.0, 40.0, 10.0, t.raised);
                let (s, size) = match (&l.code, by_browser) {
                    (Some(c), _) => (c.chars().map(|c| format!("{c}\u{a0}")).collect::<String>().trim_end().to_string(), 20.0),
                    (None, true) => ("Sin código esta vez".into(), 13.0),
                    _ if failed => ("Sin código".into(), 13.0),
                    _ => ("Pidiendo el código…".into(), 13.0),
                };
                let c = if l.code.is_some() { t.text } else { t.muted };
                self.c.text(118.0, y + 46.0 + size * 0.35, &s, size, if l.code.is_some() { Bold } else { Regular }, c, Center);
                let text = if failed {
                    "Reintentar"
                } else if by_browser {
                    "Abrir página"
                } else {
                    "Copiar y abrir"
                };
                self.button(232.0, y + 26.0, 112.0, 40.0, text, Action::OpenBrowser, l.url.is_some() || failed);
            }
            Provider::Claude => {
                help(self, "Entrá en el navegador. Si te muestra un código, pegalo acá.", t.muted);
                self.field(12.0, y + 26.0, 196.0, 40.0, "Código");
                let typed = !self.app.field.text.is_empty() && l.started;
                let (text, a) = if typed { ("Enviar código", Action::SubmitCode) } else { ("Abrir navegador", Action::OpenBrowser) };
                self.button(216.0, y + 26.0, 128.0, 40.0, text, a, true);
            }
        }
        let (s, c) = match l.failed {
            Some(Problem::Login) => ("No se completó el ingreso. Probá de nuevo.", t.out),
            Some(_) => ("No hubo respuesta. Revisá tu conexión.", t.out),
            None if l.waiting => ("Esperando tu autorización…", t.muted),
            None => ("Se conecta solo cuando termines", t.muted),
        };
        self.c.text(12.0, y + 85.0, s, 11.5, Regular, c, Left);
        if p == Provider::Claude || l.url.is_some() {
            self.link(WIDTH - 12.0, y + 85.0, if l.copied { "Enlace copiado" } else { "Copiar enlace" }, Action::CopyLink, "");
        }
        y + 98.0
    }

    // ------------------------------------------------------------ ajustes

    fn settings(&mut self) -> f32 {
        let t = self.t;
        let s = self.app.settings.clone();
        self.sub_head("Ajustes", concat!("restat ", env!("CARGO_PKG_VERSION")), 321.0);
        let mut y = HEAD + 5.0;
        // Cada tema se muestra con su propio fondo y su propio arco; el nombre sale arriba.
        const PER_ROW: usize = 6;
        let cell = (WIDTH - 24.0 + 6.0) / PER_ROW as f32;
        let mut named = t.name;
        for (i, o) in THEMES.iter().enumerate() {
            let (x, cy) = (12.0 + cell * (i % PER_ROW) as f32, y + 32.0 + 40.0 * (i / PER_ROW) as f32);
            let (w, h) = (cell - 6.0, 34.0);
            let over = self.hit(x, cy, w, h, Action::Set(Toggle::Theme(i)), "");
            if over || self.app.focus == Some(self.hits.len() - 1) {
                named = o.name;
            }
            self.c.rect(x, cy, w, h, 9.0, o.bg);
            let on = o.id == t.id;
            self.c.frame(x, cy, w, h, 9.0, if on { 2.0 } else { 1.0 }, if on || over { t.accent } else { t.edge });
            self.c.gauge(x + w / 2.0, cy + h / 2.0 + 1.5, 9.5, 4.0, 1.0, o.track);
            self.c.gauge(x + w / 2.0, cy + h / 2.0 + 1.5, 9.5, 4.0, 0.7, Ink::Logo(o.level));
        }
        self.c.text(12.0, y + 20.5, "Tema", 13.0, Regular, t.text, Left);
        self.c.text(WIDTH - 12.0, y + 20.5, named, 13.0, Semi, t.text, Right);
        y += 32.0 + 40.0 * THEMES.len().div_ceil(PER_ROW) as f32 + 2.0;
        type Pair = (&'static str, fn(bool) -> Toggle, bool, [&'static str; 2]);
        let rows: [Pair; 5] = [
            ("Porcentaje", |v| Toggle::ShowUsed(!v), !s.show_used, ["Libre", "Usado"]),
            ("Tamaño", |v| Toggle::Large(!v), !s.large, ["Normal", "Grande"]),
            ("Siempre encima", Toggle::OnTop, s.on_top, ["Sí", "No"]),
            ("Abrir con Windows", Toggle::Startup, self.app.startup, ["Sí", "No"]),
            ("Avisar cuando vuelve la cuota", Toggle::Notify, s.notify, ["Sí", "No"]),
        ];
        for (label, make, first, [a, b]) in rows {
            self.c.text(12.0, y + 20.5, label, 13.0, Regular, t.text, Left);
            self.choice(WIDTH - 12.0 - 120.0, y + 3.0, 58.0, &[(a, Action::Set(make(true)), first), (b, Action::Set(make(false)), !first)]);
            y += 32.0;
        }
        self.c.text(12.0, y + 20.5, "Opacidad en reposo", 13.0, Regular, t.text, Left);
        let (x, w) = (194.0, 112.0);
        self.hit(x, y + 4.0, w, 24.0, Action::Opacity, "");
        let at = x + 7.0 + (w - 14.0) * (s.opacity as f32 - 40.0) / 60.0;
        self.c.rect(x + 2.0, y + 14.0, w - 4.0, 4.0, 2.0, t.track);
        self.c.rect(x + 2.0, y + 14.0, at - x - 2.0, 4.0, 2.0, t.accent);
        self.c.rect(at - 7.0, y + 9.0, 14.0, 14.0, 7.0, t.accent);
        self.c.text(WIDTH - 12.0, y + 20.5, &format!("{} %", s.opacity), 12.0, Regular, t.muted, Right);
        y += 32.0;
        let hidden = self.app.hidden_count();
        if hidden > 0 {
            let text = if hidden == 1 { "1 cuenta oculta".into() } else { format!("{hidden} cuentas ocultas") };
            self.c.text(12.0, y + 20.5, &text, 13.0, Regular, t.text, Left);
            self.link(WIDTH - 12.0, y + 20.5, "Mostrar", Action::ShowHidden, "");
            y += 32.0;
        }
        y + 6.0
    }
}

fn short_problem(p: Problem) -> &'static str {
    match p {
        Problem::Login => "Volver a entrar",
        Problem::MissingCli => "Falta el CLI",
        Problem::OldCli => "CLI antiguo",
        Problem::Unreachable => "Sin respuesta",
    }
}

fn problem_text(p: Problem, who: Provider) -> String {
    let name = if who == Provider::Codex { "Codex" } else { "Claude Code" };
    match p {
        Problem::Login => "Se venció el ingreso".into(),
        Problem::MissingCli => format!("No encuentro {name} en esta PC"),
        Problem::OldCli => format!("Hay que actualizar {name}"),
        Problem::Unreachable => format!("{name} no respondió"),
    }
}
