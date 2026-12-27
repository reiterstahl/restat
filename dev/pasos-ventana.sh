sleep 3
arrastra() { xdotool mousemove $1 $2 mousedown 1; for i in 1 2 3 4 5 6; do xdotool mousemove $(($1+($3-$1)*i/6)) $(($2+($4-$2)*i/6)); sleep .05; done; xdotool mouseup 1; sleep .5; }
echo "arrastre desde un dial:"; arrastra 720 100 200 640; geo
clic_abs() { xdotool mousemove $1 $2; sleep .15; xdotool click 1; sleep .4; }
import -window root /out/01-abajo.png
eval $(xdotool search --name '^restat$' getwindowgeometry --shell | grep -E '^[XY]='); echo "quedo en $X,$Y"
clic 178 17; echo "cinta:"; geo
eval $(xdotool search --name '^restat$' getwindowgeometry --shell | grep -E '^[XY]=')
clic 342 32; echo "desplegada (sube para no salirse):"; geo
eval $(xdotool search --name '^restat$' getwindowgeometry --shell | grep -E '^[XY]=')
clic 314 17; import -window root /out/02-ajustes.png
eval $(xdotool search --name '^restat$' getwindowgeometry --shell | grep -E '^[XY]=')
clic 150 129; clic 315 202; echo "ajustes en grande:"; geo; import -window root /out/03-ajustes-tocados.png
echo "segunda instancia:"; timeout 10 wine $R/restat.exe; echo "salio $?"; procesos
eval $(xdotool search --name '^restat$' getwindowgeometry --shell | grep -E '^[XY]=')
xdotool key Escape; sleep .5
eval $(xdotool search --name '^restat$' getwindowgeometry --shell | grep -E '^[XY]=')
to 60 150; xdotool click 3; sleep .5; import -window root /out/04-menu.png; xdotool key Escape; sleep .3
salir; sleep 1.5; echo "despues de Salir:"; procesos
echo "arranque con windows: $(grep -a -c restat.exe $WINEPREFIX/user.reg)"
