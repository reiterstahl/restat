# La cuenta Trabajo está agotada y vuelve: con restat abierto y con restat cerrado.
sleep 3; import -window root /out/01-agotada.png
touch $H/.codex-trabajo/volvio; clic 20 17; sleep 5; import -window root /out/02-volvio-abierto.png
rm $H/.codex-trabajo/volvio; clic 20 17; sleep 2
salir; sleep 1.5; procesos
touch $H/.codex-trabajo/volvio
wine $R/restat.exe >> /out/salida.txt 2>&1 & sleep 5; import -window root /out/03-volvio-cerrado.png
