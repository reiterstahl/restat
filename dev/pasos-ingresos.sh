sleep 3; procesos
clic 310 17; xdotool type --delay 30 'Nueva'; sleep .2; shot 01-agregar
xdotool key Return; sleep 1.6; shot 02-codigo
clic 288 81; sleep .4; shot 03-esperando
sleep 5; shot 04-codex-lista
clic 310 17; clic 262 65; clic 308 110; sleep .3; shot 05-claude
clic 280 81; sleep 1.2; xdotool key ctrl+v; sleep .3; shot 06-claude-pega-el-codigo-de-codex
xdotool key Return; sleep 1.2; shot 07-claude-rechazado
clic 280 81; sleep 1; xdotool key ctrl+a; xdotool type --delay 25 'abc123#ok'; sleep .2; shot 08-claude-codigo
xdotool key Return; sleep 3; shot 09-claude-lista
procesos
rm $H/.codex/auth.json; clic 20 17; sleep .3; shot 10-actualizando; sleep 2.5; shot 11-vencida
clic 40 80; sleep 1.5; shot 12-volver-a-entrar
xdotool key Escape; sleep .5; procesos
