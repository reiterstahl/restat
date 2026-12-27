# Arranque con Windows, opacidad, ocultar, abrir de nuevo, y que todo se recuerde al volver a abrir.
lugar() { eval $(xdotool search --name '^restat$' getwindowgeometry --shell | grep -E '^[XY]='); }
run() { wine reg query 'HKCU\Software\Microsoft\Windows\CurrentVersion\Run' /v restat 2>/dev/null | tr -d '\r' | grep restat || echo "(sin registrar)"; }
visible() { xdotool search --onlyvisible --name '^restat$' >/dev/null 2>&1 && echo "visible" || echo "oculta"; }
sleep 2.5; echo "antes: $(run)"
clic 337 17; clic 277 184; shot 01-arranque-si; echo "con Sí: $(run)"
xdotool mousemove $((X+299)) $((Y+248)) mousedown 1; for i in 290 260 230; do xdotool mousemove $((X+i)) $((Y+248)); sleep .1; done; xdotool mouseup 1; sleep .3; shot 02-opacidad
xdotool mousemove 100 600; sleep .8; shot 03-en-reposo
to 100 100; xdotool key Escape; clic 17 17; sleep .3
to 60 120; xdotool click 3; sleep .4; xdotool key Down Return; sleep .6; echo "tras Ocultar: $(visible)"
timeout 10 wine $R/restat.exe; sleep .6; echo "al abrirla otra vez: $(visible)"
clic 286 17; sleep .5; shot 04-lista
to 60 120; xdotool click 3; sleep .4; xdotool key Up Return; sleep 1.5; echo "tras Salir:"; procesos
wine $R/restat.exe >> /out/salida.txt 2>&1 & sleep 3; shot 05-reabierta
clic 337 17; clic 317 184; echo "con No: $(run)"
clic 17 17; clic 310 17; xdotool key Return; sleep 1.6; echo "durante un ingreso (tiene que verse codex):"; procesos
to 60 120; xdotool click 3; sleep .4; xdotool key Up Return; sleep 1.5; echo "Salir a mitad del ingreso:"; procesos
