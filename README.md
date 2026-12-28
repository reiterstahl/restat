<div align="center">

<img src="docs/en/portada.png" alt="restat: your Codex and Claude Code quota, always in sight. On the right, the window with four accounts as dials and as a strip." />

<br><br>

![Windows 10 and 11](https://img.shields.io/badge/Windows-10_and_11-6BEBCB?labelColor=0F1F2A)
![Rust](https://img.shields.io/badge/Rust-2021-F5AE8C?labelColor=0F1F2A&logo=rust&logoColor=white)
![Version 0.3.1](https://img.shields.io/badge/version-0.3.1-9CBCFF?labelColor=0F1F2A)
![A single 1.5 MB .exe](https://img.shields.io/badge/single_.exe-1.5_MB-DAFF9C?labelColor=0F1F2A)
[![MIT license](https://img.shields.io/badge/license-MIT-6BEBCB?labelColor=0F1F2A)](LICENSE)

<br>

**[Download restat.exe](https://github.com/reiterstahl/restat/releases/latest/download/restat.exe)**

English · [Español](README.es.md)

</div>

restat shows how much quota you have left in Codex and Claude Code, with all your accounts together, in a small window that stays on top of everything else. It tells you which account to use now and when the one you used up is coming back.

## How to read it

<img src="docs/en/lectura.png" alt="A dial and its parts: the outer arc and the number are the 5-hour session; the inner arc is the week; the tick is the pace you need to make it to the renewal." />

When an account is used up and has less than an hour to go, the number becomes a countdown: minute by minute, and second by second in the last one.

The small number next to a dial is how many saved resets that account has. It turns yellow when one of them expires within 3 days.

## Views

| List | Horizon |
|:---:|:---:|
| <img src="docs/en/lista.png" width="356" alt="List: session and week for five accounts as bars" /> | <img src="docs/en/horizonte-7d.png" width="356" alt="Horizon: how each account is spent and renewed over 7 days" /> |
| Session and week, account by account | How long each one will last, over 5 hours or 7 days |
| **Detail** | **History** |
| <img src="docs/en/detalle-1.png" width="356" alt="Detail of an account: email, exact renewal times and extra usage" /> | <img src="docs/en/historial-1.png" width="356" alt="History of an account: how much of the week was spent each day, and how much of each week expired unused" /> |
| Which email you signed in with, exact times and extra usage | What you spend per day, and how much of each week expired unused |

The other two are in the picture at the top: **Dials**, the one it opens with, and **Strip**, for when you want it to take up almost no space.

## The icon next to the clock

<img src="docs/icono.gif" width="96" align="right" alt="The icon: the arc empties, beats twice and moves on to the next account; then it fills up and shines" />

The icon is the logo, alive: its arc shows the level of your best account. When an account runs out, the arc empties, beats twice and moves on to the next one. When its quota is back, the arc fills up and shines. If animations are turned off in Windows, it stays still.

<br clear="right">

## Notifications

| When | What it tells you |
|---|---|
| A used-up account has quota again | Which one, and how much is free. If it happened while restat was closed, you'll know when you open it |
| At this pace, an account won't make it to its renewal | How long until it runs out, and which account to switch to. It comes about 30 minutes ahead for the session and 12 hours ahead for the week, once per renewal |
| There's a new version | Only if you turn it on |

Each one can be turned on or off in Settings.

## Themes

There are twelve: eight dark and four light. The logo and the icon next to the clock take on the theme's colors.

<img src="docs/en/temas.png" alt="The twelve themes: restat, Reiterstahl, Midnight, Violet, Cherry, Forest, Graphite, Black, Light, Paper, Sky, Pink" />

## Using it

[Download `restat.exe`](https://github.com/reiterstahl/restat/releases/latest/download/restat.exe) and open it; there's nothing to install. The accounts you already have on the PC show up by themselves. It starts in Spanish if your Windows is in Spanish, and in English otherwise; you can change it in Settings.

The file isn't signed, so Windows may warn you the first time: **More info** → **Run anyway**. To update, quit restat and replace the file; your accounts, settings and history are kept.

You need the official CLI of each service you use: [Codex](https://learn.chatgpt.com/docs/codex/cli) or [Claude Code](https://code.claude.com/docs/en/setup).

| To | Do this |
|---|---|
| Move the window | Drag it from anywhere |
| Open a terminal with the recommended account | Click its name, at the top |
| Open a terminal with another account, or see its history | Click the account |
| Rename, hide or sign in again to an account | Click the account |
| Add an account | **+** |
| See an account's email | Hover over it |
| See when a saved reset expires | Hover over its small number |
| Refresh now | Click the logo, or press F5 |
| Close the window | **✕**: it hides, and restat stays next to the clock |
| Bring it back | Click the icon next to the clock |
| Quit restat | Right-click the icon next to the clock |

restat reads your quota every 5 minutes, and also right after each renewal.

### Adding an account

<img src="docs/en/codex-codigo.png" width="356" align="right" alt="Signing in to Codex: the code and the Copy and open button" />

No terminal needed.

- **Codex:** restat shows a code, copies it and opens the page where you paste it.
- **Claude:** your browser opens. If it gives you a code, paste it in the window.

Each account lives in its own folder (`.codex`, `.codex-2`, `.claude`, `.claude-2`…), so they never overwrite each other.

<br clear="right">

### The terminal

It opens PowerShell in your user folder with that account already chosen: type `codex` or `claude` and you're in. Only that window changes; other terminals keep using your main account.

## Privacy

restat doesn't read your credentials. It asks the official CLIs for your quota, and they already manage their own sign-ins. Checking doesn't use up quota.

```mermaid
flowchart LR
  R[restat] <-->|codex app-server| X[Codex CLI] <--> O[OpenAI]
  R <-->|claude get_usage| C[Claude Code CLI] <--> A[Anthropic]
```

The only connection restat makes by itself is asking GitHub, once a day, which version is the latest. It's off until you turn it on in Settings, and it sends nothing about you or your accounts.

Your settings, the last reading and the history are stored in `%LOCALAPPDATA%\restat`, including each account's email. If the app closes because of an error, the details are there too, in `error.log`.

## Technology

| Part | Built with |
|---|---|
| Language | Rust, 2021 edition |
| Window, tray and notifications | Plain Win32, through [`windows-sys`](https://crates.io/crates/windows-sys). No embedded browser and no .NET |
| Drawing | [`tiny-skia`](https://crates.io/crates/tiny-skia) for shapes and [`ab_glyph`](https://crates.io/crates/ab_glyph) for text |
| Data and dates | [`serde`](https://crates.io/crates/serde), `serde_json` and [`chrono`](https://crates.io/crates/chrono) |
| Build | From Linux, in Docker, with mingw-w64 |
| Tests | Unit tests, plus Wine with fake CLIs to use the window with mouse and keyboard |

### The code

Comments in the code are in Spanish.

| File | What it does |
|---|---|
| [`src/quota.rs`](src/quota.rs) | Understands each service's quota and works out the pace |
| [`src/cli.rs`](src/cli.rs) | Talks to the CLIs: readings, sign-ins and the terminal |
| [`src/profiles.rs`](src/profiles.rs) | Finds the accounts and stores the settings |
| [`src/history.rs`](src/history.rs) | Builds the history from the readings |
| [`src/app.rs`](src/app.rs) | The app's state and what each action does |
| [`src/views.rs`](src/views.rs) | Draws each screen |
| [`src/wink.rs`](src/wink.rs) | The movement of the icon next to the clock |
| [`src/lang.rs`](src/lang.rs) | English and Spanish |
| [`src/themes.rs`](src/themes.rs) | The twelve themes |
| [`src/canvas.rs`](src/canvas.rs) | Shapes, arcs and text |
| [`src/window.rs`](src/window.rs) | Everything specific to Windows |
| [`src/net.rs`](src/net.rs) | The version check |

## Development

All you need is Docker.

```sh
docker build -t restat-dev dev

# Tests
dev/cargo.sh test --lib

# The .exe ends up in target/x86_64-pc-windows-gnu/release/
dev/cargo.sh build --release --target x86_64-pc-windows-gnu --bins --examples

# Every screen as an image
dev/cargo.sh run --release --example capturas -- capturas/en 2 en

# Use the window in Wine: vistas, ingresos, ventana, arranque, vacio, avisos, icono, novedades, regresiva or regreso
dev/prueba-wine.sh ventana target/recorridos/ventana
```

Claude is read through `get_usage`, which its CLI marks as experimental. If it stops working after an update, the first place to look is `parse_claude`, in `src/quota.rs`.

## Identity

<img src="docs/en/identidad.png" alt="restat's identity: the logo, the eight colors with their codes and the Asap typeface" />

The logo is an **r** inside a quota gauge.

These are the colors of the base theme. Color always means something: from green to lime there's quota, yellow is running low and red is used up. The other themes change the hues, but those three states never get mixed up. Codex gets a square and Claude a circle, so you can tell them apart by shape too.

The **Reiterstahl** theme uses the palette of [reiterstahl.me](https://reiterstahl.me), built on the orange `#FC6121`.

- Logo: [static](assets/restat-estatico.svg), [animated](assets/restat-animado.svg) and [Windows icon](assets/restat.ico)
- Colors: [`src/themes.rs`](src/themes.rs); a test requires enough contrast in every theme
- Typeface: [Asap](https://github.com/Omnibus-Type/Asap), in four weights and with figures of equal width, so numbers don't jump around when they change

## License and credits

restat is released under the [MIT](LICENSE) license. The Asap typeface, under the [OFL](assets/letra/OFL.txt). The libraries included in the .exe are listed in [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt).

The idea comes from [CodexBar](https://github.com/steipete/CodexBar), by Peter Steinberger. restat's code and design are its own.

restat is not affiliated with OpenAI or Anthropic.
