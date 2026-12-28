//! Conversación con los CLI oficiales por entrada y salida, sin terminal.
//!
//! restat no lee credenciales ni pide la cuota por internet: le pregunta a `codex` y a `claude`,
//! que ya administran sus propios ingresos.
use crate::profiles::{env_var, home, Account};
use crate::quota::{parse_claude, parse_codex, who_claude, Problem, Provider, Reading};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

const READ_TIMEOUT: Duration = Duration::from_secs(45);
const LOGIN_TIMEOUT: Duration = Duration::from_secs(15 * 60);

/// Cómo se llama el CLI en una terminal.
pub fn name(p: Provider) -> &'static str {
    match p {
        Provider::Codex => "codex",
        Provider::Claude => "claude",
    }
}

/// Busca el CLI en el PATH y en las carpetas donde lo dejan sus instaladores.
pub fn find(p: Provider) -> Option<PathBuf> {
    let name = name(p);
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH").map(|v| std::env::split_paths(&v).collect()).unwrap_or_default();
    dirs.push(home().join(".local").join("bin"));
    if cfg!(windows) {
        let under = |var: &str, tail: &str| std::env::var_os(var).map(|v| PathBuf::from(v).join(tail));
        dirs.extend(under("APPDATA", "npm"));
        dirs.extend(under("LOCALAPPDATA", r"Programs\OpenAI\Codex\bin"));
        dirs.extend(under("LOCALAPPDATA", r"Microsoft\WinGet\Links"));
        dirs.extend(under("LOCALAPPDATA", "pnpm"));
        dirs.extend(under("LOCALAPPDATA", r"Volta\bin"));
        dirs.extend(under("USERPROFILE", r".bun\bin"));
        dirs.extend(under("USERPROFILE", r"scoop\shims"));
    }
    let ends: &[&str] = if cfg!(windows) { &[".exe", ".cmd"] } else { &[""] };
    dirs.iter().filter(|d| d.is_absolute()).flat_map(|d| ends.iter().map(move |e| d.join(format!("{name}{e}")))).find(|f| f.is_file())
}

fn command(a: &Account) -> Result<Command, Problem> {
    let mut c = Command::new(find(a.provider).ok_or(Problem::MissingCli)?);
    c.current_dir(std::env::temp_dir()).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    choose(&mut c, a);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    Ok(c)
}

/// Deja el entorno listo para que el CLI use esa cuenta.
fn choose(c: &mut Command, a: &Account) {
    if !a.primary {
        c.env(env_var(a.provider), &a.dir);
    }
    // Una clave de API en el entorno taparía la suscripción de la cuenta.
    for v in ["ANTHROPIC_API_KEY", "ANTHROPIC_AUTH_TOKEN", "CLAUDE_CODE_OAUTH_TOKEN", "OPENAI_API_KEY", "CODEX_API_KEY", "CLAUDECODE"] {
        c.env_remove(v);
    }
}

/// Siempre el mismo texto: los datos viajan en el entorno, así ningún nombre de cuenta se interpreta.
/// El alias esquiva el `.ps1` de npm, que PowerShell bloquea en un Windows sin configurar.
pub const TERMINAL: &str = "if ($env:RESTAT_CLI) { Set-Alias $env:RESTAT_CMD $env:RESTAT_CLI }; Write-Host $env:RESTAT_HELLO";

/// Abre una terminal que ya usa esa cuenta, en la carpeta del usuario.
#[cfg(windows)]
pub fn terminal(a: &Account, hello: &str) {
    use std::os::windows::process::CommandExt;
    // PowerShell 7 si está; si no, el que trae Windows.
    for shell in ["pwsh.exe", "powershell.exe"] {
        let mut c = Command::new(shell);
        c.args(["-NoLogo", "-NoExit", "-Command", TERMINAL]).current_dir(home());
        choose(&mut c, a);
        c.env("RESTAT_HELLO", hello).env("RESTAT_CMD", name(a.provider));
        match find(a.provider) {
            Some(f) => c.env("RESTAT_CLI", f),
            None => c.env_remove("RESTAT_CLI"),
        };
        c.creation_flags(0x0000_0010); // CREATE_NEW_CONSOLE
        if c.spawn().is_ok() {
            return;
        }
    }
}

