# El final de la espera de Trabajo: cada segundo se ve, el dial se llena en cero y la lectura lo confirma.
falta() { echo $((fin*1000-$(date +%s%3N))); }
mkdir -p /tmp/d; sleep 3
fin=$(($(date +%s)+15)); echo $fin > $H/.codex-trabajo/regreso; clic 20 17; to 200 300
while [ $(falta) -gt 11900 ]; do sleep .05; done
n=100; while [ $(falta) -gt 300 ]; do import -window root -crop 118x135+780+75 +repage /tmp/d/$n.png; n=$((n+1)); sleep .2; done
echo "últimos 12 s: $((n-100)) cuadros, $(md5sum /tmp/d/*.png | cut -d' ' -f1 | uniq | wc -l) números distintos"
montage $(md5sum /tmp/d/*.png | awk '!v[$1]++{print $2}') -tile 6x -geometry +4+4 /out/01-ultimos-segundos.png
while [ $(falta) -gt -250 ]; do sleep .05; done; import -window root /out/02-cero.png
sleep 1.2; import -window root /out/03-lleno.png
sleep 20; import -window root /out/04-confirmado.png; procesos
