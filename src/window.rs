//! Ventana, bandeja y todo lo que es propio de Windows.
use restat::app::{Action, App, Clock, Effect, Key};
use restat::canvas::{Canvas, Fonts};
use restat::cli::{self, Login, LoginEvent};
use restat::history::History;
use restat::lang::Lang;
use restat::profiles::{self, Account, Settings};
use restat::quota::{duration, Problem, Reading};
use restat::say;
use restat::themes::Theme;
use restat::views;
use std::cell::RefCell;
use std::mem::{size_of, zeroed};
use std::path::PathBuf;
use std::ptr::{null, null_mut};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant};
use windows_sys::core::PCWSTR;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::DataExchange::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Memory::*;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::Controls::WM_MOUSELEAVE;
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const WM_WAKE: u32 = WM_APP + 1;
const WM_TRAY: u32 = WM_APP + 2;
const WM_SHOW: u32 = WM_APP + 3;
const TICK: usize = 1;
const FRAME: usize = 2;
/// Cuadros del gesto del ícono: 25 por segundo, para no cargar al Explorador.
const WINK: usize = 3;
/// Despierta justo cuando cambia una cuenta regresiva.
const COUNT: usize = 4;
const POLL: Duration = Duration::from_secs(5 * 60);
const CF_UNICODETEXT: u32 = 13;

const MENU_TOGGLE: usize = 1;
const MENU_REFRESH: usize = 2;
const MENU_QUIT: usize = 3;
const MENU_TERMINAL: usize = 4;
/// Clic en una notificación (NIN_BALLOONUSERCLICK).
const BALLOON_CLICK: u32 = WM_USER + 5;

enum Msg {
    Read(PathBuf, Box<Result<Reading, Problem>>),
    Login(u32, LoginEvent),
    Latest(Option<String>),
}

