#!/bin/bash

# Uso: ./add_node.sh <numero>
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

# Función para verificar si el nodo está activo
check_node_active() {
    local node_number=$1
    # Verificar si el contenedor del nodo está en ejecución
    if docker ps --format '{{.Names}}' | grep -q "node$node_number"; then
        return 0  # El nodo está activo
    else
        return 1  # El nodo no está activo
    fi
}

# Levantar el nodo
echo "Levantando el nodo $1..."
docker compose up node$1 --build -d

# Verificar si el nodo se levantó correctamente
if check_node_active "$1"; then
    echo "Nodo $1 levantado correctamente."
else
    echo "Error: El nodo $1 no se levantó correctamente."
    exit 1
fi