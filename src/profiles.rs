//! Perfiles de los CLI y preferencias de restat.
//!
//! De los perfiles solo se mira si existe el archivo de credenciales; nunca se abre.
use crate::lang::Lang;
use crate::quota::{Provider, Reading};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Account {
    pub provider: Provider,
    pub dir: PathBuf,
    pub name: String,
    #[serde(default)]
    pub hidden: bool,
    /// El perfil que el CLI usa solo, sin variable de entorno.
    #[serde(default)]
    pub primary: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum View {
    Strip,
    Dials,
    List,
    Horizon,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub accounts: Vec<Account>,
    pub view: View,
    pub theme: String,
    /// Solo para leer los ajustes de la 0.1.0, que tenía dos temas.
    #[serde(skip_serializing)]
    pub light: bool,
    pub show_used: bool,
    pub large: bool,
    pub on_top: bool,
    pub notify: bool,
    /// Avisar antes de que se corte una cuota.
    pub warn: bool,
    /// Preguntarle a GitHub si hay una versión nueva.
    pub updates: bool,
    pub checked_at: i64,
    /// Última versión publicada que se conoce, y la última que ya se avisó.
    pub latest: String,
    pub told_version: String,
    pub lang: Lang,
    pub week_range: bool,
    pub opacity: u8,
    pub pos: Option<(i32, i32)>,
    /// Ya se explicó que cerrar solo esconde la ventana.
    pub told_tray: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            accounts: vec![],
            view: View::Dials,
            theme: "restat".into(),
            light: false,
            show_used: false,
            large: false,
            on_top: true,
            notify: true,
            warn: true,
            updates: false,
            checked_at: 0,
            latest: String::new(),
            told_version: String::new(),
            // Así quedan los ajustes de antes de la 0.3.0, cuando solo había español.
            lang: Lang::Es,
            week_range: false,
            opacity: 100,
            pos: None,
            told_tray: false,
        }
    }
}

pub fn home() -> PathBuf {
    let var = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    std::env::var_os(var).map(PathBuf::from).unwrap_or_default()
}

pub fn data_dir() -> PathBuf {
    let base = if cfg!(windows) { std::env::var_os("LOCALAPPDATA").map(PathBuf::from) } else { None };
    base.unwrap_or_else(|| home().join(".local/share")).join("restat")
}

pub(crate) fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Option<T> {
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

/// Escribe a un costado y renombra, para no dejar nunca un archivo a medias.
pub(crate) fn write_json<T: Serialize>(path: &Path, value: &T) {
    let Ok(text) = serde_json::to_vec_pretty(value) else { return };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let side = path.with_extension("tmp");
    if std::fs::write(&side, text).is_ok() {
        let _ = std::fs::rename(&side, path);
    }
}

impl Settings {
    /// `system` es el idioma de Windows: vale hasta que haya ajustes guardados.
    pub fn load(dir: &Path, system: Lang) -> Settings {
        let mut s: Settings = read_json(&dir.join("ajustes.json")).unwrap_or(Settings { lang: system, ..Settings::default() });
        s.opacity = s.opacity.clamp(40, 100);
        if std::mem::take(&mut s.light) {
            s.theme = "claro".into();
        }
        s
    }

    pub fn save(&self, dir: &Path) {
        write_json(&dir.join("ajustes.json"), self);
    }
}

pub fn load_readings(dir: &Path) -> HashMap<PathBuf, Reading> {
    read_json::<Vec<(PathBuf, Reading)>>(&dir.join("lecturas.json")).unwrap_or_default().into_iter().collect()
}

pub fn save_readings(dir: &Path, all: &[(PathBuf, Reading)]) {
    write_json(&dir.join("lecturas.json"), &all);
}

fn parts(p: Provider) -> (&'static str, &'static str, &'static str) {
    match p {
        Provider::Codex => (".codex", "auth.json", "CODEX_HOME"),
        Provider::Claude => (".claude", ".credentials.json", "CLAUDE_CONFIG_DIR"),
    }
}

pub fn env_var(p: Provider) -> &'static str {
    parts(p).2
}

fn primary_dir(p: Provider, home: &Path) -> PathBuf {
    std::env::var_os(parts(p).2).filter(|v| !v.is_empty()).map(PathBuf::from).unwrap_or_else(|| home.join(parts(p).0))
}

fn same(a: &Path, b: &Path) -> bool {
    if cfg!(windows) {
        a.to_string_lossy().eq_ignore_ascii_case(&b.to_string_lossy())
    } else {
        a == b
    }
}

