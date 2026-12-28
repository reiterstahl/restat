<div align="center">

<img src="docs/es/portada.png" alt="restat: la cuota de Codex y Claude Code, siempre a la vista. A la derecha, la ventana con cuatro cuentas en diales y en cinta." />

<br><br>

![Windows 10 y 11](https://img.shields.io/badge/Windows-10_y_11-6BEBCB?labelColor=0F1F2A)
![Rust](https://img.shields.io/badge/Rust-2021-F5AE8C?labelColor=0F1F2A&logo=rust&logoColor=white)
![Versión 0.3.1](https://img.shields.io/badge/versión-0.3.1-9CBCFF?labelColor=0F1F2A)
![Un solo .exe de 1,5 MB](https://img.shields.io/badge/un_solo_.exe-1,5_MB-DAFF9C?labelColor=0F1F2A)
[![Licencia MIT](https://img.shields.io/badge/licencia-MIT-6BEBCB?labelColor=0F1F2A)](LICENSE)

<br>

**[Descargar restat.exe](https://github.com/reiterstahl/restat/releases/latest/download/restat.exe)**

[English](README.md) · Español

</div>

restat muestra cuánta cuota te queda en Codex y en Claude Code, con todas tus cuentas juntas, en una ventanita que se queda encima de lo demás. Te dice qué cuenta conviene usar ahora y cuándo vuelve la que se agotó.

## Cómo se lee

<img src="docs/es/lectura.png" alt="Un dial con sus partes: el arco de afuera y el número son la sesión de 5 horas; el arco de adentro, la semana; la rayita, el ritmo para llegar a la renovación." />

Cuando una cuenta se agota y falta menos de una hora para que vuelva, el número pasa a ser una cuenta regresiva: minuto a minuto, y segundo a segundo en el último.

El numerito junto al dial es cuántos resets guardados tiene esa cuenta. Se pone amarillo cuando alguno vence en 3 días o menos.

## Vistas

| Lista | Horizonte |
|:---:|:---:|
| <img src="docs/es/lista.png" width="356" alt="Lista: sesión y semana de cinco cuentas en barras" /> | <img src="docs/es/horizonte-7d.png" width="356" alt="Horizonte: cómo se gasta y se renueva cada cuenta en 7 días" /> |
| Sesión y semana, cuenta por cuenta | Hasta cuándo te alcanza cada una, en 5 horas o 7 días |
| **Detalle** | **Historial** |
| <img src="docs/es/detalle-1.png" width="356" alt="Detalle de una cuenta: correo, horas exactas de renovación y uso extra" /> | <img src="docs/es/historial-1.png" width="356" alt="Historial de una cuenta: cuánto de la semana se gastó cada día y cuánto se venció sin usar" /> |
| Con qué correo entraste, horas exactas y uso extra | Cuánto gastás por día y cuánto de cada semana se venció sin usar |

En la portada están las otras dos: **Diales**, con la que abre, y **Cinta**, para cuando querés que casi no ocupe lugar.

## El ícono junto al reloj

<img src="docs/icono.gif" width="96" align="right" alt="El ícono: el arco se vacía, late dos veces y pasa a la siguiente cuenta; después se llena y brilla" />

El ícono es el logo, vivo: el arco muestra el nivel de tu mejor cuenta. Cuando una se agota, el arco se vacía, late dos veces y pasa a la siguiente. Cuando vuelve su cuota, se llena y brilla. Si tenés las animaciones de Windows apagadas, se queda quieto.

<br clear="right">

## Avisos

| Cuándo | Qué te dice |
|---|---|
| Una cuenta agotada vuelve a tener cuota | Cuál, y cuánto tenés libre. Si volvió con restat cerrado, te avisa al abrirlo |
| A este ritmo, una cuenta no llega a su renovación | Cuánto falta para que se corte y con cuál podés seguir. Llega unos 30 minutos antes en la sesión y unas 12 horas antes en la semana, una vez por renovación |
| Hay una versión nueva | Solo si lo encendés |

Cada uno se enciende o se apaga en Ajustes.

## Temas

Hay doce, ocho oscuros y cuatro claros. El logo y el ícono junto al reloj toman los colores del tema.

<img src="docs/es/temas.png" alt="Los doce temas: restat, Reiterstahl, Medianoche, Violeta, Cereza, Bosque, Grafito, Negro, Claro, Papel, Cielo, Rosa" />

## Uso

[Descargá `restat.exe`](https://github.com/reiterstahl/restat/releases/latest/download/restat.exe) y abrilo; no se instala. Las cuentas que ya tengas en la PC aparecen solas. Abre en español si tu Windows está en español, y si no, en inglés; se cambia en Ajustes.

El archivo no está firmado, así que Windows puede advertirte la primera vez: **Más información** → **Ejecutar de todas formas**. Para actualizar, salí de restat y reemplazá el archivo; tus cuentas, ajustes e historial se conservan.

Hace falta el CLI oficial de cada servicio que uses: [Codex](https://learn.chatgpt.com/docs/codex/cli) o [Claude Code](https://code.claude.com/docs/en/setup).

| Para | Hacé esto |
|---|---|
| Mover la ventana | Arrastrala desde cualquier lado |
| Abrir una terminal con la cuenta recomendada | Clic en su nombre, arriba |
| Abrir una terminal con otra cuenta, o ver su historial | Clic en la cuenta |
| Agregar una cuenta | **+** |
| Ver el correo de una cuenta | Pasá el mouse por encima |
| Ver cuándo vence un reset guardado | Pasá el mouse sobre el numerito |
| Renombrar, ocultar o volver a entrar en una cuenta | Clic en la cuenta |
| Actualizar ahora | Clic en el logo, o F5 |
| Cerrar la ventana | **✕**: se esconde y restat sigue junto al reloj |
| Volver a verla | Clic en el ícono junto al reloj |
| Salir de restat | Clic derecho en el ícono junto al reloj |

restat lee la cuota cada 5 minutos, y también apenas pasa cada renovación.

### Agregar una cuenta

<img src="docs/es/codex-codigo.png" width="356" align="right" alt="Ingreso a Codex: el código y el botón Copiar y abrir" />

No hace falta abrir una terminal.

- **Codex:** restat muestra un código, lo copia y abre la página donde se pega.
- **Claude:** se abre el navegador. Si te da un código, lo pegás en la ventana.

Cada cuenta vive en su propia carpeta (`.codex`, `.codex-2`, `.claude`, `.claude-2`…), así que no se pisan entre sí.

<br clear="right">

### La terminal

Abre PowerShell en tu carpeta de usuario con esa cuenta ya elegida: escribís `codex` o `claude` y listo. Solo cambia esa ventana; las demás terminales siguen con tu cuenta principal.

## Privacidad

restat no lee tus credenciales. Le pregunta la cuota a los CLI oficiales, que ya manejan sus propios ingresos. Consultar no gasta cuota.

```mermaid
flowchart LR
  R[restat] <-->|codex app-server| X[CLI de Codex] <--> O[OpenAI]
  R <-->|claude get_usage| C[CLI de Claude Code] <--> A[Anthropic]
```

La única conexión propia de restat es preguntarle a GitHub, una vez por día, cuál es la última versión. Está apagada hasta que la enciendas en Ajustes, y no envía nada tuyo ni de tus cuentas.

En `%LOCALAPPDATA%\restat` quedan los ajustes, la última lectura y el historial, con el correo de cada cuenta. Si la app se cierra por un error, el detalle queda ahí mismo, en `error.log`.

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
| [`src/cli.rs`](src/cli.rs) | Conversa con los CLI: lecturas, ingresos y la terminal |
| [`src/profiles.rs`](src/profiles.rs) | Encuentra las cuentas y guarda los ajustes |
| [`src/history.rs`](src/history.rs) | Arma el historial con las lecturas |
| [`src/app.rs`](src/app.rs) | El estado de la app y qué hace cada acción |
| [`src/views.rs`](src/views.rs) | Dibuja cada pantalla |
| [`src/wink.rs`](src/wink.rs) | El movimiento del ícono junto al reloj |
| [`src/lang.rs`](src/lang.rs) | Español e inglés |
| [`src/themes.rs`](src/themes.rs) | Los doce temas |
| [`src/canvas.rs`](src/canvas.rs) | Formas, arcos y texto |
| [`src/window.rs`](src/window.rs) | Todo lo propio de Windows |
| [`src/net.rs`](src/net.rs) | La consulta de versión nueva |

## Desarrollo

Solo hace falta Docker.

```sh
docker build -t restat-dev dev

# Pruebas
dev/cargo.sh test --lib

# El .exe queda en target/x86_64-pc-windows-gnu/release/
dev/cargo.sh build --release --target x86_64-pc-windows-gnu --bins --examples

# Cada pantalla como imagen
dev/cargo.sh run --release --example capturas -- capturas/es 2 es

# Usar la ventana en Wine: vistas, ingresos, ventana, arranque, vacio, avisos, icono, novedades, regresiva o regreso
dev/prueba-wine.sh ventana target/recorridos/ventana
```

La consulta de Claude usa `get_usage`, que su CLI marca como experimental. Si deja de leer después de una actualización, lo primero que hay que mirar es `parse_claude`, en `src/quota.rs`.

## Identidad

<img src="docs/es/identidad.png" alt="Identidad de restat: el logo, los ocho colores con sus códigos y la letra Asap" />

El logo es una **r** dentro de un medidor de cuota.

Estos son los colores del tema de base. El color siempre dice algo: del verde al lima hay cuota, en amarillo queda poco y en rojo se agotó. Los demás temas cambian los tonos, pero esos tres estados nunca se confunden. Codex lleva un cuadrado y Claude un círculo, para distinguirlos también por la forma.

El tema **Reiterstahl** usa la paleta de [reiterstahl.me](https://reiterstahl.me), con el naranja `#FC6121` de base.

- Logo: [estático](assets/restat-estatico.svg), [animado](assets/restat-animado.svg) e [ícono de Windows](assets/restat.ico)
- Colores: [`src/themes.rs`](src/themes.rs); una prueba exige contraste suficiente en cada tema
- Letra: [Asap](https://github.com/Omnibus-Type/Asap), en cuatro pesos y con cifras del mismo ancho, para que los números no bailen al cambiar

## Licencia y créditos

restat se distribuye con licencia [MIT](LICENSE). La letra Asap, con licencia [OFL](assets/letra/OFL.txt). Las bibliotecas que incluye el .exe están en [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt).

La idea viene de [CodexBar](https://github.com/steipete/CodexBar), de Peter Steinberger. El código y el diseño de restat son propios.

restat no está afiliado a OpenAI ni a Anthropic.
