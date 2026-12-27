//! Estado de la ventana. No sabe nada de Windows: recibe acciones y devuelve efectos.
use crate::cli::{self, LoginEvent};
use crate::profiles::{self, Account, Settings, View};
use crate::quota::{self, Problem, Provider, Reading};
use crate::themes::THEMES;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub const SWEEP_MS: u64 = 900;

#[derive(Clone, Copy, Debug)]
pub struct Clock {
    /// Segundos Unix.
    pub now: i64,
    /// Milisegundos que solo avanzan, para las animaciones.
    pub ms: u64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Toggle {
    /// Posición en `themes::THEMES`.
    Theme(usize),
    ShowUsed(bool),
    Large(bool),
    OnTop(bool),
    Startup(bool),
    Notify(bool),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Show(View),
    Expand,
    Open(usize),
    Back,
    Refresh,
    GoAdd,
    GoSettings,
    WeekRange(bool),
    Pick(Provider),
    Connect,
    OpenBrowser,
    CopyLink,
    SubmitCode,
    Relogin(usize),
    StartRename,
    FinishRename,
    Hide,
    ShowHidden,
    Set(Toggle),
    Opacity,
    Field,
    Install(Provider),
    /// Esconde la ventana; restat sigue junto al reloj.
    Close,
}

#[derive(Debug, PartialEq)]
pub enum Effect {
    Read(Account),
    StartLogin(Account),
    CancelLogin,
    Submit(String),
    Copy(String),
    OpenUrl(String),
    Notify {
        title: String,
        text: String,
    },
    Startup(bool),
    /// Cambió algo que la ventana debe aplicar: tamaño, siempre encima, opacidad.
    Window,
    HideWindow,
    Save,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Key {
    Char(char),
    Backspace,
    Delete,
    Left,
    Right,
    Home,
    End,
    SelectAll,
    Enter,
    Esc,
    Tab { back: bool },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Screen {
    Main,
    Detail(usize),
    Pick,
    Login,
    Settings,
}

/// Valor que se desliza hacia su destino.
#[derive(Clone, Copy, Debug, Default)]
pub struct Tween {
    from: f64,
    pub to: f64,
    start: Option<u64>,
}

impl Tween {
    fn still(v: f64) -> Tween {
        Tween { from: v, to: v, start: None }
    }
    pub fn at(&self, ms: u64) -> f64 {
        let Some(s) = self.start else { return self.to };
        let t = (ms.saturating_sub(s) as f64 / SWEEP_MS as f64).min(1.0);
        // Sube, se pasa apenas y vuelve: el mismo gesto del logo animado.
        let e = 1.0 - (1.0 - t).powi(3) + 0.9 * t * t * (1.0 - t) * (1.0 - t);
        self.from + (self.to - self.from) * e
    }
    fn running(&self, ms: u64) -> bool {
        self.start.is_some_and(|s| ms < s + SWEEP_MS)
    }
}

#[derive(Clone, Debug)]
pub struct Row {
    pub account: Account,
    pub reading: Option<Reading>,
    pub problem: Option<Problem>,
    pub busy: bool,
    pub session: Tween,
    pub week: Tween,
    was_out: bool,
}

impl Row {
    fn new(account: Account, reading: Option<Reading>, now: i64) -> Row {
        let mut r = Row {
            account,
            // Como estaba al leerla: si volvió con restat cerrado, también se avisa.
            was_out: reading.as_ref().is_some_and(|r| r.is_out(r.read_at)),
            reading,
            problem: None,
            busy: false,
            session: Tween::default(),
            week: Tween::default(),
        };
        let (s, w) = r.levels(now);
        (r.session, r.week) = (Tween::still(s), Tween::still(w));
        r
    }

    fn levels(&self, now: i64) -> (f64, f64) {
        let f = |w: Option<&quota::Window>| w.map_or(0.0, |w| w.at(now).free);
        let r = self.reading.as_ref();
        (f(r.and_then(|r| r.session.as_ref())), f(r.and_then(|r| r.week.as_ref())))
    }

    pub fn needs_login(&self) -> bool {
        self.problem == Some(Problem::Login)
    }

    /// El correo se sigue mostrando aunque se haya vencido el ingreso.
    pub fn who(&self) -> Option<&str> {
        self.reading.as_ref()?.who.as_deref()
    }

    /// Lectura que se puede mostrar: una cuenta sin ingreso ya no la tiene.
    pub fn shown(&self) -> Option<&Reading> {
        self.reading.as_ref().filter(|_| !self.needs_login())
    }

    fn slide(&mut self, sweep: bool, animate: bool, c: Clock) {
        let (s, w) = self.levels(c.now);
        for (t, to) in [(&mut self.session, s), (&mut self.week, w)] {
            let from = if sweep { 3.0 } else { t.at(c.ms) };
            *t = if animate && (from - to).abs() > 0.05 { Tween { from, to, start: Some(c.ms) } } else { Tween::still(to) };
        }
    }
}

#[derive(Clone, Debug)]
pub struct LoginState {
    pub account: Account,
    /// Fila que se está reconectando; `None` si la cuenta es nueva.
    again: bool,
    pub url: Option<String>,
    pub code: Option<String>,
    pub started: bool,
    pub waiting: bool,
    pub copied: bool,
    copy_when_ready: bool,
    pub failed: Option<Problem>,
}

#[derive(Clone, Debug, Default)]
pub struct Field {
    pub text: String,
    /// En caracteres, no en bytes.
    pub caret: usize,
    /// Todo el texto seleccionado: lo próximo que se escriba lo reemplaza.
    pub all: bool,
}

impl Field {
    fn set(&mut self, t: &str) {
        self.text = t.to_string();
        self.caret = t.chars().count();
        self.all = false;
    }
    fn byte(&self, n: usize) -> usize {
        self.text.char_indices().nth(n).map_or(self.text.len(), |(i, _)| i)
    }
    fn insert(&mut self, s: &str) {
        if self.all {
            self.set("");
        }
        for c in s.chars().filter(|c| !c.is_control()) {
            if self.text.chars().count() < 2048 {
                self.text.insert(self.byte(self.caret), c);
                self.caret += 1;
            }
        }
    }
    fn key(&mut self, k: Key) {
        let len = self.text.chars().count();
        if std::mem::take(&mut self.all) && matches!(k, Key::Char(_) | Key::Backspace | Key::Delete) {
            self.set("");
            if !matches!(k, Key::Char(_)) {
                return;
            }
        }
        match k {
            Key::SelectAll => (self.all, self.caret) = (len > 0, len),
            Key::Char(c) => self.insert(&c.to_string()),
            Key::Backspace if self.caret > 0 => {
                self.caret -= 1;
                self.text.remove(self.byte(self.caret));
            }
            Key::Delete if self.caret < len => {
                self.text.remove(self.byte(self.caret));
            }
            Key::Left => self.caret = self.caret.saturating_sub(1),
            Key::Right => self.caret = (self.caret + 1).min(len),
            Key::Home => self.caret = 0,
            Key::End => self.caret = len,
            _ => {}
        }
    }
}

#[derive(Clone, Debug)]
pub struct Hit {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub action: Action,
    pub tip: String,
}

pub struct App {
    pub settings: Settings,
    pub rows: Vec<Row>,
    pub screen: Screen,
    pub login: Option<LoginState>,
    pub picked: Provider,
    pub field: Field,
    pub renaming: bool,
    pub startup: bool,
    pub animate: bool,
    pub hits: Vec<Hit>,
    pub hover: Option<usize>,
    pub focus: Option<usize>,
    pub hover_window: bool,
    /// Si el CLI está instalado; se reemplaza en las pruebas.
    pub has_cli: fn(Provider) -> bool,
    last_panel: View,
    sweep: bool,
    home: PathBuf,
}

impl App {
    pub fn new(settings: Settings, mut cached: HashMap<PathBuf, Reading>, home: &Path, c: Clock) -> App {
        let rows = settings.accounts.iter().map(|a| Row::new(a.clone(), cached.remove(&a.dir), c.now)).collect();
        App {
            last_panel: if settings.view == View::Strip { View::Dials } else { settings.view },
            settings,
            rows,
            screen: Screen::Main,
            login: None,
            picked: Provider::Codex,
            field: Field::default(),
            renaming: false,
            startup: false,
            animate: true,
            hits: vec![],
            hover: None,
            focus: None,
            hover_window: false,
            has_cli: |p| cli::find(p).is_some(),
            sweep: false,
            home: home.to_path_buf(),
        }
    }

    /// Filas a la vista, con su índice real.
    pub fn visible(&self) -> impl Iterator<Item = (usize, &Row)> {
        self.rows.iter().enumerate().filter(|(_, r)| !r.account.hidden)
    }

    pub fn hidden_count(&self) -> usize {
        self.rows.iter().filter(|r| r.account.hidden).count()
    }

    /// La cuenta que conviene usar ahora: la que tiene más margen en su ventana más apretada.
    pub fn best(&self, now: i64) -> Option<(usize, f64)> {
        let mut best: Option<(usize, f64)> = None;
        for (i, r) in self.visible() {
            let Some(free) = r.shown().map(|r| r.usable(now)).filter(|f| *f > 0.0) else { continue };
            if best.is_none_or(|b| free > b.1) {
                best = Some((i, free));
            }
        }
        best
    }

    /// La próxima cuenta agotada que vuelve, y en cuántos minutos.
    pub fn next_back(&self, now: i64) -> Option<(usize, f64)> {
        let all = self.visible().filter_map(|(i, r)| Some((i, r.shown()?.back_in(now)?)));
        all.min_by(|a, b| a.1.total_cmp(&b.1))
    }

    pub fn busy(&self) -> bool {
        self.rows.iter().any(|r| r.busy)
    }

    pub fn animating(&self, ms: u64) -> bool {
        self.animate && (self.sweep && self.busy() || self.rows.iter().any(|r| r.session.running(ms) || r.week.running(ms)))
    }

    /// Mientras lee por pedido tuyo, el arco del logo respira.
    pub fn sweeping(&self) -> bool {
        self.sweep && self.busy() && self.animate
    }

    pub fn wants_text(&self) -> bool {
        match self.screen {
            Screen::Pick => true,
            Screen::Detail(_) => self.renaming,
            Screen::Login => self.login.as_ref().is_some_and(|l| l.account.provider == Provider::Claude && l.failed != Some(Problem::MissingCli)),
            _ => false,
        }
    }

    pub fn opacity(&self) -> f32 {
        if self.hover_window || self.wants_text() {
            1.0
        } else {
            self.settings.opacity as f32 / 100.0
        }
    }

    fn sync(&mut self) {
        self.settings.accounts = self.rows.iter().map(|r| r.account.clone()).collect();
    }

    /// Busca perfiles nuevos en disco y pide la cuota de todas las cuentas visibles.
    pub fn refresh(&mut self, manual: bool, c: Clock) -> Vec<Effect> {
        let mut fx = vec![];
        let mut known: Vec<Account> = self.rows.iter().map(|r| r.account.clone()).collect();
        if profiles::discover(&mut known, &self.home) {
            for a in known.drain(self.rows.len()..) {
                self.rows.push(Row::new(a, None, c.now));
            }
            self.sync();
            fx.push(Effect::Save);
        }
        self.sweep = manual;
        for r in self.rows.iter_mut().filter(|r| !r.account.hidden && !r.busy) {
            r.busy = true;
            fx.push(Effect::Read(r.account.clone()));
        }
        fx
    }

    fn read_one(&mut self, i: usize) -> Effect {
        self.rows[i].busy = true;
        Effect::Read(self.rows[i].account.clone())
    }

    pub fn on_read(&mut self, dir: &Path, result: Result<Reading, Problem>, c: Clock) -> Vec<Effect> {
        let (sweep, animate) = (self.sweep, self.animate);
        let notify = self.settings.notify;
        let mut fx = vec![Effect::Save];
        let Some(r) = self.rows.iter_mut().find(|r| r.account.dir == dir) else { return vec![] };
        let first = r.reading.is_none();
        r.busy = false;
        match result {
            Ok(mut reading) => {
                // Si esta vez no informó el correo, vale el último.
                reading.who = reading.who.or_else(|| r.reading.as_mut()?.who.take());
                let out = reading.is_out(c.now);
                if r.was_out && !out && notify && !r.account.hidden {
                    fx.push(Effect::Notify {
                        title: format!("{} volvió a tener cuota", r.account.name),
                        text: format!("Tenés {:.0} % libre.", reading.usable(c.now)),
                    });
                }
                r.was_out = out;
                r.reading = Some(reading);
                r.problem = None;
            }
            Err(p) => r.problem = Some(p),
        }
        r.slide(sweep || first, animate, c);
        fx
    }

    pub fn on_login(&mut self, e: LoginEvent, c: Clock) -> Vec<Effect> {
        let Some(l) = self.login.as_mut() else { return vec![] };
        match e {
            LoginEvent::Ready { url, code } => {
                let copy = std::mem::take(&mut l.copy_when_ready);
                l.code = code;
                l.url = Some(url.clone());
                if copy {
                    l.copied = true;
                    return vec![Effect::Copy(url)];
                }
                vec![]
            }
            LoginEvent::Failed(p) => {
                (l.failed, l.started, l.waiting, l.copied) = (Some(p), false, false, false);
                vec![Effect::CancelLogin]
            }
            LoginEvent::Done => {
                let Some(l) = self.login.take() else { return vec![] };
                self.screen = Screen::Main;
                self.field.set("");
                let at = self.rows.iter().position(|r| r.account.dir == l.account.dir);
                let i = at.unwrap_or_else(|| {
                    self.rows.push(Row::new(l.account.clone(), None, c.now));
                    self.rows.len() - 1
                });
                self.rows[i].account.hidden = false;
                self.rows[i].problem = None;
                // Pudo entrar con otra cuenta.
                if let Some(q) = &mut self.rows[i].reading {
                    q.who = None;
                }
                self.sync();
                vec![Effect::CancelLogin, Effect::Save, self.read_one(i)]
            }
        }
    }

    fn begin_login(&mut self, account: Account, again: bool) -> Vec<Effect> {
        let missing = !(self.has_cli)(account.provider);
        // Codex entrega el código al empezar; Claude abre el navegador, así que espera el clic.
        let start = account.provider == Provider::Codex && !missing;
        self.field.set("");
        self.screen = Screen::Login;
        self.login = Some(LoginState {
            account: account.clone(),
            again,
            url: None,
            code: None,
            started: start,
            waiting: false,
            copied: false,
            copy_when_ready: false,
            failed: missing.then_some(Problem::MissingCli),
        });
        if start {
            vec![Effect::StartLogin(account)]
        } else {
            vec![]
        }
    }

    pub fn act(&mut self, a: Action, c: Clock) -> Vec<Effect> {
        match a {
            Action::Show(v) => {
                if v != View::Strip {
                    self.last_panel = v;
                }
                self.settings.view = v;
                self.screen = Screen::Main;
                vec![Effect::Save]
            }
            Action::Expand => self.act(Action::Show(self.last_panel), c),
            Action::Open(i) if self.rows[i].needs_login() => self.act(Action::Relogin(i), c),
            Action::Open(i) => {
                self.screen = Screen::Detail(i);
                self.renaming = false;
                vec![]
            }
            Action::Back => {
                let mut fx = vec![];
                if self.login.take().is_some() {
                    fx.push(Effect::CancelLogin);
                }
                self.screen = Screen::Main;
                self.renaming = false;
                self.field.set("");
                fx
            }
            Action::Refresh => self.refresh(true, c),
            Action::GoAdd => {
                self.screen = Screen::Pick;
                self.field.set("");
                vec![]
            }
            Action::GoSettings => {
                self.screen = Screen::Settings;
                vec![]
            }
            Action::WeekRange(w) => {
                self.settings.week_range = w;
                vec![Effect::Save]
            }
            Action::Pick(p) => {
                self.picked = p;
                vec![]
            }
            Action::Connect => {
                let known: Vec<Account> = self.rows.iter().map(|r| r.account.clone()).collect();
                let mut account = profiles::next_free(self.picked, &self.home, &known);
                let name = self.field.text.trim();
                if !name.is_empty() {
                    account.name = name.chars().take(40).collect();
                }
                self.begin_login(account, false)
            }
            Action::Relogin(i) => self.begin_login(self.rows[i].account.clone(), true),
            Action::OpenBrowser => {
                let Some(l) = self.login.as_mut() else { return vec![] };
                let mut fx = vec![];
                l.failed = None;
                if !l.started {
                    l.started = true;
                    (l.url, l.code) = (None, None);
                    fx.push(Effect::StartLogin(l.account.clone()));
                }
                match (l.account.provider, &l.url) {
                    (Provider::Codex, Some(u)) => {
                        l.waiting = true;
                        fx.extend(l.code.clone().map(Effect::Copy));
                        fx.push(Effect::OpenUrl(u.clone()));
                    }
                    // Al reintentar, Codex vuelve a pedir un código antes de abrir nada.
                    (Provider::Codex, None) => {}
                    // Claude abre el navegador por su cuenta al arrancar; después, lo reabrimos.
                    (Provider::Claude, u) => {
                        l.waiting = true;
                        fx.extend(u.clone().map(Effect::OpenUrl));
                    }
                }
                fx
            }
            Action::CopyLink => {
                let Some(l) = self.login.as_mut() else { return vec![] };
                if let Some(u) = l.url.clone() {
                    (l.copied, l.waiting) = (true, true);
                    return vec![Effect::Copy(u)];
                }
                l.copy_when_ready = true;
                if l.started {
                    return vec![];
                }
                (l.started, l.waiting, l.failed) = (true, true, None);
                vec![Effect::StartLogin(l.account.clone())]
            }
            Action::SubmitCode => {
                let code = self.field.text.trim().to_string();
                if code.is_empty() {
                    vec![]
                } else {
                    vec![Effect::Submit(code)]
                }
            }
            Action::StartRename => {
                if let Screen::Detail(i) = self.screen {
                    self.renaming = true;
                    let name = self.rows[i].account.name.clone();
                    self.field.set(&name);
                    self.field.all = true;
                }
                vec![]
            }
            Action::FinishRename => {
                self.renaming = false;
                let name: String = self.field.text.trim().chars().take(40).collect();
                if let (Screen::Detail(i), false) = (self.screen, name.is_empty()) {
                    self.rows[i].account.name = name;
                    self.sync();
                }
                vec![Effect::Save]
            }
            Action::Hide => {
                if let Screen::Detail(i) = self.screen {
                    self.rows[i].account.hidden = true;
                    self.sync();
                }
                self.screen = Screen::Main;
                vec![Effect::Save]
            }
            Action::ShowHidden => {
                self.rows.iter_mut().for_each(|r| r.account.hidden = false);
                self.sync();
                self.screen = Screen::Main;
                let mut fx = self.refresh(false, c);
                fx.push(Effect::Save);
                fx
            }
            Action::Set(t) => {
                let s = &mut self.settings;
                match t {
                    Toggle::Theme(i) => s.theme = THEMES[i].id.into(),
                    Toggle::ShowUsed(v) => s.show_used = v,
                    Toggle::Large(v) => s.large = v,
                    Toggle::OnTop(v) => s.on_top = v,
                    Toggle::Notify(v) => s.notify = v,
                    Toggle::Startup(v) => {
                        self.startup = v;
                        return vec![Effect::Startup(v)];
                    }
                }
                vec![Effect::Window, Effect::Save]
            }
            Action::Opacity | Action::Field => vec![],
            Action::Close => {
                let mut fx = vec![Effect::HideWindow];
                // Windows suele guardar los íconos nuevos bajo la flechita: se avisa una vez.
                if !std::mem::replace(&mut self.settings.told_tray, true) {
                    fx.push(Effect::Notify {
                        title: "restat sigue abierto".into(),
                        text: "Está junto al reloj: clic para volver, clic derecho para salir.".into(),
                    });
                    fx.push(Effect::Save);
                }
                fx
            }
            Action::Install(p) => vec![Effect::OpenUrl(
                match p {
                    Provider::Codex => "https://learn.chatgpt.com/docs/codex/cli",
                    Provider::Claude => "https://code.claude.com/docs/en/setup",
                }
                .into(),
            )],
        }
    }

    /// Mueve el control de opacidad a la posición `x` de la ventana.
    pub fn drag_opacity(&mut self, x: f32) {
        if let Some(h) = self.hits.iter().find(|h| h.action == Action::Opacity) {
            let t = ((x - h.x - 7.0) / (h.w - 14.0)).clamp(0.0, 1.0);
            self.settings.opacity = 40 + ((t * 12.0).round() * 5.0) as u8;
        }
    }

    pub fn paste(&mut self, s: &str) {
        if self.wants_text() {
            self.field.insert(s.trim());
        }
    }

    pub fn key(&mut self, k: Key, c: Clock) -> Vec<Effect> {
        match k {
            Key::Esc if self.renaming => {
                self.renaming = false;
                vec![]
            }
            Key::Esc if self.screen == Screen::Main => self.act(Action::Show(View::Strip), c),
            Key::Esc => self.act(Action::Back, c),
            Key::Tab { back } => {
                let n = self.hits.len();
                if n > 0 {
                    self.focus = Some(match (self.focus, back) {
                        (None, false) => 0,
                        (None, true) => n - 1,
                        (Some(i), false) => (i + 1) % n,
                        (Some(i), true) => (i + n - 1) % n,
                    });
                }
                vec![]
            }
            Key::Enter => match (self.focus.and_then(|i| self.hits.get(i)).map(|h| h.action), self.screen) {
                (Some(a), _) if a != Action::Field => self.click(a, c),
                (_, Screen::Pick) => self.act(Action::Connect, c),
                (_, Screen::Detail(_)) if self.renaming => self.act(Action::FinishRename, c),
                (_, Screen::Login) if self.wants_text() => self.act(Action::SubmitCode, c),
                _ => vec![],
            },
            _ if self.wants_text() => {
                self.field.key(k);
                vec![]
            }
            _ => vec![],
        }
    }

    /// Acción pedida con el mouse o el teclado sobre un control.
    pub fn click(&mut self, a: Action, c: Clock) -> Vec<Effect> {
        let screen = self.screen;
        let fx = self.act(a, c);
        if screen != self.screen || matches!(a, Action::Show(_) | Action::Expand) {
            (self.focus, self.hover) = (None, None);
        }
        fx
    }

    pub fn hit(&self, x: f32, y: f32) -> Option<usize> {
        self.hits.iter().rposition(|h| x >= h.x && y >= h.y && x < h.x + h.w && y < h.y + h.h)
    }
}

impl LoginState {
    pub fn is_again(&self) -> bool {
        self.again
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quota::Window;

    const C: Clock = Clock { now: 1_798_407_600, ms: 0 };

    fn app(free: &[(f64, f64)]) -> App {
        let mut cached = HashMap::new();
        let mut s = Settings::default();
        for (i, (sf, wf)) in free.iter().enumerate() {
            let dir = PathBuf::from(format!("/nada/{i}"));
            let w = |f: f64, m, span_min| Some(Window { used: 100.0 - f, resets_at: Some(C.now + m * 60), span_min });
            let r = Reading { session: w(*sf, 60 + i as i64, 300), week: w(*wf, 4000, 10_080), read_at: C.now, ..Default::default() };
            cached.insert(dir.clone(), r);
            s.accounts.push(Account { provider: Provider::Codex, dir, name: format!("c{i}"), hidden: false, primary: false });
        }
        let mut a = App::new(s, cached, Path::new("/nada"), C);
        a.has_cli = |_| true;
        a
    }

    #[test]
    fn best_account_is_the_one_with_most_room_in_its_tightest_window() {
        let mut a = app(&[(62.0, 48.0), (91.0, 12.0), (0.0, 90.0)]);
        assert_eq!(a.best(C.now), Some((0, 48.0)));
        assert_eq!(a.next_back(C.now).unwrap().0, 2);
        a.rows[0].problem = Some(Problem::Login);
        assert_eq!(a.best(C.now).unwrap().0, 1);
        a.rows[1].account.hidden = true;
        assert_eq!(a.best(C.now), None);
    }

    #[test]
    fn notifies_once_when_quota_returns() {
        let mut a = app(&[(0.0, 50.0)]);
        let ok = Reading { session: Some(Window { used: 0.0, resets_at: None, span_min: 300 }), ..Default::default() };
        let n = |fx: Vec<Effect>| fx.iter().filter(|e| matches!(e, Effect::Notify { .. })).count();
        assert_eq!(n(a.on_read(Path::new("/nada/0"), Ok(ok.clone()), C)), 1);
        assert_eq!(n(a.on_read(Path::new("/nada/0"), Ok(ok), C)), 0);
    }

    #[test]
    fn a_failed_read_keeps_the_last_numbers() {
        let mut a = app(&[(62.0, 48.0)]);
        a.on_read(Path::new("/nada/0"), Err(Problem::Unreachable), C);
        assert!(a.rows[0].shown().is_some());
        a.on_read(Path::new("/nada/0"), Err(Problem::Login), C);
        assert!(a.rows[0].shown().is_none());
        assert_eq!(a.act(Action::Open(0), C).len(), 1);
        assert_eq!(a.screen, Screen::Login);
    }

    #[test]
    fn new_codex_account_from_start_to_end() {
        let mut a = app(&[]);
        a.act(Action::GoAdd, C);
        "Mi cuenta".chars().for_each(|ch| {
            a.key(Key::Char(ch), C);
        });
        let fx = a.key(Key::Enter, C);
        assert!(matches!(&fx[..], [Effect::StartLogin(x)] if x.name == "Mi cuenta" && x.primary));
        assert_eq!(a.act(Action::OpenBrowser, C), vec![], "sin código todavía no abre nada");
        a.on_login(LoginEvent::Ready { url: "https://u".into(), code: Some("AB-12".into()) }, C);
        assert_eq!(a.act(Action::OpenBrowser, C), vec![Effect::Copy("AB-12".into()), Effect::OpenUrl("https://u".into())]);
        let fx = a.on_login(LoginEvent::Done, C);
        assert!(matches!(&fx[..], [Effect::CancelLogin, Effect::Save, Effect::Read(_)]));
        assert_eq!((a.screen, a.settings.accounts.len()), (Screen::Main, 1));
    }

    #[test]
    fn claude_starts_on_click_and_takes_a_pasted_code() {
        let mut a = app(&[]);
        a.act(Action::GoAdd, C);
        a.act(Action::Pick(Provider::Claude), C);
        assert_eq!(a.act(Action::Connect, C), vec![]);
        assert!(matches!(a.act(Action::CopyLink, C)[..], [Effect::StartLogin(_)]));
        assert_eq!(a.on_login(LoginEvent::Ready { url: "https://u".into(), code: None }, C), vec![Effect::Copy("https://u".into())]);
        a.paste("  abc#def\n");
        assert_eq!(a.key(Key::Enter, C), vec![Effect::Submit("abc#def".into())]);
        a.on_login(LoginEvent::Failed(Problem::Login), C);
        assert!(!a.login.as_ref().unwrap().started);
        assert_eq!(a.act(Action::Back, C), vec![Effect::CancelLogin]);
    }

    #[test]
    fn a_missing_cli_is_said_before_starting_and_can_be_retried() {
        for p in [Provider::Codex, Provider::Claude] {
            let mut a = app(&[]);
            a.has_cli = |_| false;
            a.act(Action::GoAdd, C);
            a.act(Action::Pick(p), C);
            assert_eq!(a.act(Action::Connect, C), vec![]);
            assert_eq!(a.login.as_ref().unwrap().failed, Some(Problem::MissingCli));
            assert!(!a.wants_text());
            assert!(a.act(Action::OpenBrowser, C).iter().any(|e| matches!(e, Effect::StartLogin(_))));
        }
    }

    #[test]
    fn the_mail_survives_a_silent_read_but_not_a_new_login() {
        let mut a = app(&[(50.0, 50.0)]);
        let dir = a.rows[0].account.dir.clone();
        let read = |who: Option<&str>| Ok(Reading { who: who.map(Into::into), read_at: C.now, ..Default::default() });
        a.on_read(&dir, read(Some("ana@x.com")), C);
        a.on_read(&dir, read(None), C);
        assert_eq!(a.rows[0].who(), Some("ana@x.com"));
        a.on_read(&dir, Err(Problem::Login), C);
        assert_eq!(a.rows[0].who(), Some("ana@x.com"), "hace falta para saber con cuál volver a entrar");
        a.act(Action::Relogin(0), C);
        a.on_login(LoginEvent::Done, C);
        assert_eq!(a.rows[0].who(), None);
    }

    #[test]
    fn tells_when_a_quota_came_back_while_closed() {
        let mut a = app(&[(0.0, 50.0), (40.0, 50.0)]);
        // Se reabre dos horas después: la sesión agotada ya se renovó.
        let cached = a.rows.iter().map(|r| (r.account.dir.clone(), r.reading.clone().unwrap())).collect();
        let later = Clock { now: C.now + 7200, ms: 0 };
        a = App::new(a.settings, cached, Path::new("/nada"), later);
        let mut notices = |i: usize| {
            let dir = a.rows[i].account.dir.clone();
            let w = |m: i64| Some(Window { used: 5.0, resets_at: Some(later.now + m * 60), span_min: 300 });
            let fx = a.on_read(&dir, Ok(Reading { session: w(200), week: w(3000), read_at: later.now, ..Default::default() }), later);
            fx.iter().filter(|e| matches!(e, Effect::Notify { .. })).count()
        };
        assert_eq!((notices(0), notices(0), notices(1)), (1, 0, 0), "una sola vez, y solo la que estaba agotada");
    }

    #[test]
    fn close_only_hides_and_explains_it_once() {
        let mut a = app(&[(50.0, 50.0)]);
        assert!(matches!(&a.act(Action::Close, C)[..], [Effect::HideWindow, Effect::Notify { .. }, Effect::Save]));
        assert_eq!(a.act(Action::Close, C), vec![Effect::HideWindow]);
    }

    #[test]
    fn field_edits_by_character() {
        let mut f = Field::default();
        f.set("año");
        f.key(Key::Left);
        f.key(Key::Backspace);
        f.key(Key::Char('n'));
        assert_eq!((f.text.as_str(), f.caret), ("ano", 2));
        f.key(Key::SelectAll);
        f.key(Key::Char('Ñ'));
        assert_eq!((f.text.as_str(), f.caret, f.all), ("Ñ", 1, false));
    }

    #[test]
    fn sweep_lands_on_its_value() {
        let t = Tween { from: 3.0, to: 70.0, start: Some(100) };
        assert_eq!(t.at(100), 3.0);
        assert_eq!(t.at(100 + SWEEP_MS), 70.0);
        assert!((0..=SWEEP_MS).any(|m| t.at(100 + m) > 70.0), "se pasa apenas, como el logo");
    }
}
