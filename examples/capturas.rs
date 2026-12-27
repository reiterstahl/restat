//! Dibuja todas las pantallas a PNG con cuentas inventadas: `cargo run --example capturas -- carpeta [escala]`.
use restat::app::{Action, App, Clock, Screen};
use restat::canvas::Fonts;
use restat::cli::LoginEvent;
use restat::profiles::{Account, Settings, View};
use restat::quota::{Problem, Provider, Reading, Window};
use restat::themes::{BRAND, THEMES};
use restat::views::{draw, logo};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

fn main() {
    let mut args = std::env::args().skip(1);
    let out = PathBuf::from(args.next().unwrap_or("capturas".into()));
    let scale: f32 = args.next().and_then(|s| s.parse().ok()).unwrap_or(2.0);
    std::fs::create_dir_all(&out).unwrap();
    let fonts = Fonts::load();
    let c = Clock { now: 1_798_407_600, ms: 10_000 };
    let base = [
        ("Personal", Provider::Codex, "Codex Plus", 62.0, 134, 48.0, 4020),
        ("Cliente", Provider::Claude, "Claude Max", 91.0, 262, 12.0, 1335),
        ("Estudio", Provider::Claude, "Claude Pro", 18.0, 41, 72.0, 7620),
        ("Trabajo", Provider::Codex, "Codex Pro", 0.0, 65, 31.0, 2880),
        ("Equipo nuevo", Provider::Claude, "Claude Max", 77.0, 200, 0.0, 900),
        ("Respaldo", Provider::Codex, "Codex Plus", 100.0, 300, 95.0, 9000),
        ("Pruebas", Provider::Codex, "Codex Plus", 44.0, 90, 60.0, 5000),
        ("Lab", Provider::Claude, "Claude Pro", 5.0, 20, 40.0, 6000),
        ("Otra", Provider::Claude, "Claude Pro", 55.0, 120, 50.0, 6000),
    ];
    let who = |i: usize| ["ana@ejemplo.com", "ana@cliente.example · Cliente S. A.", "hola@estudio.example", "ana.trabajo@ejemplo.com"][i % 4].to_string();
    let app = |n: usize| {
        let (mut s, mut q) = (Settings::default(), HashMap::new());
        for (i, (name, provider, plan, sf, sm, wf, wm)) in base.iter().take(n).enumerate() {
            let dir = PathBuf::from(format!("/demo/{i}"));
            let w = |f: f64, m: i64, span_min| Some(Window { used: 100.0 - f, resets_at: Some(c.now + m * 60), span_min });
            let mut r = Reading {
                session: w(*sf, *sm, 300),
                week: w(*wf, *wm, 10_080),
                plan: Some(plan.to_string()),
                who: Some(who(i)),
                read_at: c.now - 120,
                ..Default::default()
            };
            if i == 0 {
                r.resets = Some((2, Some(c.now + 7 * 86_400)));
            }
            if i == 1 {
                r.extra = Some("US$ 4,20 de US$ 20 en uso extra".into());
                r.models = vec![("Opus".into(), 64.0)];
            }
            q.insert(dir.clone(), r);
            s.accounts.push(Account { provider: *provider, dir, name: name.to_string(), hidden: false, primary: false });
        }
        let mut a = App::new(s, q, Path::new("/demo"), c);
        a.has_cli = |_| true;
        a
    };
    let save = |name: &str, a: &App| {
        let (cv, hits) = draw(a, &fonts, scale, c);
        cv.pix.save_png(out.join(format!("{name}.png"))).unwrap();
        println!("{name}: {} × {}, {} zonas", cv.pix.width() as f32 / scale, cv.pix.height() as f32 / scale, hits.len());
    };
    let view = |n, v| {
        let mut a = app(n);
        a.settings.view = v;
        a
    };
    for n in [1, 2, 4, 5, 6, 9] {
        save(&format!("cinta-{n}"), &view(n, View::Strip));
        save(&format!("diales-{n}"), &view(n, View::Dials));
    }
    save("lista", &view(5, View::List));
    save("horizonte-5h", &view(5, View::Horizon));
    let mut a = view(5, View::Horizon);
    a.settings.week_range = true;
    save("horizonte-7d", &a);
    for i in [0, 1, 3, 4] {
        let mut a = app(5);
        a.screen = Screen::Detail(i);
        save(&format!("detalle-{i}"), &a);
    }
    let mut a = app(5);
    a.screen = Screen::Detail(1);
    a.act(Action::StartRename, c);
    save("renombrar", &a);
    for v in [View::Dials, View::List, View::Horizon, View::Strip] {
        let mut a = view(5, v);
        a.rows[1].problem = Some(Problem::Login);
        a.rows[2].problem = Some(Problem::Unreachable);
        let mut blank = |i: usize, p| {
            a.rows[i].reading = None;
            a.rows[i].problem = Some(p);
        };
        blank(3, Problem::MissingCli);
        blank(4, Problem::OldCli);
        save(&format!("problemas-{v:?}").to_lowercase(), &a);
    }
    save("vacia", &app(0));
    let mut a = app(2);
    a.act(Action::GoAdd, c);
    a.paste("Mi cuenta nueva");
    save("agregar", &a);
    a.act(Action::Connect, c);
    save("codex-pidiendo", &a);
    a.on_login(LoginEvent::Ready { url: "https://x".into(), code: Some("QK7M-2XDP1".into()) }, c);
    save("codex-codigo", &a);
    a.on_login(LoginEvent::Failed(Problem::MissingCli), c);
    save("codex-falta", &a);
    a.act(Action::Relogin(1), c);
    save("claude", &a);
    a.act(Action::OpenBrowser, c);
    a.paste("abcdefghijklmnopqrstuvwxyz0123456789#XYZ");
    save("claude-codigo", &a);
    a.on_login(LoginEvent::Failed(Problem::Login), c);
    save("claude-fallo", &a);
    let mut a = app(5);
    a.rows[4].account.hidden = true;
    a.screen = Screen::Settings;
    a.settings.opacity = 75;
    save("ajustes", &a);
    let mut a = app(5);
    a.settings.theme = "claro".into();
    save("claro-diales", &a);
    a.settings.view = View::Horizon;
    save("claro-horizonte", &a);
    a.settings.view = View::Dials;
    a.settings.theme = "restat".into();
    a.settings.show_used = true;
    save("usado", &a);
    for t in &THEMES {
        let mut a = app(5);
        a.settings.theme = t.id.into();
        save(&format!("tema-{}", t.id), &a);
        a.screen = Screen::Settings;
        save(&format!("tema-{}-ajustes", t.id), &a);
        a.screen = Screen::Detail(1);
        save(&format!("tema-{}-detalle", t.id), &a);
    }
    // El ícono del programa sale del mismo dibujo que la ventana.
    for px in [16u32, 20, 24, 32, 48, 64, 256] {
        let mut cv = restat::canvas::Canvas::new(&fonts, px as f32, px as f32, 1.0);
        logo(&mut cv, 0.0, 0.0, px as f32, 0.7, &BRAND);
        cv.pix.save_png(out.join(format!("icono-{px}.png"))).unwrap();
    }
}
