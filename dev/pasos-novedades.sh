# Lo de la 0.3.0: terminal, aviso de corte, historial, idioma y versión nueva (esta sí consulta a GitHub).
term() { sleep 1; echo "--- terminal $1"; cat $H/terminal.txt 2>/dev/null || echo "(no se abrió)"; rm -f $H/terminal.txt; }
sleep 3; shot 01-ingles
clic 85 17; term "de la cabecera"
clic 150 80; shot 02-detalle; clic 90 214; term "del detalle de Trabajo"
xdotool key Escape; clic 17 17
touch $H/.codex/apurada; clic 20 17; sleep 3; import -window root /out/03-se-corta.png
clic 20 17; sleep 3; clic 60 80; sleep .3; shot 04-detalle; clic 262 214; shot 05-historial
clic 17 17; shot 06-de-vuelta-en-el-detalle; clic 17 17
clic 314 17; clic 255 170; sleep .3; shot 07-espanol
clic 255 394; sleep 6; import -window root /out/08-versiones.png
xdotool mousemove 12 38; sleep .2; xdotool click 3; sleep .6; import -window root /out/09-menu.png; xdotool key Escape; sleep .5
sleep 1; echo "--- historial"; cat $H/AppData/Local/restat/historial.json; procesos
