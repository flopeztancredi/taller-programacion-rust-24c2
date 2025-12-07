#!/bin/bash

# Me fijo si se pasa un número válido
if [ -z "$1" ] || [ "$1" -lt 1 ] || [ "$1" -gt 8 ]; then
    echo "Uso: $0 <número> (donde número está entre 1 y 8)"
    exit 1
fi

# Armo la lista de contenedores
nodes=""
for i in $(seq 1 $1); do
    nodes+="node$i "
done

# Ejecutar el comando
docker compose up $nodes --build -d