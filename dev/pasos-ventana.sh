sleep 3
arrastra() { xdotool mousemove $1 $2 mousedown 1; for i in 1 2 3 4 5 6; do xdotool mousemove $(($1+($3-$1)*i/6)) $(($2+($4-$2)*i/6)); sleep .05; done; xdotool mouseup 1; sleep .5; }
echo "arrastre desde un dial:"; arrastra 720 100 200 640; geo
clic_abs() { xdotool mousemove $1 $2; sleep .15; xdotool click 1; sleep .4; }
import -window root /out/01-abajo.png
eval $(xdotool search --name '^restat$' getwindowgeometry --shell | grep -E '^[XY]='); echo "quedo en $X,$Y"
clic 185 17; echo "cinta:"; geo
eval $(xdotool search --name '^restat$' getwindowgeometry --shell | grep -E '^[XY]=')
clic 342 21; echo "desplegada (sube para no salirse):"; geo
eval $(xdotool search --name '^restat$' getwindowgeometry --shell | grep -E '^[XY]=')
clic 337 17; import -window root /out/02-ajustes.png
eval $(xdotool search --name '^restat$' getwindowgeometry --shell | grep -E '^[XY]=')
clic 315 56; clic 315 120; clic 250 184; clic 205 246 ; echo "ajustes en grande:"; geo; import -window root /out/03-ajustes-tocados.png
echo "segunda instancia:"; timeout 10 wine $R/restat.exe; echo "salio $?"; procesos
eval $(xdotool search --name '^restat$' getwindowgeometry --shell | grep -E '^[XY]=')
xdotool key Escape; sleep .3; to 60 150; xdotool click 3; sleep .5; import -window root /out/04-menu.png
xdotool key Up Return; sleep 1.5; echo "despues de Salir:"; procesos
echo "arranque con windows: $(grep -a -c restat.exe $WINEPREFIX/user.reg)"
