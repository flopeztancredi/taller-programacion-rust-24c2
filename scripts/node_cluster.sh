#!/bin/bash

# Uso: ./cluster.sh <numero>
if [ -z "$1" ]; then
  echo "Error: Se debe enviar un número de nodo (1 - 8)."
  echo "Uso: $0 <número>"
  exit 1
fi

# Fijarse que el número esté entre 1 y 8
if ! [[ "$1" =~ ^[1-8]$ ]]; then
  echo "Error: El argumento debe ser un número entre 1 y 8."
  exit 1
fi

cargo run --bin node_tool "$1" cluster 2>/dev/null