/// Suma a las cuentas conocidas las que aparezcan en disco, sin cambiar el orden.
pub fn discover(known: &mut Vec<Account>, home: &Path) -> bool {
    let before = known.len();
    for p in [Provider::Codex, Provider::Claude] {
        let (prefix, credentials, _) = parts(p);
        let first = primary_dir(p, home);
        let mut found = vec![];
        if first.join(credentials).is_file() {
            found.push((first.clone(), p.label().to_string(), true));
        }
        let mut more: Vec<PathBuf> = std::fs::read_dir(home)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|d| d.file_name().is_some_and(|n| n.to_string_lossy().starts_with(&format!("{prefix}-"))))
            .filter(|d| d.join(credentials).is_file() && !same(d, &first))
            .collect();
        more.sort();
        for d in more {
            let tail = d.file_name().unwrap_or_default().to_string_lossy()[prefix.len() + 1..].trim().to_string();
            found.push((d, default_name(p, &tail), false));
        }
        for (dir, name, primary) in found {
            if !known.iter().any(|a| same(&a.dir, &dir)) {
                known.push(Account { provider: p, dir, name, hidden: false, primary });
            }
        }
    }
    known.len() != before
}

fn default_name(p: Provider, tail: &str) -> String {
    let mut c = tail.chars();
    match c.next() {
        None => p.label().to_string(),
        Some(f) if f.is_numeric() => format!("{} {tail}", p.label()),
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
    }
}

/// Primer perfil sin credenciales: el principal si está libre; si no, `-2`, `-3`…
pub fn next_free(p: Provider, home: &Path, known: &[Account]) -> Account {
    let (prefix, credentials, _) = parts(p);
    let taken = |d: &Path| d.join(credentials).is_file() || known.iter().any(|a| same(&a.dir, d));
    let first = primary_dir(p, home);
    if !taken(&first) {
        return Account { provider: p, dir: first, name: p.label().into(), hidden: false, primary: true };
    }
    let n = (2..).find(|n| !taken(&home.join(format!("{prefix}-{n}")))).unwrap_or(2);
    let dir = home.join(format!("{prefix}-{n}"));
    Account { provider: p, dir, name: default_name(p, &n.to_string()), hidden: false, primary: false }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_profiles_keeps_order_and_picks_the_next_free_one() {
        let home = std::env::temp_dir().join(format!("restat-perfiles-{}", std::process::id()));
        let touch = |p: &str| {
            let f = home.join(p);
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            std::fs::write(f, "{}").unwrap();
        };
        touch(".codex/auth.json");
        touch(".codex-trabajo/auth.json");
        touch(".claude-2/.credentials.json");
        touch(".claude-vacio/otra.json");
        let mut a = vec![];
        assert!(discover(&mut a, &home));
        let names: Vec<_> = a.iter().map(|x| x.name.as_str()).collect();
        assert_eq!(names, ["Codex", "Trabajo", "Claude 2"]);
        a[1].name = "Oficina".into();
        a.swap(0, 1);
        assert!(!discover(&mut a, &home));
        assert_eq!(a[0].name, "Oficina");
        assert_eq!(next_free(Provider::Codex, &home, &a).dir, home.join(".codex-2"));
        let c = next_free(Provider::Claude, &home, &a);
        assert!(c.primary && c.dir == home.join(".claude"));

        let s = Settings { accounts: a, opacity: 70, ..Default::default() };
        s.save(&home);
        assert_eq!(Settings::load(&home, Lang::En), s);
        std::fs::write(home.join("ajustes.json"), "{roto").unwrap();
        assert_eq!(Settings::load(&home, Lang::En), Settings { lang: Lang::En, ..Default::default() });
        std::fs::remove_dir_all(&home).unwrap();
    }

    #[test]
    fn settings_from_0_1_0_keep_accounts_and_the_light_theme() {
        let dir = std::env::temp_dir().join(format!("restat-ajustes-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let old = r#"{"accounts":[{"provider":"codex","dir":"/a","name":"Mía"}],"view":"list","light":true,"opacity":75}"#;
        std::fs::write(dir.join("ajustes.json"), old).unwrap();
        let s = Settings::load(&dir, Lang::En);
        assert_eq!((s.lang, s.updates), (Lang::Es, false), "quien ya la usaba en español la sigue viendo en español");
        assert_eq!((s.theme.as_str(), s.accounts[0].name.as_str(), s.view, s.opacity), ("claro", "Mía", View::List, 75));
        s.save(&dir);
        assert_eq!(Settings::load(&dir, Lang::En), s);
        // Una lectura guardada por la 0.1.0 no trae el correo.
        let q = r#"[["/a",{"session":null,"week":null,"plan":null,"resets":null,"extra":"US$ 4 en uso extra","read_at":5}]]"#;
        std::fs::write(dir.join("lecturas.json"), q).unwrap();
        assert_eq!(load_readings(&dir)[Path::new("/a")].read_at, 5);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
