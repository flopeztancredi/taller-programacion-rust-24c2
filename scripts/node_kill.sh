#!/bin/bash

# Uso: ./kill_node.sh <numero> [--shutdown]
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
    # Aquí puedes usar un comando específico para verificar si el nodo está activo.
    # Por ejemplo, si usas Docker:
    if docker ps --format '{{.Names}}' | grep -q "node$node_number"; then
        return 0  # El nodo está activo
    else
        return 1  # El nodo no está activo
    fi
}

# Si se pasa la flag --shutdown, se apaga el nodo
if [[ "$2" == "--shutdown" ]]; then
    echo "Apagando el nodo $1 de manera controlada..."
    if ! check_node_active "$1"; then
        echo "Error: no puede apagarse el nodo $1 ya que no está activo."
        exit 0
    fi

    cargo run --bin node_tool "$1" kill 2>/dev/null
    echo "Nodo $1 apagado correctamente."
    echo ""
# Si no, se tira el contenedor
else
    echo "Simulando una caída del servidor en el nodo $1..."
    if ! check_node_active "$1"; then
        echo "Error: no puede apagarse el nodo $1 ya que no está activo."
        exit 0
    fi

    docker compose down node$1

    # Verificar si el nodo se detuvo correctamente
    if check_node_active "$1"; then
        echo "Error: El nodo $1 no se detuvo correctamente."
        exit 1
    else
        echo "Nodo $1 detenido abruptamente (simulación de caída)."
    fi
    echo ""
fi