/// Proceso hijo que muere, con todos sus descendientes, cuando se suelta.
struct Proc {
    child: Child,
    lines: Receiver<String>,
    #[cfg(windows)]
    job: windows_sys::Win32::Foundation::HANDLE,
}

// El identificador del trabajo solo se usa para cerrarlo.
unsafe impl Send for Proc {}

impl Proc {
    fn spawn(mut cmd: Command) -> Result<Proc, Problem> {
        let mut child = cmd.spawn().map_err(|_| Problem::MissingCli)?;
        #[cfg(windows)]
        let job = unsafe {
            use std::os::windows::io::AsRawHandle;
            use windows_sys::Win32::System::JobObjects::*;
            // `codex.cmd` lanza node: matar solo al hijo dejaría al nieto vivo.
            let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            let size = std::mem::size_of_val(&info) as u32;
            SetInformationJobObject(job, JobObjectExtendedLimitInformation, &info as *const _ as _, size);
            AssignProcessToJobObject(job, child.as_raw_handle() as _);
            job
        };
        let out = child.stdout.take().ok_or(Problem::Unreachable)?;
        let (tx, lines) = channel();
        std::thread::spawn(move || {
            let mut out = BufReader::new(out);
            let mut raw = Vec::new();
            while matches!(out.read_until(b'\n', &mut raw), Ok(n) if n > 0) {
                if tx.send(String::from_utf8_lossy(&raw).into_owned()).is_err() {
                    break;
                }
                raw.clear();
            }
        });
        Ok(Proc {
            child,
            lines,
            #[cfg(windows)]
            job,
        })
    }

    fn say(&mut self, v: &Value) {
        if let Some(i) = self.child.stdin.as_mut() {
            let _ = writeln!(i, "{v}").and_then(|_| i.flush());
        }
    }

    /// Todo lo que escriba hasta terminar.
    fn all(&self, limit: Duration) -> Option<String> {
        let (end, mut out) = (Instant::now() + limit, String::new());
        loop {
            match self.lines.recv_timeout(end.checked_duration_since(Instant::now())?) {
                Ok(l) => out.push_str(&l),
                Err(RecvTimeoutError::Disconnected) => return Some(out),
                Err(RecvTimeoutError::Timeout) => return None,
            }
        }
    }

    /// Lee mensajes JSON hasta que `f` devuelva algo o se acabe el tiempo.
    fn until<T>(&mut self, limit: Duration, mut f: impl FnMut(&mut Self, Value) -> Option<T>) -> Option<T> {
        let end = Instant::now() + limit;
        loop {
            let line = self.lines.recv_timeout(end.checked_duration_since(Instant::now())?).ok()?;
            if let Ok(v) = serde_json::from_str::<Value>(line.trim()) {
                if let Some(r) = f(self, v) {
                    return Some(r);
                }
            }
        }
    }
}

impl Drop for Proc {
    fn drop(&mut self) {
        let _ = self.child.kill();
        #[cfg(windows)]
        unsafe {
            windows_sys::Win32::Foundation::CloseHandle(self.job);
        }
        let _ = self.child.wait();
    }
}

// ---------------------------------------------------------------- lectura de cuota

/// Hasta tres consultas a la vez: cada una arranca un CLI completo.
static SLOTS: (Mutex<u8>, Condvar) = (Mutex::new(3), Condvar::new());

struct Slot;

impl Slot {
    fn take() -> Slot {
        let mut n = SLOTS.0.lock().unwrap_or_else(|e| e.into_inner());
        while *n == 0 {
            n = SLOTS.1.wait(n).unwrap_or_else(|e| e.into_inner());
        }
        *n -= 1;
        Slot
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        *SLOTS.0.lock().unwrap_or_else(|e| e.into_inner()) += 1;
        SLOTS.1.notify_one();
    }
}

pub fn read(a: &Account) -> Result<Reading, Problem> {
    let _slot = Slot::take();
    match a.provider {
        Provider::Claude => read_claude(a),
        Provider::Codex => read_codex(a),
    }
}