struct Win {
    hwnd: HWND,
    app: App,
    fonts: Fonts,
    start: Instant,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    login: Option<Login>,
    /// Descarta avisos de un ingreso ya cancelado.
    login_id: u32,
    dir: PathBuf,
    /// Esquina que eligió el usuario; la ventana puede mostrarse corrida para no salirse.
    anchor: (i32, i32),
    size: (i32, i32),
    dpi: u32,
    next_poll: Instant,
    drawn_minute: i64,
    pressed: Option<(i32, i32, Option<usize>)>,
    /// Punto de la ventana que va pegado al cursor mientras se arrastra.
    dragging: Option<(i32, i32)>,
    sliding: bool,
    tracking: bool,
    icon: HICON,
    icon_key: (i32, i32, &'static str),
    animating: bool,
    winking: bool,
    /// Qué abre el clic en la última notificación.
    balloon_url: Option<&'static str>,
    rescaling: bool,
    taskbar_created: u32,
}

thread_local!(static WIN: RefCell<Option<Win>> = const { RefCell::new(None) });

/// Lo que solo puede hacerse con el estado suelto, porque Windows vuelve a llamarnos adentro.
#[derive(Default)]
struct After {
    /// Abrir el menú: desde el ícono de la bandeja o desde la ventana.
    menu: Option<bool>,
    focus: bool,
    quit: bool,
}

fn with(f: impl FnOnce(&mut Win) -> After) {
    let after = WIN.with(|w| match w.try_borrow_mut() {
        Ok(mut w) => w.as_mut().map(|w| (w.hwnd, f(w))),
        Err(_) => None,
    });
    let Some((hwnd, a)) = after else { return };
    unsafe {
        if a.focus {
            SetForegroundWindow(hwnd);
            SetFocus(hwnd);
        }
        if let Some(from_tray) = a.menu {
            menu(hwnd, from_tray);
        }
        if a.quit {
            DestroyWindow(hwnd);
        }
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

fn copy_into(to: &mut [u16], s: &str) {
    let n = to.len() - 1;
    for (d, c) in to.iter_mut().zip(s.encode_utf16().take(n).chain([0])) {
        *d = c;
    }
}

fn system_lang() -> Lang {
    // Los diez bits de abajo son el idioma; 0x0A es español, de cualquier país.
    if unsafe { GetUserDefaultUILanguage() } & 0x3FF == 0x0A {
        Lang::Es
    } else {
        Lang::En
    }
}

/// Sin consola, un fallo se iría en silencio: queda escrito y a la vista.
fn report_panics(dir: PathBuf) {
    std::panic::set_hook(Box::new(move |p| {
        let l = system_lang();
        let at = p.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_default();
        let what = p.payload();
        let what = what.downcast_ref::<String>().map(String::as_str).or(what.downcast_ref::<&str>().copied()).unwrap_or("?");
        let text = say!(l, "restat {} se detuvo en {at}\r\n{what}\r\n", "restat {} stopped at {at}\r\n{what}\r\n", env!("CARGO_PKG_VERSION"));
        let file = dir.join("error.log");
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(&file, &text);
        let text = say!(l, "{text}\r\nEl detalle quedó en {}", "{text}\r\nThe details are in {}", file.display());
        unsafe { MessageBoxW(null_mut(), wide(&text).as_ptr(), wide("restat").as_ptr(), MB_ICONERROR | MB_SETFOREGROUND) };
        std::process::exit(1);
    }));
}

pub fn run() {
    let dir = profiles::data_dir();
    report_panics(dir.clone());
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let class = wide("restat.ventana");
        CreateMutexW(null(), 0, wide("Local\\restat").as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let other = FindWindowW(class.as_ptr(), null());
            if !other.is_null() {
                PostMessageW(other, WM_SHOW, 0, 0);
            }
            return;
        }
        let module = GetModuleHandleW(null());
        let wc = WNDCLASSW {
            lpfnWndProc: Some(proc),
            hInstance: module,
            lpszClassName: class.as_ptr(),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hIcon: LoadIconW(module, 1 as PCWSTR),
            ..zeroed()
        };
        RegisterClassW(&wc);
        let style = WS_EX_LAYERED | WS_EX_TOOLWINDOW;
        let hwnd = CreateWindowExW(style, class.as_ptr(), wide("restat").as_ptr(), WS_POPUP, 0, 0, 10, 10, null_mut(), null_mut(), module, null());
        assert!(!hwnd.is_null(), "Windows no pudo crear la ventana ({})", GetLastError());

        let settings = Settings::load(&dir, system_lang());
        let start = Instant::now();
        let clock = Clock { now: chrono::Utc::now().timestamp(), ms: 0 };
        let mut app = App::new(settings, profiles::load_readings(&dir), &profiles::home(), clock);
        app.history = History::load(&dir);
        let (tx, rx) = channel();
        let mut w = Win {
            hwnd,
            app,
            fonts: Fonts::load(),
            start,
            tx,
            rx,
            login: None,
            login_id: 0,
            dir,
            anchor: (0, 0),
            size: (0, 0),
            dpi: 96,
            next_poll: Instant::now(),
            drawn_minute: 0,
            pressed: None,
            dragging: None,
            sliding: false,
            tracking: false,
            icon: null_mut(),
            icon_key: (-1, -1, ""),
            animating: false,
            winking: false,
            balloon_url: None,
            rescaling: false,
            taskbar_created: RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()),
        };
        w.app.startup = startup_enabled();
        w.app.animate = animations_enabled();
        w.place_first();
        w.poll(false);
        w.apply_top();
        w.paint();
        w.tray(NIM_ADD);
        SetTimer(hwnd, TICK, 5_000, None);
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        WIN.with(|s| *s.borrow_mut() = Some(w));

        let mut m: MSG = zeroed();
        while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        // Al soltar el estado mueren los CLI que hubieran quedado consultando.
        WIN.with(|s| s.borrow_mut().take());
    }
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let at = ((lp & 0xFFFF) as i16 as i32, ((lp >> 16) & 0xFFFF) as i16 as i32);
    match msg {
        WM_WAKE => with(|w| {
            w.receive();
            After::default()
        }),
        WM_TIMER => with(|w| {
            w.tick(wp);
            After::default()
        }),
        // Un clic no le roba el foco a lo que estás haciendo, salvo que haya que escribir.
        WM_MOUSEACTIVATE => {
            let text = WIN.with(|s| s.try_borrow().ok().and_then(|w| w.as_ref().map(|w| w.app.wants_text())));
            return if text == Some(true) { MA_ACTIVATE } else { MA_NOACTIVATE } as LRESULT;
        }
        WM_MOUSEMOVE => with(|w| w.mouse_move(at)),
        WM_MOUSELEAVE => with(|w| {
            w.tracking = false;
            w.app.hover = None;
            w.app.hover_window = false;
            w.paint();
            After::default()
        }),
        WM_LBUTTONDOWN => with(|w| w.mouse_down(at)),
        WM_LBUTTONUP => with(|w| w.mouse_up(at)),
        WM_CAPTURECHANGED => with(|w| {
            w.pressed = None;
            w.sliding = false;
            w.drop_window();
            After::default()
        }),
        WM_RBUTTONUP => with(|_| After { menu: Some(false), ..Default::default() }),
        WM_CHAR => with(|w| match char::from_u32(wp as u32).filter(|c| !c.is_control()) {
            Some(c) => w.key(Key::Char(c)),
            None => After::default(),
        }),
        WM_KEYDOWN => with(|w| w.key_down(wp as u16)),
        WM_KILLFOCUS => with(|w| {
            w.app.focus = None;
            w.paint();
            After::default()
        }),
        WM_DPICHANGED | WM_DISPLAYCHANGE | WM_SETTINGCHANGE => with(|w| {
            w.app.animate = animations_enabled();
            w.paint();
            After::default()
        }),
        WM_POWERBROADCAST => with(|w| {
            // Al despertar la PC la red tarda un poco en volver.
            w.next_poll = w.next_poll.min(Instant::now() + Duration::from_secs(10));
            After::default()
        }),
        WM_SHOW => with(|w| {
            w.show(true);
            After { focus: true, ..Default::default() }
        }),
        WM_TRAY => match lp as u32 {
            WM_LBUTTONUP => with(|w| {
                let show = IsWindowVisible(w.hwnd) == 0;
                w.show(show);
                After { focus: show, ..Default::default() }
            }),
            BALLOON_CLICK => with(|w| match w.balloon_url.take() {
                Some(u) => {
                    open_url(u);
                    After::default()
                }
                None => {
                    w.show(true);
                    After { focus: true, ..Default::default() }
                }
            }),
            WM_RBUTTONUP | WM_CONTEXTMENU => with(|_| After { menu: Some(true), ..Default::default() }),
            _ => {}
        },
        WM_COMMAND => with(|w| match wp & 0xFFFF {
            MENU_TOGGLE => {
                let show = IsWindowVisible(w.hwnd) == 0;
                w.show(show);
                After { focus: show, ..Default::default() }
            }
            MENU_REFRESH => {
                w.poll(true);
                w.paint();
                After::default()
            }
            MENU_TERMINAL => {
                let c = w.clock();
                let fx = w.app.best(c.now).map(|b| w.app.act(Action::Terminal(b.0), c));
                w.finish(fx.unwrap_or_default())
            }
            MENU_QUIT => After { quit: true, ..Default::default() },
            _ => After::default(),
        }),
        // Alt+F4 también esconde.
        WM_CLOSE => with(|w| {
            let c = w.clock();
            let fx = w.app.act(Action::Close, c);
            w.finish(fx)
        }),
        WM_DESTROY => {
            with(|w| {
                w.tray(NIM_DELETE);
                After::default()
            });
            PostQuitMessage(0);
        }
        _ => {
            let again = WIN.with(|s| s.try_borrow().ok().and_then(|w| w.as_ref().map(|w| w.taskbar_created)));
            if again == Some(msg) {
                // El Explorador se reinició: hay que volver a poner el ícono.
                with(|w| {
                    w.tray(NIM_ADD);
                    w.apply_top();
                    After::default()
                });
            }
            return DefWindowProcW(hwnd, msg, wp, lp);
        }
    }
    0
}

/// Salir está solo en el ícono junto al reloj: la ventana se esconde, no se termina.
unsafe fn menu(hwnd: HWND, from_tray: bool) {
    let m = CreatePopupMenu();
    let shown = IsWindowVisible(hwnd) != 0;
    let state = WIN.with(|s| {
        let s = s.try_borrow().ok()?;
        let app = &s.as_ref()?.app;
        let best = app.best(chrono::Utc::now().timestamp()).map(|b| app.rows[b.0].account.name.clone());
        Some((app.lang(), best))
    });
    let (l, best) = state.unwrap_or_default();
    AppendMenuW(m, MF_STRING, MENU_TOGGLE, wide(if shown { l.t("Ocultar", "Hide") } else { l.t("Mostrar", "Show") }).as_ptr());
    AppendMenuW(m, MF_STRING, MENU_REFRESH, wide(l.t("Actualizar ahora", "Refresh now")).as_ptr());
    if let Some(name) = best {
        // En un menú, & marca la tecla de acceso: el nombre va con && para que se vea tal cual.
        let name = name.replace('&', "&&");
        AppendMenuW(m, MF_STRING, MENU_TERMINAL, wide(&say!(l, "Abrir terminal con {name}", "Open terminal with {name}")).as_ptr());
    }
    if from_tray {
        AppendMenuW(m, MF_SEPARATOR, 0, null());
        AppendMenuW(m, MF_STRING, MENU_QUIT, wide(l.t("Salir", "Quit")).as_ptr());
    }
    let mut p: POINT = zeroed();
    GetCursorPos(&mut p);
    // Sin esto el menú no se cierra al tocar afuera.
    SetForegroundWindow(hwnd);
    TrackPopupMenu(m, TPM_RIGHTBUTTON, p.x, p.y, 0, hwnd, null());
    PostMessageW(hwnd, WM_NULL, 0, 0);
    DestroyMenu(m);
}

impl Win {
    fn clock(&self) -> Clock {
        Clock { now: chrono::Utc::now().timestamp(), ms: self.start.elapsed().as_millis() as u64 }
    }

