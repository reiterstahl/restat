#!/bin/sh
# cargo dentro del contenedor, con tope de recursos y caché propia.
cd "$(dirname "$0")/.." && mkdir -p target/cargo
exec docker run --rm --cpus 6 --memory 6g -u "$(id -u):$(id -g)" -e TZ=America/Costa_Rica \
  -v "$PWD:/src" -v "$PWD/target/cargo:/cargo" restat-dev cargo "$@"