fn read_claude(a: &Account) -> Result<Reading, Problem> {
    let mut c = command(a)?;
    c.args(["-p", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose"]);
    c.args(["--no-session-persistence", "--safe-mode"]);
    let mut p = Proc::spawn(c)?;
    let who = ask_who(a);
    // `skip_behaviors` evita que recorra las conversaciones locales: solo queremos los límites.
    p.say(&json!({"type":"control_request","request_id":"cuota","request":{"subtype":"get_usage","skip_behaviors":true}}));
    let start = Instant::now();
    let answer = p.until(READ_TIMEOUT, |_, v| (v["type"] == "control_response").then(|| v["response"].clone()));
    match answer {
        Some(r) if r["subtype"] == "success" => {
            let mut reading = parse_claude(&r["response"], chrono::Utc::now().timestamp())?;
            reading.who = who.and_then(|p| p.all(Duration::from_secs(10))).and_then(|s| who_claude(&serde_json::from_str(&s).ok()?));
            Ok(reading)
        }
        Some(_) => Err(Problem::OldCli),
        // Si se cerró enseguida sin contestar, no reconoció las opciones.
        None if start.elapsed() < READ_TIMEOUT => Err(Problem::OldCli),
        None => Err(Problem::Unreachable),
    }
}

/// Pregunta de quién es la cuenta, en paralelo con la cuota. Si falla, solo falta el correo.
fn ask_who(a: &Account) -> Option<Proc> {
    let mut c = command(a).ok()?;
    c.args(["auth", "status", "--json"]);
    Proc::spawn(c).ok()
}

fn codex_server(a: &Account) -> Result<Proc, Problem> {
    let mut c = command(a)?;
    c.arg("app-server");
    let mut p = Proc::spawn(c)?;
    let info = json!({"name":"restat","title":"restat","version":env!("CARGO_PKG_VERSION")});
    p.say(&json!({"id":1,"method":"initialize","params":{"clientInfo":info}}));
    let start = Instant::now();
    match p.until(READ_TIMEOUT, |_, v| (v["id"] == 1).then(|| v["error"].is_null())) {
        Some(true) => {}
        None if start.elapsed() >= READ_TIMEOUT => return Err(Problem::Unreachable),
        _ => return Err(Problem::OldCli),
    }
    p.say(&json!({"method":"initialized"}));
    Ok(p)
}

fn read_codex(a: &Account) -> Result<Reading, Problem> {
    let mut p = codex_server(a)?;
    p.say(&json!({"id":2,"method":"account/read","params":{"refreshToken":false}}));
    let account = p.until(READ_TIMEOUT, |_, v| (v["id"] == 2).then(|| v["result"]["account"].clone())).ok_or(Problem::Unreachable)?;
    if account.is_null() {
        return Err(Problem::Login);
    }
    p.say(&json!({"id":3,"method":"account/rateLimits/read"}));
    let v = p.until(READ_TIMEOUT, |_, v| (v["id"] == 3).then_some(v)).ok_or(Problem::Unreachable)?;
    if let Some(m) = v["error"]["message"].as_str() {
        return Err(codex_problem(m));
    }
    let mut reading = parse_codex(&v["result"], chrono::Utc::now().timestamp())?;
    reading.who = account["email"].as_str().filter(|m| !m.is_empty()).map(Into::into);
    Ok(reading)
}

fn codex_problem(message: &str) -> Problem {
    let m = message.to_lowercase();
    let login = ["authentication required", "401", "unauthorized", "log in", "sign in", "refresh token"];
    if login.iter().any(|w| m.contains(w)) {
        Problem::Login
    } else {
        Problem::Unreachable
    }
}

// ---------------------------------------------------------------- ingreso

#[derive(Clone, Debug, PartialEq)]
pub enum LoginEvent {
    /// Enlace para entrar y, en Codex, el código que hay que pegar en la página.
    Ready {
        url: String,
        code: Option<String>,
    },
    Done,
    Failed(Problem),
}

/// Un ingreso en marcha. Al soltarlo se cancela.
pub struct Login {
    stdin: Arc<Mutex<Option<ChildStdin>>>,
    stop: Arc<Mutex<bool>>,
}

impl Login {
    pub fn start(a: Account, tell: impl Fn(LoginEvent) + Send + 'static) -> Login {
        let (stdin, stop) = (Arc::new(Mutex::new(None)), Arc::new(Mutex::new(false)));
        let (i, s) = (stdin.clone(), stop.clone());
        std::thread::spawn(move || {
            let _ = std::fs::create_dir_all(&a.dir);
            let end = match a.provider {
                Provider::Codex => login_codex(&a, &s, &tell),
                Provider::Claude => login_claude(&a, &s, &i, &tell),
            };
            if !*s.lock().unwrap_or_else(|e| e.into_inner()) {
                tell(end.map_or_else(LoginEvent::Failed, |_| LoginEvent::Done));
            }
        });
        Login { stdin, stop }
    }

    /// Entrega a Claude el código que mostró la página.
    pub fn submit(&self, code: &str) {
        if let Some(i) = self.stdin.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            let _ = writeln!(i, "{}", code.trim()).and_then(|_| i.flush());
        }
    }
}

impl Drop for Login {
    fn drop(&mut self) {
        *self.stop.lock().unwrap_or_else(|e| e.into_inner()) = true;
    }
}

fn stopped(stop: &Mutex<bool>) -> bool {
    *stop.lock().unwrap_or_else(|e| e.into_inner())
}

/// Siguiente línea; se despierta seguido para notar si cancelaron. `None` = terminó.
fn next_line(p: &Proc, stop: &Mutex<bool>, end: Instant) -> Option<String> {
    loop {
        match p.lines.recv_timeout(Duration::from_millis(200)) {
            Ok(l) => return Some(l),
            Err(RecvTimeoutError::Disconnected) => return None,
            Err(RecvTimeoutError::Timeout) if stopped(stop) || Instant::now() > end => return None,
            Err(RecvTimeoutError::Timeout) => {}
        }
    }
}

fn login_codex(a: &Account, stop: &Mutex<bool>, tell: &dyn Fn(LoginEvent)) -> Result<(), Problem> {
    let mut p = codex_server(a)?;
    p.say(&json!({"id":2,"method":"account/login/start","params":{"type":"chatgptDeviceCode"}}));
    let end = Instant::now() + LOGIN_TIMEOUT;
    while let Some(line) = next_line(&p, stop, end) {
        let Ok(v) = serde_json::from_str::<Value>(line.trim()) else { continue };
        if v["id"] == 2 && !v["error"].is_null() {
            // Hay cuentas con el ingreso por código apagado: queda el del navegador.
            p.say(&json!({"id":3,"method":"account/login/start","params":{"type":"chatgpt"}}));
        } else if v["id"] == 2 || v["id"] == 3 {
            let r = &v["result"];
            let url = r["verificationUrl"].as_str().or(r["authUrl"].as_str()).ok_or(Problem::Unreachable)?;
            tell(LoginEvent::Ready { url: url.into(), code: r["userCode"].as_str().map(Into::into) });
        } else if v["method"] == "account/login/completed" {
            return if v["params"]["success"] == true { Ok(()) } else { Err(Problem::Login) };
        }
    }
    Err(Problem::Unreachable)
}

fn login_claude(a: &Account, stop: &Mutex<bool>, stdin: &Mutex<Option<ChildStdin>>, tell: &dyn Fn(LoginEvent)) -> Result<(), Problem> {
    let mut c = command(a)?;
    c.args(["auth", "login"]);
    let mut p = Proc::spawn(c)?;
    *stdin.lock().unwrap_or_else(|e| e.into_inner()) = p.child.stdin.take();
    let end = Instant::now() + LOGIN_TIMEOUT;
    while let Some(line) = next_line(&p, stop, end) {
        if let Some(url) = line.split_whitespace().find(|w| w.starts_with("https://")) {
            tell(LoginEvent::Ready { url: url.into(), code: None });
        }
    }
    if stopped(stop) || Instant::now() > end {
        return Err(Problem::Unreachable);
    }
    // Cerró la salida: esperar el resultado, sin quedarse colgado si no termina.
    for _ in 0..50 {
        if let Ok(Some(status)) = p.child.try_wait() {
            return if status.success() { Ok(()) } else { Err(Problem::Login) };
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Err(Problem::Unreachable)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codex_errors() {
        assert_eq!(codex_problem("codex account authentication required to read rate limits"), Problem::Login);
        assert_eq!(codex_problem("error sending request for url"), Problem::Unreachable);
    }
}