    fn scale(&self) -> f32 {
        self.dpi as f32 / 96.0 * if self.app.settings.large { 1.25 } else { 1.0 }
    }

    // ------------------------------------------------------------ dibujo y lugar

    fn work_area(&self) -> RECT {
        unsafe {
            let at = POINT { x: self.anchor.0 + 40, y: self.anchor.1 + 10 };
            let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..zeroed() };
            GetMonitorInfoW(MonitorFromPoint(at, MONITOR_DEFAULTTONEAREST), &mut i);
            i.rcWork
        }
    }

    fn place_first(&mut self) {
        unsafe {
            let mut r: RECT = zeroed();
            SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut r as *mut _ as _, 0);
            self.anchor = self.app.settings.pos.unwrap_or((r.right - 440, r.top + 40));
            SetWindowPos(self.hwnd, null_mut(), self.anchor.0, self.anchor.1, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
        }
    }

    fn paint(&mut self) {
        let c = self.clock();
        self.app.settle(c);
        self.plan_count(c.now);
        self.drawn_minute = c.now / 60;
        self.dpi = unsafe { GetDpiForWindow(self.hwnd) }.max(96);
        // El dibujo puede cambiar las zonas bajo el mouse: se resuelve y se repinta una vez.
        let (cv, hits) = views::draw(&self.app, &self.fonts, self.scale(), c);
        self.app.hits = hits;
        self.app.focus = self.app.focus.filter(|i| *i < self.app.hits.len());
        self.size = (cv.pix.width() as i32, cv.pix.height() as i32);
        self.present(&cv);
        let wink = self.app.winking(c.ms);
        if wink && !self.winking {
            self.winking = true;
            unsafe { SetTimer(self.hwnd, WINK, 40, None) };
        }
        // Durante el gesto, el ícono lo dibuja su propio reloj.
        if !self.winking {
            self.update_icon(c);
        }
        // Al pasar a otro monitor la escala cambia recién cuando la ventana llegó.
        if unsafe { GetDpiForWindow(self.hwnd) }.max(96) != self.dpi && !std::mem::replace(&mut self.rescaling, true) {
            self.paint();
            self.rescaling = false;
        }
        let run = self.app.animating(c.ms);
        if run != self.animating {
            self.animating = run;
            unsafe {
                if run {
                    SetTimer(self.hwnd, FRAME, 16, None);
                } else {
                    KillTimer(self.hwnd, FRAME);
                }
            }
        }
    }

