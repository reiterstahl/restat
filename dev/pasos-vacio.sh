# Windows recién instalado: ni cuentas ni CLI.
sleep 2; shot 01-vacio; geo
clic 178 91; sleep .4; shot 02-elegir
xdotool key Return; sleep 1; shot 03-codex-sin-cli
xdotool key Escape; sleep .4; clic 178 91; clic 262 65; xdotool key Return; sleep 1; shot 04-claude-sin-cli
clic 263 86; sleep 1.5; shot 05-claude-reintento
procesos
