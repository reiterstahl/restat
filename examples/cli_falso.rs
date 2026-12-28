//! Hace de `codex`, de `claude` o de PowerShell en las pruebas, según cómo se llame el ejecutable.
//! Habla el mismo protocolo con cuentas inventadas y nunca sale a la red.
use serde_json::{json, Value};
use std::io::{stdin, stdout, BufRead, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

fn say(v: Value) {
    println!("{v}");
    stdout().flush().unwrap();
}

fn now() -> i64 {
    chrono::Utc::now().timestamp()
}

fn main() {
    let me = std::env::current_exe().unwrap().file_stem().unwrap().to_string_lossy().to_lowercase();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let home = PathBuf::from(std::env::var(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).unwrap());
    if me == "pwsh" {
        // La terminal: deja anotado con qué la abrieron.
        let vars = ["CODEX_HOME", "CLAUDE_CONFIG_DIR", "OPENAI_API_KEY", "RESTAT_CMD", "RESTAT_CLI", "RESTAT_HELLO"];
        let vars: Vec<String> = vars.iter().map(|v| format!("{v}={:?}", std::env::var(v).ok())).collect();
        let text = format!("{}\ncarpeta={}\n{args:?}\n", vars.join("\n"), std::env::current_dir().unwrap().display());
        std::fs::write(home.join("terminal.txt"), text).unwrap();
        return;
    }
    #[cfg(windows)]
    if me == "clic_aviso" {
        // El clic en una notificación, tal como lo informa Windows: Wine no lo transmite.
        use windows_sys::Win32::UI::WindowsAndMessaging::*;
        let class: Vec<u16> = "restat.ventana\0".encode_utf16().collect();
        unsafe { PostMessageW(FindWindowW(class.as_ptr(), std::ptr::null()), WM_APP + 2, 1, (WM_USER + 5) as isize) };
        return;
    }
    let codex = me.contains("codex");
    let dir = std::env::var(if codex { "CODEX_HOME" } else { "CLAUDE_CONFIG_DIR" })
        .map(PathBuf::from)
        .unwrap_or_else(|_| home.join(if codex { ".codex" } else { ".claude" }));
    std::thread::sleep(Duration::from_millis(400));
    match (codex, args.first().map(String::as_str)) {
        (true, Some("app-server")) => run_codex(&dir),
        (false, Some("auth")) if args.get(1).is_some_and(|a| a == "status") => {
            println!("{{\n  \"loggedIn\": true,\n  \"email\": \"ana@cliente.example\",\n  \"orgName\": \"Cliente S. A.\"\n}}")
        }
        (false, Some("auth")) => login_claude(&dir),
        (false, Some("-p")) => usage_claude(&dir),
        _ => std::process::exit(2),
    }
}

fn run_codex(dir: &Path) {
    let file = dir.join("auth.json");
    for line in stdin().lock().lines().map_while(Result::ok) {
        let v: Value = serde_json::from_str(&line).unwrap();
        let id = v["id"].clone();
        match v["method"].as_str().unwrap_or("") {
            "initialize" => say(json!({"id":id,"result":{"userAgent":"falso"}})),
            "account/read" => {
                let a = if file.is_file() { json!({"type":"chatgpt","email":"ana@ejemplo.com","planType":"plus"}) } else { Value::Null };
                say(json!({"id":id,"result":{"account":a}}))
            }
            "account/rateLimits/read" => {
                // El archivo `volvio` simula que la cuota se renovó.
                let work = dir.to_string_lossy().ends_with("trabajo") && !dir.join("volvio").is_file();
                // Y `apurada`, que a este ritmo se corta antes de renovarse.
                let hurry = dir.join("apurada").is_file();
                let (s, w) = if work { (100, 69) } else { (if hurry { 85 } else { 38 }, 52) };
                say(json!({"id":id,"result":{"rateLimits":{"planType":"plus",
                    "primary":{"usedPercent":s,"windowDurationMins":300,"resetsAt":now()+if hurry { 10_800 } else { 3900 }},
                    "secondary":{"usedPercent":w,"windowDurationMins":10080,"resetsAt":now()+241200}},
                    "rateLimitResetCredits":{"availableCount":2,"credits":null}}}));
            }
            "account/login/start" => {
                say(
                    json!({"id":id,"result":{"type":"chatgptDeviceCode","loginId":"1","verificationUrl":"https://auth.openai.com/codex/device","userCode":"QK7M-2XDP1"}}),
                );
                std::thread::sleep(Duration::from_secs(5));
                std::fs::create_dir_all(dir).unwrap();
                std::fs::write(&file, "{}").unwrap();
                say(json!({"method":"account/login/completed","params":{"loginId":"1","success":true,"error":null}}));
            }
            _ => {}
        }
    }
}

fn usage_claude(dir: &Path) {
    let mut line = String::new();
    stdin().lock().read_line(&mut line).unwrap();
    let v: Value = serde_json::from_str(&line).unwrap();
    let at = |m: i64| chrono::DateTime::from_timestamp(now() + m * 60, 0).unwrap().to_rfc3339();
    let r = if dir.join(".credentials.json").is_file() {
        json!({"subscription_type":"max","rate_limits_available":true,"rate_limits":{
            "five_hour":{"utilization":9,"resets_at":at(262)},"seven_day":{"utilization":88,"resets_at":at(1335)},
            "extra_usage":{"is_enabled":true,"monthly_limit":2000,"used_credits":420,"currency":"USD","decimal_places":2}}})
    } else {
        json!({"subscription_type":null,"rate_limits_available":false,"rate_limits":null})
    };
    say(json!({"type":"system","subtype":"ruido"}));
    say(json!({"type":"control_response","response":{"subtype":"success","request_id":v["request_id"],"response":r}}));
    std::thread::sleep(Duration::from_secs(30)); // el real tampoco se va solo
}

fn login_claude(dir: &Path) {
    println!("Opening browser to sign in…");
    println!("If the browser didn't open, visit: https://claude.com/cai/oauth/authorize?code=true&state=falso");
    print!("Paste code here if prompted > ");
    stdout().flush().unwrap();
    let mut code = String::new();
    stdin().lock().read_line(&mut code).unwrap();
    if code.trim() != "abc123#ok" {
        std::process::exit(1);
    }
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(dir.join(".credentials.json"), "{}").unwrap();
}