    fn present(&self, cv: &Canvas) {
        let (w, h) = self.size;
        let to = self.inside();
        unsafe {
            let screen = GetDC(null_mut());
            let mem = CreateCompatibleDC(screen);
            let mut bits = null_mut();
            let bmp = CreateDIBSection(mem, &bitmap_info(w, h), DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            if !bmp.is_null() {
                bgra(cv, bits as *mut u8);
                let old = SelectObject(mem, bmp);
                let blend = BLENDFUNCTION {
                    BlendOp: AC_SRC_OVER as u8,
                    BlendFlags: 0,
                    SourceConstantAlpha: (self.app.opacity() * 255.0).round() as u8,
                    AlphaFormat: AC_SRC_ALPHA as u8,
                };
                let (size, from) = (SIZE { cx: w, cy: h }, POINT { x: 0, y: 0 });
                UpdateLayeredWindow(self.hwnd, screen, &to, &size, mem, &from, 0, &blend, ULW_ALPHA);
                SelectObject(mem, old);
                DeleteObject(bmp);
            }
            DeleteDC(mem);
            ReleaseDC(null_mut(), screen);
        }
    }

    fn apply_top(&self) {
        let after = if self.app.settings.on_top { HWND_TOPMOST } else { HWND_NOTOPMOST };
        unsafe { SetWindowPos(self.hwnd, after, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE) };
    }

    fn show(&mut self, show: bool) {
        unsafe { ShowWindow(self.hwnd, if show { SW_SHOWNOACTIVATE } else { SW_HIDE }) };
        if show {
            self.apply_top();
        }
        // Al volver no tiene que seguir encendido el botón que la escondió.
        (self.app.hover, self.app.hover_window, self.tracking) = (None, false, false);
        self.paint();
    }

    /// Termina el arrastre y recuerda el lugar, siempre dentro de la pantalla.
    fn drop_window(&mut self) -> bool {
        if self.dragging.take().is_none() {
            return false;
        }
        let to = self.inside();
        self.anchor = (to.x, to.y);
        self.app.settings.pos = Some(self.anchor);
        self.app.settings.save(&self.dir);
        self.paint();
        true
    }

    /// Dónde se muestra: el lugar elegido, corrido lo justo para no salirse.
    fn inside(&self) -> POINT {
        if self.dragging.is_some() {
            return POINT { x: self.anchor.0, y: self.anchor.1 };
        }
        let (area, (w, h)) = (self.work_area(), self.size);
        POINT { x: self.anchor.0.min(area.right - w).max(area.left), y: self.anchor.1.min(area.bottom - h).max(area.top) }
    }

    // ------------------------------------------------------------ bandeja

    /// El ícono de la bandeja es el logo con el nivel de tu mejor cuenta.
    fn update_icon(&mut self, c: Clock) {
        let look = self.app.icon(c);
        let theme = Theme::find(&self.app.settings.theme);
        // Fuera del gesto alcanza con el nivel; adentro cada cuadro es distinto.
        let frame = if self.app.winking(c.ms) { c.ms as i32 } else { -1 };
        let key = ((look.level * 100.0).round() as i32, frame, theme.id);
        if key == self.icon_key {
            return;
        }
        let new = !self.icon.is_null();
        self.icon_key = key;
        unsafe {
            let px = GetSystemMetricsForDpi(SM_CXSMICON, self.dpi).max(16);
            let mut cv = Canvas::new(&self.fonts, px as f32, px as f32, 1.0);
            views::logo(&mut cv, 0.0, 0.0, px as f32, look.level as f32, &look.skin(theme));
            let mut bits = null_mut();
            let color = CreateDIBSection(null_mut(), &bitmap_info(px, px), DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            if color.is_null() {
                return;
            }
            bgra(&cv, bits as *mut u8);
            let mask = CreateBitmap(px, px, 1, 1, null());
            let icon = CreateIconIndirect(&ICONINFO { fIcon: 1, xHotspot: 0, yHotspot: 0, hbmMask: mask, hbmColor: color });
            DeleteObject(color);
            DeleteObject(mask);
            let old = std::mem::replace(&mut self.icon, icon);
            if new {
                let mut d = self.tray_data();
                (d.uFlags, d.hIcon) = (NIF_ICON, icon);
                Shell_NotifyIconW(NIM_MODIFY, &d);
                DestroyIcon(old);
            }
        }
    }

    fn tray_data(&self) -> NOTIFYICONDATAW {
        unsafe { NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: self.hwnd, uID: 1, ..zeroed() } }
    }

    fn tray(&self, what: NOTIFY_ICON_MESSAGE) {
        let mut d = self.tray_data();
        d.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        d.uCallbackMessage = WM_TRAY;
        d.hIcon = self.icon;
        let now = chrono::Utc::now().timestamp();
        let l = self.app.lang();
        let tip = match (self.app.best(now), self.app.next_back(now)) {
            (Some((i, free)), _) => say!(l, "restat: usá {} ({free:.0} % libre)", "restat: use {} ({free:.0}% left)", self.app.rows[i].account.name),
            (None, Some((i, m))) => say!(l, "restat: {} vuelve en {}", "restat: {} is back in {}", self.app.rows[i].account.name, duration(m)),
            _ => "restat".into(),
        };
        copy_into(&mut d.szTip, &tip);
        unsafe { Shell_NotifyIconW(what, &d) };
    }

    fn notify(&self, title: &str, text: &str) {
        let mut d = self.tray_data();
        d.uFlags = NIF_INFO;
        d.dwInfoFlags = NIIF_USER | NIIF_LARGE_ICON | NIIF_NOSOUND;
        d.hBalloonIcon = unsafe { LoadIconW(GetModuleHandleW(null()), 1 as PCWSTR) };
        copy_into(&mut d.szInfoTitle, title);
        copy_into(&mut d.szInfo, text);
        unsafe { Shell_NotifyIconW(NIM_MODIFY, &d) };
    }

    // ------------------------------------------------------------ tiempo y lecturas

    fn tick(&mut self, id: usize) {
        if id == FRAME || id == COUNT {
            self.paint();
            return;
        }
        if id == WINK {
            let c = self.clock();
            if !self.app.winking(c.ms) {
                self.winking = false;
                unsafe { KillTimer(self.hwnd, WINK) };
            }
            self.update_icon(c);
            return;
        }
        let now = chrono::Utc::now().timestamp();
        if self.app.update_due(now) {
            let fx = self.app.check_update(now);
            self.run(fx);
        }
        if Instant::now() >= self.next_poll {
            self.poll(false);
            self.paint();
        } else if self.drawn_minute != chrono::Utc::now().timestamp() / 60 {
            self.paint();
            self.tray(NIM_MODIFY);
        }
    }

    /// Se rearma en cada dibujo, un poco después del cambio de segundo. Escondida no hace falta.
    fn plan_count(&self, now: i64) {
        let next = self.app.next_change(now).filter(|_| unsafe { IsWindowVisible(self.hwnd) } != 0);
        match next {
            Some(s) => {
                let ms = (now + s) * 1000 - chrono::Utc::now().timestamp_millis() + 30;
                unsafe { SetTimer(self.hwnd, COUNT, ms.max(30) as u32, None) };
            }
            None => unsafe {
                KillTimer(self.hwnd, COUNT);
            },
        }
    }

    fn poll(&mut self, manual: bool) {
        let c = self.clock();
        let fx = self.app.refresh(manual, c);
        self.run(fx);
        self.plan_next();
    }

    /// Cada cinco minutos, o apenas pase la próxima renovación.
    fn plan_next(&mut self) {
        let now = chrono::Utc::now().timestamp();
        let reset = self.app.visible().filter_map(|(_, r)| r.shown()?.next_reset(now)).min();
        let soon = reset.map(|r| Duration::from_secs((r - now + 15) as u64)).unwrap_or(POLL);
        self.next_poll = Instant::now() + soon.min(POLL);
    }

    fn receive(&mut self) {
        while let Ok(m) = self.rx.try_recv() {
            let c = self.clock();
            let fx = match m {
                Msg::Read(dir, r) => self.app.on_read(&dir, *r, c),
                Msg::Login(id, e) if id == self.login_id => self.app.on_login(e, c),
                Msg::Login(..) => vec![],
                Msg::Latest(tag) => self.app.on_latest(tag.as_deref(), c.now),
            };
            self.run(fx);
            self.plan_next();
        }
        self.paint();
        self.tray(NIM_MODIFY);
    }

    fn run(&mut self, fx: Vec<Effect>) {
        for e in fx {
            match e {
                Effect::Read(a) => self.read(a),
                Effect::StartLogin(a) => {
                    self.login_id += 1;
                    let (id, tx, hwnd) = (self.login_id, self.tx.clone(), self.hwnd as usize);
                    self.login = Some(Login::start(a, move |e| {
                        let _ = tx.send(Msg::Login(id, e));
                        unsafe { PostMessageW(hwnd as HWND, WM_WAKE, 0, 0) };
                    }));
                }
                Effect::CancelLogin => {
                    self.login = None;
                    self.login_id += 1;
                }
                Effect::Submit(code) => {
                    if let Some(l) = &self.login {
                        l.submit(&code);
                    }
                }
                Effect::Copy(s) => set_clipboard(self.hwnd, &s),
                Effect::OpenUrl(u) => open_url(&u),
                Effect::Notify { title, text, url } => {
                    self.balloon_url = url;
                    self.notify(&title, &text);
                }
                Effect::Terminal(a, hello) => cli::terminal(&a, &hello),
                Effect::CheckUpdate => {
                    let (tx, hwnd) = (self.tx.clone(), self.hwnd as usize);
                    std::thread::spawn(move || {
                        let _ = tx.send(Msg::Latest(crate::net::latest_release()));
                        unsafe { PostMessageW(hwnd as HWND, WM_WAKE, 0, 0) };
                    });
                }
                Effect::Startup(on) => set_startup(on),
                Effect::Window => {
                    self.apply_top();
                    self.tray(NIM_MODIFY);
                }
                Effect::HideWindow => self.show(false),
                Effect::Save => {
                    self.app.settings.save(&self.dir);
                    let all: Vec<_> = self.app.rows.iter().filter_map(|r| Some((r.account.dir.clone(), r.reading.clone()?))).collect();
                    profiles::save_readings(&self.dir, &all);
                    self.app.history.save(&self.dir);
                }
            }
        }
    }

    fn read(&self, a: Account) {
        let (tx, hwnd) = (self.tx.clone(), self.hwnd as usize);
        std::thread::spawn(move || {
            let r = cli::read(&a);
            let _ = tx.send(Msg::Read(a.dir, Box::new(r)));
            unsafe { PostMessageW(hwnd as HWND, WM_WAKE, 0, 0) };
        });
    }

    // ------------------------------------------------------------ mouse y teclado

    fn logical(&self, p: (i32, i32)) -> (f32, f32) {
        (p.0 as f32 / self.scale(), p.1 as f32 / self.scale())
    }

    fn mouse_move(&mut self, p: (i32, i32)) -> After {
        if !self.tracking {
            self.tracking = true;
            let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: self.hwnd, dwHoverTime: 0 };
            unsafe { TrackMouseEvent(&mut t) };
        }
        if let Some((gx, gy)) = self.dragging {
            unsafe {
                let mut c: POINT = zeroed();
                GetCursorPos(&mut c);
                self.anchor = (c.x - gx, c.y - gy);
                SetWindowPos(self.hwnd, null_mut(), self.anchor.0, self.anchor.1, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
            }
            return After::default();
        }
        let (x, y) = self.logical(p);
        if self.sliding {
            self.app.drag_opacity(x);
            self.paint();
            return After::default();
        }
        if let Some((px, py, _)) = self.pressed {
            let slack = unsafe { GetSystemMetrics(SM_CXDRAG) }.max(4);
            if (p.0 - px).abs() > slack || (p.1 - py).abs() > slack {
                // Se arrastra desde cualquier lado, también desde un botón.
                self.pressed = None;
                self.app.hover = None;
                self.dragging = Some((px, py));
                self.paint();
            }
            return After::default();
        }
        let hover = self.app.hit(x, y);
        if hover != self.app.hover || !self.app.hover_window {
            self.app.hover = hover;
            self.app.hover_window = true;
            self.paint();
        }
        After::default()
    }

    fn mouse_down(&mut self, p: (i32, i32)) -> After {
        let (x, y) = self.logical(p);
        let hit = self.app.hit(x, y);
        self.app.focus = None;
        unsafe { SetCapture(self.hwnd) };
        if hit.is_some_and(|i| self.app.hits[i].action == Action::Opacity) {
            self.sliding = true;
            self.app.drag_opacity(x);
            self.paint();
        } else {
            self.pressed = Some((p.0, p.1, hit));
        }
        After { focus: self.app.wants_text(), ..Default::default() }
    }

    fn mouse_up(&mut self, p: (i32, i32)) -> After {
        let (pressed, sliding) = (self.pressed.take(), std::mem::take(&mut self.sliding));
        unsafe { ReleaseCapture() };
        if self.drop_window() {
            return After::default();
        }
        if sliding {
            self.app.settings.save(&self.dir);
            return After::default();
        }
        let (x, y) = self.logical(p);
        let hit = self.app.hit(x, y);
        let Some(i) = hit.filter(|_| pressed.is_some_and(|d| d.2 == hit)) else { return After::default() };
        let (c, a) = (self.clock(), self.app.hits[i].action);
        let fx = self.app.click(a, c);
        self.finish(fx)
    }

    fn finish(&mut self, fx: Vec<Effect>) -> After {
        self.run(fx);
        self.paint();
        After { focus: self.app.wants_text(), ..Default::default() }
    }

    fn key(&mut self, k: Key) -> After {
        let c = self.clock();
        let fx = self.app.key(k, c);
        self.finish(fx)
    }

    fn key_down(&mut self, vk: u16) -> After {
        let down = |k: u16| unsafe { GetKeyState(k as i32) } < 0;
        let k = match vk {
            VK_V if down(VK_CONTROL) => {
                if let Some(s) = get_clipboard(self.hwnd) {
                    self.app.paste(&s);
                    self.paint();
                }
                return After::default();
            }
            VK_A if down(VK_CONTROL) => Key::SelectAll,
            VK_F5 => {
                self.poll(true);
                self.paint();
                return After::default();
            }
            VK_BACK => Key::Backspace,
            VK_DELETE => Key::Delete,
            VK_LEFT => Key::Left,
            VK_RIGHT => Key::Right,
            VK_HOME => Key::Home,
            VK_END => Key::End,
            VK_RETURN => Key::Enter,
            VK_ESCAPE => Key::Esc,
            VK_TAB => Key::Tab { back: down(VK_SHIFT) },
            VK_SPACE if !self.app.wants_text() => Key::Enter,
            _ => return After::default(),
        };
        self.key(k)
    }
}

// ---------------------------------------------------------------- ayudas de Win32

fn bitmap_info(w: i32, h: i32) -> BITMAPINFO {
    unsafe {
        let mut b: BITMAPINFO = zeroed();
        // Alto negativo: la primera fila es la de arriba.
        b.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..zeroed() };
        b
    }
}

