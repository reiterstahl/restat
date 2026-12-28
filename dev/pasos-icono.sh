# El gesto del ícono junto al reloj: Trabajo vuelve y después se agota. Una tira de cuadros por cada gesto.
cuadros() { # nombre: retrata el ícono (arriba a la izquierda en Wine) durante cuatro segundos
  mkdir -p /tmp/c; rm -f /tmp/c/*; local fin=$(($(date +%s%3N)+4200)) n=100
  while [ $(date +%s%3N) -lt $fin ]; do import -window root -crop 24x24+0+26 +repage /tmp/c/$n.png; n=$((n+1)); done
  montage /tmp/c/*.png -tile 14x -filter point -resize 400% -geometry +4+4 -background '#777' /out/$1.png 2>/dev/null
  echo "$1: $((n-100)) cuadros, $(md5sum /tmp/c/*.png | cut -d' ' -f1 | sort -u | wc -l) distintos"
}
sleep 3.5; import -window root /out/00-pantalla.png
touch $H/.codex-trabajo/volvio; clic 20 17; cuadros 01-vuelve
rm $H/.codex-trabajo/volvio; clic 20 17; cuadros 02-se-agota
import -window root /out/03-final.png; procesos
