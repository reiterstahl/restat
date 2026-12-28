# La espera de Trabajo, al pasar de minutos a segundos, en las vistas.
sleep 3
fin=$(($(date +%s)+65)); echo $fin > $H/.codex-trabajo/regreso; clic 20 17; sleep 1.5; shot 01-minutos
while [ $((fin*1000-$(date +%s%3N))) -gt 59500 ]; do sleep .1; done; shot 02-segundos
clic 178 17; shot 03-cinta; clic 342 32; clic 230 17; shot 04-lista; clic 204 17; clic 178 80; shot 05-detalle; procesos
