<div align="center">

<img src="docs/portada.png" alt="restat: la cuota de Codex y Claude Code, siempre a la vista. A la derecha, la ventana con cuatro cuentas en diales y en cinta." />

<br><br>

![Windows 10 y 11](https://img.shields.io/badge/Windows-10_y_11-6BEBCB?labelColor=0F1F2A)
![Rust](https://img.shields.io/badge/Rust-2021-F5AE8C?labelColor=0F1F2A&logo=rust&logoColor=white)
![Versión 0.2.1](https://img.shields.io/badge/versión-0.2.1-9CBCFF?labelColor=0F1F2A)
![Un solo .exe de 1,4 MB](https://img.shields.io/badge/un_solo_.exe-1,4_MB-DAFF9C?labelColor=0F1F2A)
[![Licencia MIT](https://img.shields.io/badge/licencia-MIT-6BEBCB?labelColor=0F1F2A)](LICENSE)

<br>

**[Descargar restat.exe](https://github.com/reiterstahl/restat/releases/latest/download/restat.exe)**

</div>

restat muestra cuánta cuota te queda en Codex y en Claude Code, con todas tus cuentas juntas, en una ventanita que se queda encima de lo demás. Te dice qué cuenta conviene usar ahora y cuándo vuelve la que se agotó.

## Cómo se lee

<img src="docs/lectura.png" alt="Un dial con sus partes: el arco de afuera y el número son la sesión de 5 horas; el arco de adentro, la semana; la rayita, el ritmo para llegar a la renovación." />

## Vistas

| Lista | Horizonte |
|:---:|:---:|
| <img src="docs/lista.png" width="356" alt="Lista: sesión y semana de cinco cuentas en barras" /> | <img src="docs/horizonte-7d.png" width="356" alt="Horizonte: cómo se gasta y se renueva cada cuenta en 7 días" /> |
| Sesión y semana, cuenta por cuenta | Hasta cuándo te alcanza cada una, en 5 horas o 7 días |
| **Detalle** | **Ajustes** |
| <img src="docs/detalle-1.png" width="356" alt="Detalle de una cuenta: correo, horas exactas de renovación y uso extra" /> | <img src="docs/ajustes.png" width="356" alt="Ajustes: temas, porcentaje, tamaño, siempre encima, abrir con Windows, avisos y opacidad" /> |
| Con qué correo entraste, horas exactas y uso extra | Tema, tamaño, opacidad y avisos |

En la portada están las otras dos: **Diales**, con la que abre, y **Cinta**, para cuando querés que casi no ocupe lugar.

## Avisos

Cuando una cuenta agotada vuelve a tener cuota, Windows te muestra una notificación. Si volvió mientras restat estaba cerrado, te avisa al abrirlo. Se apaga en Ajustes.

## Temas

Hay doce, ocho oscuros y cuatro claros. El logo y el ícono junto al reloj toman los colores del tema.

<img src="docs/temas.png" alt="Los doce temas: restat, Reiterstahl, Medianoche, Violeta, Cereza, Bosque, Grafito, Negro, Claro, Papel, Cielo, Rosa" />

## Uso

[Descargá `restat.exe`](https://github.com/reiterstahl/restat/releases/latest/download/restat.exe) y abrilo; no se instala. Las cuentas que ya tengas en la PC aparecen solas.

El archivo no está firmado, así que Windows puede advertirte la primera vez: **Más información** → **Ejecutar de todas formas**. Para actualizar, salí de restat y reemplazá el archivo; tus cuentas y ajustes se conservan.

Hace falta el CLI oficial de cada servicio que uses: [Codex](https://learn.chatgpt.com/docs/codex/cli) o [Claude Code](https://code.claude.com/docs/en/setup).

| Para | Hacé esto |
|---|---|
| Mover la ventana | Arrastrala desde cualquier lado |
| Agregar una cuenta | **+** |
| Ver el correo de una cuenta | Pasá el mouse por encima, o clic para ver el detalle |
| Renombrar, ocultar o volver a entrar en una cuenta | Clic en la cuenta |
| Actualizar ahora | Clic en el logo, o F5 |
| Cerrar la ventana | **✕**: se esconde y restat sigue junto al reloj |
| Volver a verla | Clic en el ícono junto al reloj |
| Salir de restat | Clic derecho en el ícono junto al reloj |

### Agregar una cuenta

<img src="docs/codex-codigo.png" width="356" align="right" alt="Ingreso a Codex: el código y el botón Copiar y abrir" />

No hace falta abrir una terminal.

- **Codex:** restat muestra un código, lo copia y abre la página donde se pega.
- **Claude:** se abre el navegador. Si te da un código, lo pegás en la ventana.

Cada cuenta vive en su propia carpeta (`.codex`, `.codex-2`, `.claude`, `.claude-2`…), así que no se pisan entre sí.

<br clear="right">

## Privacidad

restat no lee tus credenciales ni se conecta a internet por su cuenta. Le pregunta la cuota a los CLI oficiales, que ya manejan sus propios ingresos. Consultar no gasta cuota.

```mermaid
flowchart LR
  R[restat] <-->|codex app-server| X[CLI de Codex] <--> O[OpenAI]
  R <-->|claude get_usage| C[CLI de Claude Code] <--> A[Anthropic]
```

En `%LOCALAPPDATA%\restat` quedan los ajustes y la última lectura, que incluye el correo de cada cuenta. Si la app se cierra por un error, el detalle queda ahí mismo, en `error.log`.

## Tecnologías

| Parte | Con qué |
|---|---|
| Lenguaje | Rust, edición 2021 |
| Ventana, bandeja y avisos | Win32 directo, con [`windows-sys`](https://crates.io/crates/windows-sys). Sin navegador embebido ni .NET |
| Dibujo | [`tiny-skia`](https://crates.io/crates/tiny-skia) para las formas y [`ab_glyph`](https://crates.io/crates/ab_glyph) para el texto |
| Datos y fechas | [`serde`](https://crates.io/crates/serde), `serde_json` y [`chrono`](https://crates.io/crates/chrono) |
| Compilación | Desde Linux, en Docker, con mingw-w64 |
| Pruebas | Pruebas unitarias, y Wine con CLI falsos para usar la ventana con mouse y teclado |

### El código

| Archivo | Qué hace |
|---|---|
| [`src/quota.rs`](src/quota.rs) | Interpreta la cuota de cada servicio y calcula el ritmo |
| [`src/cli.rs`](src/cli.rs) | Conversa con los CLI: lecturas e ingresos |
| [`src/profiles.rs`](src/profiles.rs) | Encuentra las cuentas y guarda los ajustes |
| [`src/app.rs`](src/app.rs) | El estado de la app y qué hace cada acción |
| [`src/views.rs`](src/views.rs) | Dibuja cada pantalla |
| [`src/themes.rs`](src/themes.rs) | Los doce temas |
| [`src/canvas.rs`](src/canvas.rs) | Formas, arcos y texto |
| [`src/window.rs`](src/window.rs) | Todo lo propio de Windows |

## Desarrollo

Solo hace falta Docker.

```sh
docker build -t restat-dev dev

# Pruebas
dev/cargo.sh test --lib

# El .exe queda en target/x86_64-pc-windows-gnu/release/
dev/cargo.sh build --release --target x86_64-pc-windows-gnu --bins --examples

# Cada pantalla como imagen, en capturas/
dev/cargo.sh run --release --example capturas

# Usar la ventana en Wine: vistas, ingresos, ventana, arranque, vacio o avisos
dev/prueba-wine.sh ventana target/recorridos/ventana
```

La consulta de Claude usa `get_usage`, que su CLI marca como experimental. Si deja de leer después de una actualización, lo primero que hay que mirar es `parse_claude`, en `src/quota.rs`.

## Identidad

<img src="docs/identidad.png" alt="Identidad de restat: el logo, los ocho colores con sus códigos y la letra Asap" />

El logo es una **r** dentro de un medidor de cuota. En la app está vivo: el arco muestra el nivel de tu mejor cuenta, también en el ícono junto al reloj.

Estos son los colores del tema de base. El color siempre dice algo: del verde al lima hay cuota, en amarillo queda poco y en rojo se agotó. Los demás temas cambian los tonos, pero esos tres estados nunca se confunden. Codex lleva un cuadrado y Claude un círculo, para distinguirlos también por la forma.

El tema **Reiterstahl** usa la paleta de [reiterstahl.me](https://reiterstahl.me), con el naranja `#FC6121` de base.

- Logo: [estático](assets/restat-estatico.svg), [animado](assets/restat-animado.svg) e [ícono de Windows](assets/restat.ico)
- Colores: [`src/themes.rs`](src/themes.rs); una prueba exige contraste suficiente en cada tema
- Letra: [Asap](https://github.com/Omnibus-Type/Asap), en cuatro pesos y con cifras del mismo ancho, para que los números no bailen al cambiar

## Licencia y créditos

restat se distribuye con licencia [MIT](LICENSE). La letra Asap, con licencia [OFL](assets/letra/OFL.txt). Las bibliotecas que incluye el .exe están en [LICENCIAS-DE-TERCEROS.txt](LICENCIAS-DE-TERCEROS.txt).

La idea viene de [CodexBar](https://github.com/steipete/CodexBar), de Peter Steinberger. El código y el diseño de restat son propios.

restat no está afiliado a OpenAI ni a Anthropic.
