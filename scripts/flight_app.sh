#!/bin/bash

# Define los argumentos por defecto (las IPs de los nodos)
DEFAULT_ARGS="127.0.0.1:8081 127.0.0.1:8083 127.0.0.1:8085 127.0.0.1:8087 127.0.0.1:8089 127.0.0.1:8091 127.0.0.1:8093 127.0.0.1:8095"

# Se fija si se pasaron argumentos
if [ "$#" -eq 0 ]; then
    # Si no, ejecutar con los argumentos por defecto
    cargo run --bin flight-app $DEFAULT_ARGS
else
    # Si se pasaron argumentos, ejecutar con esos
    cargo run --bin flight-app "$@"
fi