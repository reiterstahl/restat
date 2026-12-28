# Arranque con Windows, opacidad, ocultar, abrir de nuevo, y que todo se recuerde al volver a abrir.
lugar() { eval $(xdotool search --name '^restat$' getwindowgeometry --shell | grep -E '^[XY]='); }
run() { wine reg query 'HKCU\Software\Microsoft\Windows\CurrentVersion\Run' /v restat 2>/dev/null | tr -d '\r' | grep restat || echo "(sin registrar)"; }
visible() { xdotool search --onlyvisible --name '^restat$' >/dev/null 2>&1 && echo "visible" || echo "oculta"; }
sleep 2.5; echo "antes: $(run)"
clic 314 17; clic 277 298; shot 01-arranque-si; echo "con Sí: $(run)"
xdotool mousemove $((X+299)) $((Y+426)) mousedown 1; for i in 290 260 230; do xdotool mousemove $((X+i)) $((Y+426)); sleep .1; done; xdotool mouseup 1; sleep .3; shot 02-opacidad
xdotool mousemove 100 600; sleep .8; shot 03-en-reposo
to 100 100; xdotool key Escape; clic 17 17; sleep .3
clic 339 17; sleep .6; echo "tras la X: $(visible)"; sleep 2.5; import -window root /out/aviso-x.png
cp $R/examples/cli_falso.exe $C/clic_aviso.exe; wine 'C:\cli\clic_aviso.exe'; sleep .8; echo "tras el clic en el aviso: $(visible)"; xdotool mousemove 100 600; clic 339 17; sleep .6; echo "otra X: $(visible)"
timeout 10 wine $R/restat.exe; sleep .6; echo "al abrirla otra vez: $(visible)"
clic 230 17; sleep .5; shot 04-lista
salir; sleep 1.5; echo "tras Salir:"; procesos
wine $R/restat.exe >> /out/salida.txt 2>&1 & sleep 3; shot 05-reabierta
clic 314 17; clic 317 298; echo "con No: $(run)"
clic 17 17; clic 289 17; xdotool key Return; sleep 1.6; echo "durante un ingreso (tiene que verse codex):"; procesos
salir; sleep 1.5; echo "Salir a mitad del ingreso:"; procesos