/// tiny-skia guarda RGBA premultiplicado; Windows quiere BGRA premultiplicado.
unsafe fn bgra(cv: &Canvas, to: *mut u8) {
    let from = cv.pix.data();
    let to = std::slice::from_raw_parts_mut(to, from.len());
    for (d, s) in to.as_chunks_mut::<4>().0.iter_mut().zip(from.as_chunks::<4>().0) {
        *d = [s[2], s[1], s[0], s[3]];
    }
}

fn open_url(u: &str) {
    if u.starts_with("https://") {
        unsafe { ShellExecuteW(null_mut(), wide("open").as_ptr(), wide(u).as_ptr(), null(), null(), SW_SHOWNORMAL) };
    }
}

fn set_clipboard(hwnd: HWND, s: &str) {
    let text = wide(s);
    unsafe {
        if OpenClipboard(hwnd) == 0 {
            return;
        }
        EmptyClipboard();
        let h = GlobalAlloc(GMEM_MOVEABLE, text.len() * 2);
        let p = if h.is_null() { null_mut() } else { GlobalLock(h) as *mut u16 };
        if !p.is_null() {
            std::ptr::copy_nonoverlapping(text.as_ptr(), p, text.len());
            GlobalUnlock(h);
            // Desde acá la memoria es del portapapeles.
            SetClipboardData(CF_UNICODETEXT, h as _);
        }
        CloseClipboard();
    }
}

