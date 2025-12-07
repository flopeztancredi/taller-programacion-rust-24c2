#!/bin/bash

DUMP_DIR="./demo"

# Verifica si se pasa la flag "--new" para regenerar los vuelos
if [[ "$1" == "--new" ]]; then
    python3 ./demo/generador.py
fi

# Verifica si el directorio de datos existe
if [ ! -d "$DUMP_DIR" ]; then
    echo "ERROR: $DUMP_DIR not found."
    exit 1
fi

# Combina los archivos .txt y ejecuta el binario
cat "$DUMP_DIR"/*.txt | cargo run --bin flight-sim --features script_mode