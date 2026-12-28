# Compila restat para Windows desde Linux y lo prueba con Wine.
FROM rust:1-slim
RUN apt-get update && apt-get install -y --no-install-recommends \
      gcc-mingw-w64-x86-64 binutils-mingw-w64-x86-64 libc6-dev \
      wine wine64 xvfb xdotool x11-utils imagemagick xauth \
 && rm -rf /var/lib/apt/lists/*
RUN rustup target add x86_64-pc-windows-gnu && rustup component add clippy rustfmt
# Para probar un Windows en español.
RUN apt-get update && apt-get install -y --no-install-recommends locales && rm -rf /var/lib/apt/lists/* \
 && localedef -i es_CR -f UTF-8 es_CR.UTF-8
ENV CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc CARGO_HOME=/cargo HOME=/tmp/h
WORKDIR /src
