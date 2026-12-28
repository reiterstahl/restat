//! Dibuja todas las pantallas a PNG con cuentas inventadas: `cargo run --example capturas -- carpeta [escala] [en]`.
use restat::app::{Action, App, Clock, Screen};
use restat::canvas::Fonts;
use restat::cli::LoginEvent;
use restat::history::{Log, Week};
use restat::lang::Lang;
use restat::profiles::{Account, Settings, View};
use restat::quota::{day_number, Extra, Problem, Provider, Reading, Window};
use restat::themes::{BRAND, THEMES};
use restat::views::{draw, logo};
use restat::wink::Wink;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

fn main() {
    let mut args = std::env::args().skip(1);
    let out = PathBuf::from(args.next().unwrap_or("capturas".into()));
    let scale: f32 = args.next().and_then(|s| s.parse().ok()).unwrap_or(2.0);
    let l = if args.next().as_deref() == Some("en") { Lang::En } else { Lang::Es };
    std::fs::create_dir_all(&out).unwrap();
    let fonts = Fonts::load();
    let c = Clock { now: 1_798_407_600, ms: 10_000 };
    let base = [
        (l.t("Personal", "Personal"), Provider::Codex, "Codex Plus", 62.0, 134, 48.0, 4020),
        (l.t("Cliente", "Client"), Provider::Claude, "Claude Max", 91.0, 262, 12.0, 1335),
        (l.t("Estudio", "Studio"), Provider::Claude, "Claude Pro", 18.0, 41, 72.0, 7620),
        (l.t("Trabajo", "Work"), Provider::Codex, "Codex Pro", 0.0, 65, 31.0, 2880),
        (l.t("Equipo nuevo", "New team"), Provider::Claude, "Claude Max", 77.0, 200, 0.0, 900),
        (l.t("Respaldo", "Backup"), Provider::Codex, "Codex Plus", 100.0, 300, 95.0, 9000),
        (l.t("Pruebas", "Testing"), Provider::Codex, "Codex Plus", 44.0, 90, 60.0, 5000),
        (l.t("Lab", "Lab"), Provider::Claude, "Claude Pro", 5.0, 20, 40.0, 6000),
        (l.t("Otra", "Other"), Provider::Claude, "Claude Pro", 55.0, 120, 50.0, 6000),
    ];
    let who = |i: usize| {
        let es = ["ana@ejemplo.com", "ana@cliente.example · Cliente S. A.", "hola@estudio.example", "ana.trabajo@ejemplo.com"];
        let en = ["ana@example.com", "ana@client.example · Client Inc.", "hello@studio.example", "ana.work@example.com"];
        l.t(es, en)[i % 4].to_string()
    };
    let app = |n: usize| {
        let (mut s, mut q) = (Settings { lang: l, ..Default::default() }, HashMap::new());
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
                r.resets = Some((1, Some(c.now + 2 * 86_400)));
                r.extra_use = Some(Extra::Spent { currency: "USD".into(), used: 4.2, limit: Some(20.0) });
                r.models = vec![("Opus".into(), 64.0)];
            }
            q.insert(dir.clone(), r);
            s.accounts.push(Account { provider: *provider, dir, name: name.to_string(), hidden: false, primary: false });
        }
        let mut a = App::new(s, q, Path::new("/demo"), c);
        a.has_cli = |_| true;
        // Seis semanas de Cliente: una a medio leer y la actual.
        let end = |k: i64| c.now + 1335 * 60 - k * 7 * 86_400;
        let week = |k: i64, used: f64, gap: i64| Week { resets_at: end(k), used, seen: end(k) - gap };
        let weeks = vec![week(5, 64.0, 60), week(4, 81.0, 60), week(3, 55.0, 90_000), week(2, 72.0, 60), week(1, 93.0, 60), week(0, 88.0, 80_220)];
        let spent = [9.0, 17.0, 0.0, 21.0, 24.0, 15.0, 7.0, 4.0, 0.0, 22.0, 19.0, 26.0, 11.0];
        let days = spent.iter().enumerate().map(|(k, v)| (day_number(c.now) - 12 + k as i32, *v)).filter(|d| d.0 != day_number(c.now) - 5).collect();
        a.history.0.push(Log { dir: "/demo/1".into(), who: Some(who(1)), weeks, days, ..Default::default() });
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
    for i in [0, 1] {
        let mut a = app(5);
        a.screen = Screen::History(i);
        save(&format!("historial-{i}"), &a);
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
    // La espera en la última hora y en el último minuto; en Cliente manda la semana.
    for (name, v) in [("diales", View::Dials), ("cinta", View::Strip), ("lista", View::List), ("horizonte", View::Horizon)] {
        for (when, secs) in [("min", 41 * 60), ("seg", 45)] {
            let mut a = view(if v == View::Dials && when == "seg" { 4 } else { 5 }, v);
            for (i, week, secs) in [(3, false, secs), (1, true, 58 * 60)] {
                let q = a.rows[i].reading.as_mut().unwrap();
                let w = if week { &mut q.week } else { &mut q.session };
                *w = w.take().map(|w| Window { used: 100.0, resets_at: Some(c.now + secs), ..w });
            }
            a.settle(c);
            save(&format!("espera-{name}-{when}"), &a);
            if v == View::Dials {
                a.screen = Screen::Detail(3);
                save(&format!("espera-detalle-{when}"), &a);
            }
        }
    }
    save("vacia", &app(0));
    let mut a = app(2);
    a.act(Action::GoAdd, c);
    a.paste(l.t("Mi cuenta nueva", "My new account"));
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
    a.settings.updates = true;
    a.settings.latest = "99.0.0".into();
    save("ajustes-version-nueva", &a);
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
    // El gesto del ícono, cuadro por cuadro: se agota, pausa, vuelve y pausa.
    let t = THEMES[0];
    let (out_, back) = (Wink::new(false, 400, 0.62), Wink::new(true, 4000, 0.44));
    for k in 0..175u64 {
        let ms = k * 40;
        let look = if ms < 4000 { out_.at(ms, 0.44) } else { back.at(ms, 1.0) };
        let mut cv = restat::canvas::Canvas::new(&fonts, 128.0, 128.0, 1.0);
        logo(&mut cv, 0.0, 0.0, 128.0, look.level as f32, &look.skin(&t));
        cv.pix.save_png(out.join(format!("gesto-{k:03}.png"))).unwrap();
    }
    // El ícono del programa sale del mismo dibujo que la ventana.
    for px in [16u32, 20, 24, 32, 48, 64, 256] {
        let mut cv = restat::canvas::Canvas::new(&fonts, px as f32, px as f32, 1.0);
        logo(&mut cv, 0.0, 0.0, px as f32, 0.7, &BRAND);
        cv.pix.save_png(out.join(format!("icono-{px}.png"))).unwrap();
    }
}
