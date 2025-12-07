# Aerolíneas Rústicas - Base de Datos Distribuida
## Grupo _Mono Recursivo_

Facultad de Ingeniería - Universidad de Buenos Aires\
Taller de Programación - 2do Cuatrimestre 2024\
Cátedra Deymonnaz

## Integrantes

- Francisco López Tancredi - 110464
- Ezequiel Pérez Adamo - 110665
- Aizen Sánchez Acero - 110944
- Santino Zucconi - 111120

## Modo de uso 

A continuación se detallan los pasos para compilar y ejecutar el programa.

### Construcción y despliegue del Clúster

Para desplegar los nodos, se debe correr **`./scripts/node_init.sh <n>`** desde el directorio raíz, para construir y desplegar el clúster de nodos, siendo `n` la cantidad de nodos a ejecutar (un entero entre 1 y 8). Alternativamente, puede hacerse con `docker compose up node1 node2 ... node<n> --build`.

### Creación de roles

Para crear los roles necesarios para la autenticación, se debe correr **`./scripts/roles.sh`** desde el directorio raíz. Esto genera 3 roles:

* *admin*: Superusuario utilizado para cargar la base de datos y los roles
* *simulator*: Usuario designado al simulador. No tiene permisos de creación de usuarios, keyspaces o tablas. Se utiliza principalmente para las inserciones de la simulación.
* *app*: Usuario designado a la aplicación de vuelos. No tiene permisos de creación de usuarios, keyspaces o tablas. Se utiliza principalmente para las inserciones de la simulación.

### Carga de la base de datos

Para cargar la base de datos, se ejecuta el script **`./scripts/load_db.sh`**. Si se desea regenerar los vuelos con fecha cercana a la actual, se debe correr **`./scripts/load_db.sh --new`**.  Esto generará vuelos nuevos que insertará en la base de datos.

### Simulador de vuelos en tiempo real

Para iniciar el simulador de vuelos en tiempo real, se debe correr **`./scripts/flight_sim.sh`**. Éste además de recuperar los vuelos en curso de la base de datos y simular sus posiciones proporciona una interfaz amigable parar crear un vuelo e insertarlo en la base de datos, para luego su simulación.

### Aplicación de vuelos

Para iniciar la aplicación de vuelos, se debe correr **`./scripts/flight_app.sh`**. Este cliente por interfaz permite visualizar el mapa con los aeropuertos incluidos en la base de datos. Al hacer click sobre uno de ellos, se visualizará información sobre el aeropuerto seleccionado y los vuelos entrantes y salientes del día de hoy posicionados en el mapa. También se permite cambiar la fecha seleccionada para buscar vuelos en el mismo aeropuerto.

Al hacer click en uno de los aviones se mostrará información pertinente sobre el vuelo, como la posición, velocidad y combustible.

Por último, la interfaz da herramientas para interactuar con la base de datos, siendo capaz de modificar el estado de ciertos vuelos y crear vuelos futuros para insertar en la base de datos.

### Cliente por consola

Es posible utilizar un cliente por consola para interactuar con la base de datos. Para ello, se debe correr **`./scripts/flight_console.sh`**. Este cliente permite realizar cualquier tipo de consultas a la base de datos.

### Reconfiguración dinámica del clúster

Para eliminar un nodo del clúster, se debe correr **`./scripts/node_kill.sh <n>`** desde el directorio raíz, siendo `n` el número del nodo a eliminar. Alternativamente, puede hacerse con `docker compose down node<n>`.

Para agregar un nodo al clúster, se debe correr **`./scripts/node_add.sh <n>`** desde el directorio raíz. Esto agregará un nodo al clúster. Alternativamente, puede hacerse con `docker compose up node<n>`.

Si desea ver el estado del clúster de un nodo, puede usarse **`./scripts/node_cluster.sh <n>`** desde el directorio raíz.

### Cierre del clúster

Luego de su uso, se debe ejecutar el comando `docker compose down` para cerrar el clúster de nodos.