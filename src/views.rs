//! Dibujo de las vistas. El ancho es fijo; cada vista decide su alto.
use crate::app::{Action, App, Clock, Hit, LoginState, Row, Screen, Toggle};
use crate::canvas::{Align::*, Canvas, Fonts, Ink, Rgba, Weight::*};
use crate::history::Log;
use crate::lang::Lang;
use crate::profiles::View;
use crate::quota::{self, clock, day, day_number, day_of_month, duration, rough, tiny, wait, Now, Pace, Problem, Provider};
use crate::say;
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
    l: Lang,
    at: Clock,
    hits: Vec<Hit>,
}

/// Dibuja la ventana y devuelve el lienzo con sus zonas activas.
pub fn draw<'f>(app: &App, fonts: &'f Fonts, scale: f32, at: Clock) -> (Canvas<'f>, Vec<Hit>) {
    let ui = |c| Ui { c, app, t: *Theme::find(&app.settings.theme), l: app.lang(), at, hits: vec![] };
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
            Screen::History(i) => self.history(i),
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

    /// Botón secundario.
    fn soft_button(&mut self, x: f32, y: f32, w: f32, h: f32, text: &str, action: Action) {
        let t = self.t;
        let over = self.hit(x, y, w, h, action, "");
        self.c.rect(x, y, w, h, 9.0, if over { t.line } else { t.raised });
        self.c.text(x + w / 2.0, y + h / 2.0 + 4.5, text, 13.0, Semi, t.text, Center);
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
        self.icon_button(327.0, 24.0, Action::Close, self.l.t("Cerrar: sigue junto al reloj", "Close: stays next to the clock"), false, "cerrar");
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
            "terminal" => &[&[(3.0, 4.5), (6.5, 8.0), (3.0, 11.5)], &[(8.5, 11.5), (13.0, 11.5)]],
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
        // Por volver: en lugar del cero, cuánto falta para que se pueda usar.
        let count = r.shown().and_then(|q| q.back_in(self.at.now)).and_then(|m| quota::countdown(m, self.l));
        let in_gap = count.as_ref().map(|c| c.1).or(in_gap);
        let text = count.as_ref().map_or_else(|| self.num(n.free), |c| c.0.clone());
        let (size, tone) = (if text.len() > 2 { 21.0 } else { 23.0 }, self.tone(n));
        self.c.text(cx, cy + 8.0 * k, &text, size * k, Bold, tone, Center);
        let below = match (in_gap, n.left) {
            (Some(w), _) => w.to_string(),
            (None, Some(l)) => duration(l),
            (None, None) => self.l.t("libre", "full").into(),
        };
        let c = if n.free <= 0.0 && (in_gap.is_none() || count.is_some()) { t.out } else { t.muted };
        self.c.text(cx, y + 79.0 * k, &below, if in_gap.is_some() { 11.0 } else { 11.5 }, Medium, c, Center);
    }

    /// Cuántos resets guardados tiene, con la fecha al pasar el mouse. En amarillo, si alguno está por vencer.
    fn resets(&mut self, i: usize, r: &Row, cx: f32, cy: f32) {
        let Some(q) = r.shown() else { return };
        let (Some((n, _)), Some(tip)) = (q.resets, q.resets_text(self.l)) else { return };
        let t = self.t;
        let (ink, back) = if q.reset_expires_soon(self.at.now) { (t.bg, t.low) } else { (t.accent, t.raised) };
        self.hit(cx - 9.0, cy - 9.0, 18.0, 18.0, Action::Open(i), tip);
        self.c.rect(cx - 6.5, cy - 6.5, 13.0, 13.0, 6.5, back);
        let n = if n > 9 { "9+".into() } else { n.to_string() };
        self.c.text(cx, cy + 3.5, &n, if n.len() > 1 { 8.0 } else { 10.0 }, Bold, ink, Center);
    }

    /// El mouse está en la zona recién registrada o en el numerito que va encima.
    fn over_with_resets(&self, over: bool, r: &Row) -> bool {
        over || self.app.hover == Some(self.hits.len()) && r.shown().is_some_and(|q| q.resets.is_some())
    }

    fn tip(&self, r: &Row) -> String {
        match (r.problem, r.shown()) {
            (Some(p), _) => problem_text(p, r.account.provider, self.l),
            (_, Some(q)) => q.who.clone().or(q.plan.clone()).unwrap_or_else(|| r.account.provider.label().into()),
            _ => self.l.t("Leyendo…", "Reading…").into(),
        }
    }

    // ------------------------------------------------------------ cabeza y pie

    fn main_head(&mut self) {
        let (t, l) = (self.t, self.l);
        self.hit(5.0, 4.0, 28.0, 26.0, Action::Refresh, l.t("Actualizar ahora", "Refresh now"));
        let level = self.logo_level();
        logo(&mut self.c, 7.0, 5.0, 24.0, level, &self.t.skin());
        let view = self.app.settings.view;
        let tabs = [
            (View::Strip, "cinta", l.t("Cinta", "Strip")),
            (View::Dials, "diales", l.t("Diales", "Dials")),
            (View::List, "lista", l.t("Lista", "List")),
            (View::Horizon, "horizonte", l.t("Horizonte", "Horizon")),
        ];
        for (i, (v, icon, tip)) in tabs.into_iter().enumerate() {
            self.icon_button(165.0 + 26.0 * i as f32, 25.0, Action::Show(v), tip, v == view, icon);
        }
        self.c.rect(272.0, 9.0, 1.0, 16.0, 0.0, t.line);
        self.icon_button(277.0, 24.0, Action::GoAdd, l.t("Agregar cuenta", "Add account"), false, "mas");
        self.icon_button(302.0, 24.0, Action::GoSettings, l.t("Ajustes", "Settings"), false, "ajustes");
        self.close_button();
        let best = self.app.best(self.at.now).map(|b| b.0);
        let (lead, name) = match (best, self.app.next_back(self.at.now)) {
            (Some(i), _) => (l.t("Usá ", "Use "), self.app.rows[i].account.name.clone()),
            (None, Some((_, m))) => (l.t("Volvés en ", "Back in "), wait(m)),
            _ => ("", "restat".into()),
        };
        // Con una cuenta para recomendar, el texto es un botón que abre su terminal.
        let room = 165.0 - 39.0 - if best.is_some() { 26.0 } else { 6.0 };
        let lw = self.c.width(lead, 13.0, Regular);
        let short = self.c.fit(&name, 13.0, Semi, room - lw);
        let end = 39.0 + lw + self.c.width(&short, 13.0, Semi);
        if let Some(i) = best {
            let over =
                self.hit(35.0, 5.0, end - 35.0 + 22.0, 24.0, Action::Terminal(i), say!(l, "Abrir una terminal con {name}", "Open a terminal with {name}"));
            if over {
                self.c.rect(35.0, 5.0, end - 35.0 + 22.0, 24.0, 7.0, t.hover);
            }
            self.icon("terminal", end + 3.0, 9.0, if over { t.text } else { t.muted });
        }
        let x = self.c.text(39.0, 21.5, lead, 13.0, Regular, t.muted, Left);
        self.c.text(x, 21.5, &short, 13.0, Semi, t.text, Left);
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
        self.icon_button(7.0, 24.0, Action::Back, self.l.t("Volver", "Back"), true, "volver");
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
        let l = self.l;
        let right = if let Some((i, m)) = self.app.next_back(now) {
            say!(l, "{} vuelve en {}", "{} is back in {}", self.app.rows[i].account.name, wait(m))
        } else {
            let bad = self.app.visible().filter(|(_, r)| r.needs_login()).count();
            match bad {
                0 if self.app.visible().all(|(_, r)| r.shown().is_some()) => l.t("Todas con cuota", "All have quota").into(),
                0 => String::new(),
                1 => l.t("Una cuenta sin ingreso", "1 account signed out").into(),
                n => say!(l, "{n} cuentas sin ingreso", "{n} accounts signed out"),
            }
        };
        let tip = self.app.hover.and_then(|i| self.app.hits.get(i)).map(|h| h.tip.clone()).filter(|t| !t.is_empty());
        let oldest = self.app.visible().filter_map(|(_, r)| r.shown()).map(|r| r.read_at).min();
        let ago = |s: i64| match s {
            ..60 => l.t("ahora", "just now").to_string(),
            _ => say!(l, "hace {}", "{} ago", duration((s / 60) as f64)),
        };
        let offline = self.app.visible().any(|(_, r)| r.problem == Some(Problem::Unreachable));
        let left = match (tip, oldest) {
            (Some(t), _) => t,
            _ if self.app.busy() => l.t("Leyendo…", "Reading…").into(),
            (_, Some(o)) if offline => say!(l, "Sin respuesta, leído {}", "No response, read {}", ago(now - o)),
            (_, Some(o)) => say!(l, "Leído {}", "Read {}", ago(now - o)),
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
                _ if r.needs_login() => (self.l.t("Entrar", "Sign in").to_string(), t.accent),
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
        let (t, l) = (self.t, self.l);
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
            let over = self.over_with_resets(over, r);
            if over {
                self.c.rect(x + 1.0, y - 3.0, cw - 2.0, rh - 3.0, 9.0, t.hover);
            }
            let cx = x + cw / 2.0;
            self.dial(r, cx - size / 2.0, y, size, r.needs_login().then_some(""));
            self.resets(i, r, cx + size / 2.0 - 4.5, y + 5.0);
            let name = self.c.fit(&r.account.name, 12.5, Semi, cw - 18.0);
            let w = self.c.width(&name, 12.5, Semi) + 12.0;
            self.mark(r.account.provider, cx - w / 2.0, y + size + 11.0, 7.0);
            self.c.text(cx - w / 2.0 + 12.0, y + size + 15.0, &name, 12.5, Semi, t.text, Left);
            let (note, c) = match self.pair(r) {
                _ if r.needs_login() => (if cols == 5 { l.t("Entrar", "Sign in") } else { l.t("Volver a entrar", "Sign in again") }.to_string(), t.accent),
                [_, Some((n, _))] => (say!(l, "Semana {} %", "Week {}%", self.num(n.free)), if n.free <= 20.0 { self.tone(n) } else { t.muted }),
                [Some(_), None] => {
                    (if r.shown().is_some_and(|q| q.session.is_some()) { l.t("Sesión", "Session") } else { l.t("Semana", "Week") }.into(), t.muted)
                }
                _ => (r.problem.map_or(l.t("Leyendo…", "Reading…"), |p| short_problem(p, l)).to_string(), t.muted),
            };
            let note = self.c.fit(&note, 11.0, Regular, cw - 2.0);
            self.c.text(cx, y + size + 28.5, &note, 11.0, Regular, c, Center);
        }
        HEAD + 5.0 + rh * n.div_ceil(cols) as f32
    }

    fn row_name(&mut self, i: usize, r: &Row, base: f32, max: f32) {
        self.mark(r.account.provider, 10.0, base - 4.5, 7.0);
        let room = if r.shown().is_some_and(|q| q.resets.is_some()) { 18.0 } else { 0.0 };
        let name = self.c.fit(&r.account.name, 13.0, Semi, max - room);
        let end = self.c.text(23.0, base, &name, 13.0, Semi, self.t.text, Left);
        self.resets(i, r, end + 11.5, base - 4.5);
    }

    /// Lo que va en el lugar de los números cuando no hay lectura.
    fn row_problem(&mut self, i: usize, r: &Row, x: f32, y: f32) {
        let (t, l) = (self.t, self.l);
        if r.needs_login() {
            self.c.text(x, y + 4.0, l.t("Se venció el ingreso", "Signed out"), 12.0, Regular, t.muted, Left);
            let again = l.t("Volver a entrar", "Sign in again");
            let w = self.c.width(again, 12.5, Semi) + 22.0;
            let over = self.hit(WIDTH - 10.0 - w, y - 13.0, w, 26.0, Action::Relogin(i), "");
            self.c.rect(WIDTH - 10.0 - w, y - 13.0, w, 26.0, 8.0, if over { t.accent.alpha(0.88) } else { t.accent });
            self.c.text(WIDTH - 10.0 - w / 2.0, y + 4.0, again, 12.5, Semi, t.on_accent, Center);
        } else {
            let s = r.problem.map_or(l.t("Leyendo…", "Reading…").into(), |p| problem_text(p, r.account.provider, l));
            let s = self.c.fit(&s, 12.0, Regular, WIDTH - 10.0 - x);
            self.c.text(x, y + 4.0, &s, 12.0, Regular, t.muted, Left);
        }
    }

    fn list(&mut self) -> f32 {
        let t = self.t;
        let (x1, w) = (106.0, 113.0);
        let x2 = x1 + w + 14.0;
        self.c.text(x1, HEAD + 16.0, self.l.t("Sesión", "Session"), 11.0, Regular, t.muted, Left);
        self.c.text(x2, HEAD + 16.0, self.l.t("Semana", "Week"), 11.0, Regular, t.muted, Left);
        let mut y = HEAD + 21.0;
        let all: Vec<_> = self.app.visible().collect();
        for (i, r) in all {
            let tip = self.tip(r);
            let over = self.hit(4.0, y, WIDTH - 8.0, 33.0, Action::Open(i), tip);
            if self.over_with_resets(over, r) {
                self.c.rect(4.0, y, WIDTH - 8.0, 33.0, 8.0, t.hover);
            }
            self.row_name(i, r, y + 21.0, 78.0);
            match r.shown() {
                None => self.row_problem(i, r, x1, y + 17.0),
                Some(q) => {
                    let ms = self.at.ms;
                    for (x, win, level) in [(x1, &q.session, r.session.at(ms)), (x2, &q.week, r.week.at(ms))] {
                        match win {
                            Some(win) => self.bar(x, y, w, win.at(self.at.now), level),
                            None => {
                                self.c.text(x, y + 21.0, self.l.t("Sin límite", "No limit"), 11.5, Regular, t.muted, Left);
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
        self.c.text(e + self.l.t(2.5, 1.0), y + 15.0, "%", 11.0, Medium, tone, Left);
        let c = if n.free <= 0.0 { t.out } else { t.muted };
        self.c.text(x + w, y + 15.0, &n.left.map_or(self.l.t("libre", "full").into(), if n.free <= 0.0 { wait } else { duration }), 11.0, Regular, c, Right);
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
        let (t, l, now) = (self.t, self.l, self.at.now);
        let week = self.app.settings.week_range;
        let span = if week { quota::WEEK_MIN } else { quota::SESSION_MIN };
        self.choice(10.0, HEAD + 5.0, 40.0, &[("5 h", Action::WeekRange(false), !week), ("7 d", Action::WeekRange(true), week)]);
        let (x0, w) = (122.0, WIDTH - 10.0 - 122.0);
        for (x, s) in quota::ticks(now, span, l) {
            self.c.text(x0 + w * x, HEAD + 22.0, &s, 11.0, Regular, t.muted, Left);
        }
        let mut y = HEAD + 34.0;
        let all: Vec<_> = self.app.visible().collect();
        for (i, r) in all {
            let tip = self.tip(r);
            let over = self.hit(4.0, y, WIDTH - 8.0, 33.0, Action::Open(i), tip);
            if self.over_with_resets(over, r) {
                self.c.rect(4.0, y, WIDTH - 8.0, 33.0, 8.0, t.hover);
            }
            let win = r.shown().map(|q| if week { &q.week } else { &q.session });
            match win {
                None => {
                    self.row_name(i, r, y + 21.0, 78.0);
                    self.row_problem(i, r, 106.0, y + 17.0);
                }
                Some(None) => {
                    self.row_name(i, r, y + 21.0, 90.0);
                    self.c.text(x0, y + 21.0, l.t("Sin límite en este plazo", "No limit for this range"), 11.5, Regular, t.muted, Left);
                }
                Some(Some(q)) => {
                    let n = q.at(now);
                    self.row_name(i, r, y + 14.0, 90.0);
                    // Con la semana agotada, la sesión no sirve aunque tenga margen.
                    let blocked = r.shown().and_then(|q| q.week.as_ref()).map(|w| w.at(now)).filter(|w| !week && w.free <= 0.0);
                    let n = blocked.unwrap_or(n);
                    let (note, c) = match (n.pace, n.left) {
                        (Pace::Out, Some(m)) => {
                            let s = clock(now + (m * 60.0) as i64, now, l);
                            let s = if s.contains(',') { say!(l, "vuelve en {}", "back in {}", wait(m)) } else { say!(l, "vuelve {s}", "back at {s}") };
                            (s, t.out)
                        }
                        (Pace::Out, None) => (l.t("agotada", "used up").into(), t.out),
                        (Pace::CutsIn(m), _) => (say!(l, "corta en {}", "out in {}", rough(m)), t.low),
                        (Pace::Enough, _) => (l.t("te alcanza", "will last").into(), t.muted),
                        (Pace::Unknown, _) => (l.t("sin empezar", "not started").into(), t.muted),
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
        let (t, l, now) = (self.t, self.l, self.at.now);
        let r = &self.app.rows[i].clone();
        let plan = r.reading.as_ref().and_then(|q| q.plan.clone()).unwrap_or_else(|| r.account.provider.label().into());
        if self.app.renaming {
            self.icon_button(7.0, 24.0, Action::Back, "", true, "volver");
            self.field(39.0, 4.0, 236.0, 26.0, l.t("Nombre", "Name"));
            self.button(283.0, 4.0, 66.0, 26.0, l.t("Listo", "Done"), Action::FinishRename, true);
            self.c.hline(0.0, HEAD - 1.0, WIDTH, t.line);
        } else {
            self.sub_head(&r.account.name, &plan, 270.0);
            self.icon_button(277.0, 24.0, Action::StartRename, l.t("Cambiar nombre", "Rename"), false, "lapiz");
            self.icon_button(302.0, 24.0, Action::Hide, l.t("Ocultar esta cuenta", "Hide this account"), false, "ocultar");
        }
        let word = if self.app.settings.show_used { l.t("usado", "used") } else { l.t("libre", "left") };
        self.dial(r, 10.0, HEAD + 9.0, 96.0, Some(word));
        let Some(q) = r.shown() else {
            self.c.text(122.0, HEAD + 60.0, &self.tip(r), 12.0, Regular, t.muted, Left);
            return self.facts(i, r.who(), &[]);
        };
        let lines: Vec<_> = [(true, &q.session), (false, &q.week)].into_iter().filter_map(|(s, w)| Some((s, w.as_ref()?))).collect();
        let mut y = HEAD + 57.0 - 21.0 * lines.len() as f32;
        for (is_session, win) in lines {
            let n = win.at(now);
            let x = self.c.text(120.0, y + 14.0, if is_session { l.t("Sesión", "Session") } else { l.t("Semana", "Week") }, 13.0, Regular, t.muted, Left);
            let tone = self.tone(n);
            self.c.text(x + 4.0, y + 14.0, &l.pct(self.num(n.free)), 13.0, Bold, tone, Left);
            self.c.text(
                WIDTH - 12.0,
                y + 14.0,
                &n.left.map_or(l.t("libre", "full").into(), if n.free <= 0.0 { wait } else { duration }),
                13.0,
                Medium,
                t.text,
                Right,
            );
            let waits = is_session && q.week.as_ref().is_some_and(|w| w.at(now).free <= 0.0);
            let (s, c) = match n.pace {
                _ if waits && n.free > 0.0 => (l.t("Espera a la semana", "Waiting for the week").to_string(), t.out),
                Pace::Out => (l.t("Agotada", "Used up").to_string(), t.out),
                Pace::CutsIn(m) => (say!(l, "Se corta en {}", "Runs out in {}", rough(m)), t.low),
                Pace::Enough => (l.t("Te alcanza", "Will last").into(), t.muted),
                Pace::Unknown => (l.t("Sin empezar", "Not started").into(), t.muted),
            };
            self.c.text(120.0, y + 29.5, &s, 11.5, Regular, c, Left);
            if let (Some(at), Some(_)) = (win.resets_at, n.left) {
                self.c.text(WIDTH - 12.0, y + 29.5, &clock(at, now, l), 11.5, Regular, t.muted, Right);
            }
            y += 42.0;
        }
        let mut facts: Vec<String> = vec![];
        facts.extend(q.resets_text(l));
        facts.extend(q.extra_use.as_ref().map(|x| x.text(l)));
        if !q.models.is_empty() {
            let m: Vec<_> = q.models.iter().map(|(n, u)| format!("{n} {}", l.pct(self.num(100.0 - u)))).collect();
            facts.push(say!(l, "En la semana: {}", "This week: {}", m.join(", ")));
        }
        if let Some(p) = r.problem {
            facts.push(problem_text(p, r.account.provider, l));
        }
        self.facts(i, r.who(), &facts)
    }

    /// Pie del detalle: de quién es la cuenta y lo demás que se sepa.
    fn facts(&mut self, i: usize, who: Option<&str>, facts: &[String]) -> f32 {
        let (t, l, mut y) = (self.t, self.l, HEAD + 114.0);
        self.c.hline(0.0, y, WIDTH, t.line);
        let who = self.c.fit(who.unwrap_or(l.t("El CLI no dice de qué cuenta es", "The CLI doesn't say whose it is")), 12.5, Medium, WIDTH - 126.0);
        self.link(WIDTH - 12.0, y + 19.0, l.t("Volver a entrar", "Sign in again"), Action::Relogin(i), "");
        self.c.text(12.0, y + 19.0, &who, 12.5, Medium, t.text, Left);
        y += 19.0;
        for f in facts {
            let f = self.c.fit(f, 11.5, Regular, WIDTH - 24.0);
            self.c.text(12.0, y + 17.0, &f, 11.5, Regular, t.muted, Left);
            y += 17.0;
        }
        y += 14.0;
        self.soft_button(12.0, y, 162.0, 30.0, l.t("Abrir terminal", "Open terminal"), Action::Terminal(i));
        self.soft_button(182.0, y, 162.0, 30.0, l.t("Historial", "History"), Action::History(i));
        y + 42.0
    }

    // ------------------------------------------------------------ historial

    fn history(&mut self, i: usize) -> f32 {
        let (t, l, now) = (self.t, self.l, self.at.now);
        let r = &self.app.rows[i];
        self.sub_head(&r.account.name, l.t("historial", "history"), 321.0);
        let empty = Log::default();
        let log = self.app.history.of(&r.account.dir, r.who()).unwrap_or(&empty);
        if log.weeks.is_empty() {
            let (a, b) = if r.reading.as_ref().is_some_and(|q| q.week.is_none()) {
                (l.t("Esta cuenta no tiene límite semanal.", "This account has no weekly limit."), "")
            } else {
                (
                    l.t("Todavía no hay nada para mostrar.", "Nothing to show yet."),
                    l.t("restat lo va armando mientras está abierto.", "restat builds it while it's running."),
                )
            };
            self.c.text(12.0, HEAD + 24.0, a, 13.0, Semi, t.text, Left);
            self.c.text(12.0, HEAD + 42.0, b, 11.5, Regular, t.muted, Left);
            return HEAD + 56.0;
        }

        // Cuánto de la semana se gastó en cada uno de los últimos catorce días.
        const DAYS: i32 = 14;
        self.c.text(12.0, HEAD + 20.0, l.t("Por día", "Per day"), 13.0, Semi, t.text, Left);
        self.c.text(WIDTH - 12.0, HEAD + 20.0, l.t("% de la semana", "% of the week"), 11.5, Regular, t.muted, Right);
        let (today, base, tall) = (day_number(now), HEAD + 92.0, 44.0);
        let spent = |d: i32| log.days.iter().find(|x| x.0 == d).map(|x| x.1);
        let top = (0..DAYS).filter_map(|k| spent(today - k)).fold(10.0, f64::max);
        let cell = (WIDTH - 24.0) / DAYS as f32;
        for k in 0..DAYS {
            let d = today - (DAYS - 1 - k);
            let cx = 12.0 + cell * (k as f32 + 0.5);
            // Un día sin lecturas queda en blanco: no es lo mismo que no haber gastado.
            if let Some(v) = spent(d) {
                let h = ((v / top) as f32 * tall).max(1.5);
                self.c.rect(cx - 8.0, base - h, 16.0, h, 3.0f32.min(h / 2.0), if d == today { t.accent } else { t.accent.alpha(0.55) });
                if v >= 0.5 {
                    self.c.text(cx, base - h - 4.0, &format!("{v:.0}"), 11.0, Medium, t.text, Center);
                }
            }
            let (w, c) = if d == today { (Semi, t.text) } else { (Regular, t.muted) };
            self.c.text(cx, base + 14.0, &day_of_month(d).to_string(), 11.0, w, c, Center);
        }

        let mut y = base + 24.0;
        self.c.hline(0.0, y, WIDTH, t.line);
        self.c.text(12.0, y + 20.0, l.t("Por semana", "Per week"), 13.0, Semi, t.text, Left);
        y += 26.0;
        for w in log.weeks.iter().rev().take(6) {
            let open = !w.closed(now);
            let label = if open { l.t("Esta", "Current").to_string() } else { say!(l, "Al {}", "To {}", day(w.resets_at, l)) };
            self.c.text(12.0, y + 15.0, &label, 12.0, Regular, t.muted, Left);
            let (x, wide) = (72.0, 112.0);
            let used = (w.used / 100.0) as f32 * wide;
            // Lo que se venció sin usar va del mismo color que «queda poco», más suave.
            let known = !open && w.is_exact();
            self.c.rect(x, y + 7.5, wide, 7.0, 3.5, if known { t.low.alpha(0.45) } else { t.track });
            if used > 0.5 {
                self.c.rect(x, y + 7.5, used.max(4.0), 7.0, 3.5, t.accent);
            }
            let left = match (open, known) {
                (true, _) => say!(l, "{:.0} % usado", "{:.0}% used", w.used),
                (_, true) => say!(l, "{:.0} % usado, {:.0} % vencido", "{:.0}% used, {:.0}% expired", w.used, 100.0 - w.used.round()),
                _ => say!(l, "Al menos {:.0} % usado", "At least {:.0}% used", w.used),
            };
            self.c.text(WIDTH - 12.0, y + 15.0, &left, 11.5, Medium, t.text, Right);
            y += 21.0;
        }
        let note = match log.wasted(now) {
            Some(v) => say!(l, "En promedio se te vence {v:.0} % de la semana sin usar.", "On average, {v:.0}% of your week expires unused."),
            None => l.t("El promedio aparece con dos semanas completas.", "The average shows up after two full weeks.").into(),
        };
        self.c.text(12.0, y + 17.0, &note, 11.5, Regular, t.muted, Left);
        y + 28.0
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
        let (t, l) = (self.t, self.l);
        logo(&mut self.c, 14.0, 14.0, 48.0, 0.7, &self.t.skin());
        self.close_button();
        self.c.text(76.0, 34.0, l.t("Todavía no hay cuentas", "No accounts yet"), 14.0, Semi, t.text, Left);
        self.c.text(
            76.0,
            52.0,
            l.t("Entrá con Codex o Claude y mirá tu cuota acá.", "Sign in to Codex or Claude to see your quota."),
            11.5,
            Regular,
            t.muted,
            Left,
        );
        let hidden = self.app.hidden_count();
        self.button(14.0, 74.0, if hidden > 0 { 158.0 } else { 328.0 }, 34.0, l.t("Agregar cuenta", "Add account"), Action::GoAdd, true);
        if hidden > 0 {
            self.soft_button(184.0, 74.0, 158.0, 34.0, l.t("Mostrar ocultas", "Show hidden"), Action::ShowHidden);
        }
        122.0
    }

    fn pick(&mut self) -> f32 {
        let (t, l) = (self.t, self.l);
        self.sub_head(l.t("Agregar cuenta", "Add account"), "", 321.0);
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
        self.field(12.0, HEAD + 59.0, 252.0, 32.0, l.t("Nombre", "Name"));
        self.button(272.0, HEAD + 59.0, 72.0, 32.0, l.t("Entrar", "Sign in"), Action::Connect, true);
        HEAD + 103.0
    }

    fn login(&mut self, s: &LoginState) -> f32 {
        let (t, l, p) = (self.t, self.l, s.account.provider);
        let title =
            if s.is_again() { say!(l, "Volver a entrar: {}", "Sign in again: {}", s.account.name) } else { say!(l, "Entrar a {}", "Sign in to {}", p.label()) };
        // Para no entrar con otra cuenta por error.
        let who = self.app.rows.iter().find(|r| s.is_again() && r.account.dir == s.account.dir).and_then(|r| r.who()).unwrap_or("");
        self.sub_head(&title, who, 321.0);
        let y = HEAD + 11.0;
        let help = |u: &mut Self, text: &str, c: Rgba| {
            u.c.text(12.0, y + 12.0, text, 12.5, Regular, c, Left);
        };
        if let Some(e) = s.failed.filter(|e| matches!(e, Problem::MissingCli | Problem::OldCli)) {
            help(self, &format!("{}.", problem_text(e, p, l)), t.text);
            self.button(12.0, y + 24.0, 158.0, 34.0, l.t("Cómo instalarlo", "How to install it"), Action::Install(p), true);
            self.soft_button(182.0, y + 24.0, 162.0, 34.0, l.t("Probar de nuevo", "Try again"), Action::OpenBrowser);
            return y + 70.0;
        }
        let failed = s.failed.is_some();
        let by_browser = p == Provider::Codex && s.url.is_some() && s.code.is_none();
        match p {
            Provider::Codex => {
                let how = if by_browser {
                    l.t("Entrá en el navegador con esa cuenta.", "Sign in to that account in the browser.")
                } else {
                    l.t("Pegá este código en la página que se abre.", "Paste this code on the page that opens.")
                };
                help(self, how, t.muted);
                self.c.rect(12.0, y + 26.0, 212.0, 40.0, 10.0, t.raised);
                let (code, size) = match (&s.code, by_browser) {
                    (Some(c), _) => (c.chars().map(|c| format!("{c}\u{a0}")).collect::<String>().trim_end().to_string(), 20.0),
                    (None, true) => (l.t("Sin código esta vez", "No code this time").into(), 13.0),
                    _ if failed => (l.t("Sin código", "No code").into(), 13.0),
                    _ => (l.t("Pidiendo el código…", "Getting the code…").into(), 13.0),
                };
                let c = if s.code.is_some() { t.text } else { t.muted };
                self.c.text(118.0, y + 46.0 + size * 0.35, &code, size, if s.code.is_some() { Bold } else { Regular }, c, Center);
                let text = if failed {
                    l.t("Reintentar", "Retry")
                } else if by_browser {
                    l.t("Abrir página", "Open page")
                } else {
                    l.t("Copiar y abrir", "Copy and open")
                };
                self.button(232.0, y + 26.0, 112.0, 40.0, text, Action::OpenBrowser, s.url.is_some() || failed);
            }
            Provider::Claude => {
                help(
                    self,
                    l.t("Entrá en el navegador. Si te muestra un código, pegalo acá.", "Sign in using the browser. If it shows a code, paste it here."),
                    t.muted,
                );
                self.field(12.0, y + 26.0, 196.0, 40.0, l.t("Código", "Code"));
                let typed = !self.app.field.text.is_empty() && s.started;
                let (text, a) = if typed {
                    (l.t("Enviar código", "Send code"), Action::SubmitCode)
                } else {
                    (l.t("Abrir navegador", "Open browser"), Action::OpenBrowser)
                };
                self.button(216.0, y + 26.0, 128.0, 40.0, text, a, true);
            }
        }
        let (state, c) = match s.failed {
            Some(Problem::Login) => (l.t("No se completó el ingreso. Probá de nuevo.", "Sign-in wasn't completed. Try again."), t.out),
            Some(_) => (l.t("No hubo respuesta. Revisá tu conexión.", "No response. Check your connection."), t.out),
            None if s.waiting => (l.t("Esperando tu autorización…", "Waiting for your approval…"), t.muted),
            None => (l.t("Se conecta solo cuando termines", "Connects by itself when you finish"), t.muted),
        };
        self.c.text(12.0, y + 85.0, state, 11.5, Regular, c, Left);
        if p == Provider::Claude || s.url.is_some() {
            self.link(
                WIDTH - 12.0,
                y + 85.0,
                if s.copied { l.t("Enlace copiado", "Link copied") } else { l.t("Copiar enlace", "Copy link") },
                Action::CopyLink,
                "",
            );
        }
        y + 98.0
    }

    // ------------------------------------------------------------ ajustes

    fn settings(&mut self) -> f32 {
        let (t, l) = (self.t, self.l);
        let s = self.app.settings.clone();
        let newer = self.app.newer().map(String::from);
        let known = s.updates && !s.latest.is_empty() && newer.is_none();
        let note = concat!("restat ", env!("CARGO_PKG_VERSION")).to_string() + if known { l.t(", al día", ", up to date") } else { "" };
        self.sub_head(l.t("Ajustes", "Settings"), &note, 321.0);
        let mut y = HEAD + 5.0;
        // Cada tema se muestra con su propio fondo y su propio arco; el nombre sale arriba.
        const PER_ROW: usize = 6;
        let cell = (WIDTH - 24.0 + 6.0) / PER_ROW as f32;
        let mut named = t.name[l as usize];
        for (i, o) in THEMES.iter().enumerate() {
            let (x, cy) = (12.0 + cell * (i % PER_ROW) as f32, y + 32.0 + 40.0 * (i / PER_ROW) as f32);
            let (w, h) = (cell - 6.0, 34.0);
            let over = self.hit(x, cy, w, h, Action::Set(Toggle::Theme(i)), "");
            if over || self.app.focus == Some(self.hits.len() - 1) {
                named = o.name[l as usize];
            }
            self.c.rect(x, cy, w, h, 9.0, o.bg);
            let on = o.id == t.id;
            self.c.frame(x, cy, w, h, 9.0, if on { 2.0 } else { 1.0 }, if on || over { t.accent } else { t.edge });
            self.c.gauge(x + w / 2.0, cy + h / 2.0 + 1.5, 9.5, 4.0, 1.0, o.track);
            self.c.gauge(x + w / 2.0, cy + h / 2.0 + 1.5, 9.5, 4.0, 0.7, Ink::Logo(o.level));
        }
        self.c.text(12.0, y + 20.5, l.t("Tema", "Theme"), 13.0, Regular, t.text, Left);
        self.c.text(WIDTH - 12.0, y + 20.5, named, 13.0, Semi, t.text, Right);
        y += 32.0 + 40.0 * THEMES.len().div_ceil(PER_ROW) as f32 + 2.0;
        type Pair = (&'static str, fn(bool) -> Toggle, bool, [&'static str; 2]);
        let yes = [l.t("Sí", "Yes"), "No"];
        let rows: [Pair; 8] = [
            // Los nombres de los idiomas no se traducen.
            ("Idioma / Language", |v| Toggle::Lang(if v { Lang::Es } else { Lang::En }), l == Lang::Es, ["Español", "English"]),
            (l.t("Porcentaje", "Percentage"), |v| Toggle::ShowUsed(!v), !s.show_used, [l.t("Libre", "Left"), l.t("Usado", "Used")]),
            (l.t("Tamaño", "Size"), |v| Toggle::Large(!v), !s.large, ["Normal", l.t("Grande", "Large")]),
            (l.t("Siempre encima", "Always on top"), Toggle::OnTop, s.on_top, yes),
            (l.t("Abrir con Windows", "Open with Windows"), Toggle::Startup, self.app.startup, yes),
            (l.t("Avisar cuando vuelve la cuota", "Tell me when quota is back"), Toggle::Notify, s.notify, yes),
            (l.t("Avisar antes de que se corte", "Warn me before it runs out"), Toggle::Warn, s.warn, yes),
            (l.t("Avisar si hay versión nueva", "Tell me about new versions"), Toggle::Updates, s.updates, yes),
        ];
        for (label, make, first, [a, b]) in rows {
            self.c.text(12.0, y + 20.5, label, 13.0, Regular, t.text, Left);
            self.choice(WIDTH - 12.0 - 120.0, y + 3.0, 58.0, &[(a, Action::Set(make(true)), first), (b, Action::Set(make(false)), !first)]);
            y += 32.0;
        }
        self.c.text(12.0, y + 20.5, l.t("Opacidad en reposo", "Opacity when idle"), 13.0, Regular, t.text, Left);
        let (x, w) = (194.0, 112.0);
        self.hit(x, y + 4.0, w, 24.0, Action::Opacity, "");
        let at = x + 7.0 + (w - 14.0) * (s.opacity as f32 - 40.0) / 60.0;
        self.c.rect(x + 2.0, y + 14.0, w - 4.0, 4.0, 2.0, t.track);
        self.c.rect(x + 2.0, y + 14.0, at - x - 2.0, 4.0, 2.0, t.accent);
        self.c.rect(at - 7.0, y + 9.0, 14.0, 14.0, 7.0, t.accent);
        self.c.text(WIDTH - 12.0, y + 20.5, &l.pct(s.opacity), 12.0, Regular, t.muted, Right);
        y += 32.0;
        let hidden = self.app.hidden_count();
        if hidden > 0 {
            let text =
                if hidden == 1 { l.t("1 cuenta oculta", "1 hidden account").into() } else { say!(l, "{hidden} cuentas ocultas", "{hidden} hidden accounts") };
            self.c.text(12.0, y + 20.5, &text, 13.0, Regular, t.text, Left);
            self.link(WIDTH - 12.0, y + 20.5, l.t("Mostrar", "Show"), Action::ShowHidden, "");
            y += 32.0;
        }
        if let Some(v) = newer {
            self.c.text(12.0, y + 20.5, &say!(l, "Salió restat {v}", "restat {v} is out"), 13.0, Regular, t.text, Left);
            self.link(WIDTH - 12.0, y + 20.5, l.t("Descargar", "Download"), Action::Download, "");
            y += 32.0;
        }
        y + 6.0
    }
}

fn short_problem(p: Problem, l: Lang) -> &'static str {
    match p {
        Problem::Login => l.t("Volver a entrar", "Sign in again"),
        Problem::MissingCli => l.t("Falta el CLI", "CLI missing"),
        Problem::OldCli => l.t("CLI antiguo", "Old CLI"),
        Problem::Unreachable => l.t("Sin respuesta", "No response"),
    }
}

fn problem_text(p: Problem, who: Provider, l: Lang) -> String {
    let name = if who == Provider::Codex { "Codex" } else { "Claude Code" };
    match p {
        Problem::Login => l.t("Se venció el ingreso", "Signed out").into(),
        Problem::MissingCli => say!(l, "No encuentro {name} en esta PC", "Can't find {name} on this PC"),
        Problem::OldCli => say!(l, "Hay que actualizar {name}", "{name} needs an update"),
        Problem::Unreachable => say!(l, "{name} no respondió", "{name} didn't respond"),
    }
}
