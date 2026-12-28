#!/bin/bash
# Recorre restat.exe en Wine con CLI falsos. El Windows de prueba vive y muere en el contenedor.
# Uso: dev/prueba-wine.sh vistas|ingresos|ventana|arranque|vacio|avisos|icono|novedades|regresiva|regreso carpeta-de-salida
set -e
cd "$(dirname "$0")/.."
OUT=$(realpath -m "${2:?carpeta de salida}"); mkdir -p "$OUT"
exec timeout 110 docker run --rm --init --cpus 4 --memory 4g -u "$(id -u):$(id -g)" -e TZ=America/Costa_Rica \
  -v "$PWD:/src:ro" -v "$OUT:/out" restat-dev bash /src/dev/recorrido.sh "$1"
