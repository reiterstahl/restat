#!/bin/bash
# Dentro del contenedor: prepara un Windows de mentira y usa la ventana con mouse y teclado.
# Con `vacio`, un Windows en español; los demás, en inglés.
[ $1 = vacio ] && export LANG=es_CR.UTF-8 || export LANG=C.UTF-8
export HOME=/tmp/h WINEPREFIX=/tmp/h/wine WINEDEBUG=-all DISPLAY=:9 USER=ana
mkdir -p $HOME
Xvfb :9 -screen 0 1100x700x24 >/dev/null 2>&1 & sleep 1
[ -d $WINEPREFIX/drive_c ] || wineboot -i >/dev/null 2>&1
wineserver -w
R=/src/target/x86_64-pc-windows-gnu/release
H=$(ls -d $WINEPREFIX/drive_c/users/* | grep -v Public | head -1)
rm -rf $H/.codex* $H/.claude* $H/AppData/Local/restat $WINEPREFIX/drive_c/cli
C=$WINEPREFIX/drive_c/cli; mkdir -p $C/npm $H/.codex $H/.codex-trabajo $H/.claude
cp $R/examples/cli_falso.exe $C/codex.exe; cp $R/examples/cli_falso.exe $C/npm/claude.exe; cp $R/examples/cli_falso.exe $C/pwsh.exe
printf '@"%%~dp0npm\\claude.exe" %%*\r\n' > $C/claude.cmd
touch $H/.codex/auth.json $H/.codex-trabajo/auth.json $H/.claude/.credentials.json
export WINEPATH='C:\cli' OPENAI_API_KEY=no-debe-llegar
[ $1 = vacio ] && rm -rf $C $H/.codex* $H/.claude*
xsetroot -solid '#C9D6D8' 2>/dev/null
wine $R/restat.exe > /out/salida.txt 2>&1 &
shot() { import -window root -crop 460x460+640+20 +repage /out/$1.png; echo "captura $1"; }
geo() { xdotool search --name '^restat$' getwindowgeometry 2>/dev/null | tr '\n' ' '; echo; }
# La ventana arranca en (derecha-440, 40) = (660, 40)
X=660; Y=40
to() { xdotool mousemove $((X+$1)) $((Y+$2)); sleep .15; }
clic() { to $1 $2; xdotool click 1; sleep .35; }
# Salir está solo en el ícono de la bandeja, que Wine dibuja arriba a la izquierda.
salir() { xdotool mousemove 12 38; sleep .2; xdotool click 3; sleep .5; import -window root /out/menu-bandeja.png; xdotool key Up Return; }
procesos() { echo "procesos: $(for p in /proc/[0-9]*/cmdline; do tr '\0' ' ' < $p 2>/dev/null; echo; done | grep -oE '(codex|claude|restat)\.(exe|cmd)' | sort | uniq -c | tr -s ' \n' ' ')"; }
source /src/dev/pasos-$1.sh
echo "--- estado"; cat $H/AppData/Local/restat/ajustes.json; ls -a $H | grep -E 'codex|claude'; ls $H/AppData/Local/restat; cat /out/salida.txt | head