fn get_clipboard(hwnd: HWND) -> Option<String> {
    unsafe {
        if OpenClipboard(hwnd) == 0 {
            return None;
        }
        let h = GetClipboardData(CF_UNICODETEXT);
        let p = if h.is_null() { null() } else { GlobalLock(h as _) as *const u16 };
        let mut out = None;
        if !p.is_null() {
            let max = GlobalSize(h as _) / 2;
            let n = (0..max).take_while(|i| *p.add(*i) != 0).count();
            out = Some(String::from_utf16_lossy(std::slice::from_raw_parts(p, n)));
            GlobalUnlock(h as _);
        }
        CloseClipboard();
        out
    }
}

fn animations_enabled() -> bool {
    let mut on: BOOL = 1;
    unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, &mut on as *mut _ as _, 0) };
    on != 0
}

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

fn startup_enabled() -> bool {
    unsafe {
        RegGetValueW(HKEY_CURRENT_USER, wide(RUN_KEY).as_ptr(), wide("restat").as_ptr(), RRF_RT_REG_SZ, null_mut(), null_mut(), null_mut()) == ERROR_SUCCESS
    }
}

fn set_startup(on: bool) {
    let (key, name) = (wide(RUN_KEY), wide("restat"));
    unsafe {
        if on {
            let Ok(exe) = std::env::current_exe() else { return };
            let v = wide(&format!("\"{}\"", exe.display()));
            RegSetKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr(), REG_SZ, v.as_ptr() as _, (v.len() * 2) as u32);
        } else {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr());
        }
    }
}
