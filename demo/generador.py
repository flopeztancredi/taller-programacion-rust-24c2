from os import remove
import os
import random
from datetime import datetime, timedelta
import math

AEROPUERTOS = {
        "EZE": {"continente": "South America", "nombre": "Aeropuerto Internacional Ezeiza", "latitud": -34.8222, "longitud": -58.5358},
        "GRU": {"continente": "South America", "nombre": "São Paulo/Guarulhos International Airport", "latitud": -23.4322, "longitud": -46.4695},
        "BOG": {"continente": "South America", "nombre": "Aeropuerto Internacional El Dorado", "latitud": 4.7016, "longitud": -74.1469},
        "LIM": {"continente": "South America", "nombre": "Aeropuerto Internacional Jorge Chávez", "latitud": -12.0219, "longitud": -77.1143},
        "CCS": {"continente": "South America", "nombre": "Aeropuerto Internacional de Maiquetía Simón Bolívar", "latitud": 10.6012, "longitud": -66.9912},
        "JFK": {"continente": "North America", "nombre": "John F. Kennedy International Airport", "latitud": 40.6413, "longitud": -73.7781},
        "LAX": {"continente": "North America", "nombre": "Los Angeles International Airport", "latitud": 33.9416, "longitud": -118.4085},
        "ORD": {"continente": "North America", "nombre": "O’Hare International Airport", "latitud": 41.9742, "longitud": -87.9073},
        "DFW": {"continente": "North America", "nombre": "Dallas/Fort Worth International Airport", "latitud": 32.8998, "longitud": -97.0403},
        "YVR": {"continente": "North America", "nombre": "Vancouver International Airport", "latitud": 49.1951, "longitud": -123.1773},
        "LHR": {"continente": "Europe", "nombre": "Heathrow Airport", "latitud": 51.47, "longitud": -0.4543},
        "CDG": {"continente": "Europe", "nombre": "Charles de Gaulle Airport", "latitud": 49.0097, "longitud": 2.5479},
        "FRA": {"continente": "Europe", "nombre": "Frankfurt Airport", "latitud": 50.0379, "longitud": 8.5622},
        "MAD": {"continente": "Europe", "nombre": "Aeropuerto Adolfo Suárez Madrid–Barajas", "latitud": 40.4719, "longitud": -3.5626},
        "AMS": {"continente": "Europe", "nombre": "Amsterdam Airport Schiphol", "latitud": 52.3105, "longitud": 4.7683},
        "HND": {"continente": "Asia", "nombre": "Tokyo Haneda Airport", "latitud": 35.5494, "longitud": 139.7798},
        "PEK": {"continente": "Asia", "nombre": "Beijing Capital International Airport", "latitud": 40.0801, "longitud": 116.5846},
        "DXB": {"continente": "Asia", "nombre": "Dubai International Airport", "latitud": 25.2532, "longitud": 55.3657},
        "SIN": {"continente": "Asia", "nombre": "Singapore Changi Airport", "latitud": 1.3644, "longitud": 103.9915},
        "ICN": {"continente": "Asia", "nombre": "Incheon International Airport", "latitud": 37.4602, "longitud": 126.4407},
        "JNB": {"continente": "Africa", "nombre": "O.R. Tambo International Airport", "latitud": -26.1392, "longitud": 28.246},
        "CPT": {"continente": "Africa", "nombre": "Cape Town International Airport", "latitud": -33.97, "longitud": 18.6021},
        "CAI": {"continente": "Africa", "nombre": "Cairo International Airport", "latitud": 30.1219, "longitud": 31.4057},
        "NBO": {"continente": "Africa", "nombre": "Jomo Kenyatta International Airport", "latitud": -1.3192, "longitud": 36.9275},
        "CMN": {"continente": "Africa", "nombre": "Aeropuerto Mohammed V", "latitud": 33.3675, "longitud": -7.5898},
        "SYD": {"continente": "Oceania", "nombre": "Sydney Kingsford Smith Airport", "latitud": -33.9399, "longitud": 151.1753},
        "MEL": {"continente": "Oceania", "nombre": "Melbourne Airport", "latitud": -37.669, "longitud": 144.841},
        "AKL": {"continente": "Oceania", "nombre": "Auckland Airport", "latitud": -37.0082, "longitud": 174.785},
        "BNE": {"continente": "Oceania", "nombre": "Brisbane Airport", "latitud": -27.3942, "longitud": 153.1217},
        "CHC": {"continente": "Oceania", "nombre": "Christchurch International Airport", "latitud": -43.4884, "longitud": 172.5356},
        "AT24": {"continente": "Antarctica", "nombre": "McMurdo Station Ice Runway", "latitud": -77.8488, "longitud": 166.4681},
        "AT22": {"continente": "Antarctica", "nombre": "Williams Field", "latitud": -77.8745, "longitud": 167.0574},
        "TNM": {"continente": "Antarctica", "nombre": "Aeropuerto Teniente R. Marsh", "latitud": -62.1908, "longitud": -58.9867},
        "AT21": {"continente": "Antarctica", "nombre": "Union Glacier Blue-Ice Runway", "latitud": -79.7604, "longitud": -82.8665},
        "SCRM": {"continente": "Antarctica", "nombre": "Base Teniente Rodolfo Marsh Martin", "latitud": -62.1917, "longitud": -58.9867},
    }

AEROLINEAS = [
    "AAI", "BAW", "DLH", "AAL", "KLM", "AFR", "UAL", "SWA", "LHR", "EZY",
    "RYR", "IAG", "QFA", "JAL", "HND"
]

def calcular_distancia(lat1, lon1, lat2, lon2):
    rt = 6371.0  # Radio de la Tierra en km
    dlat = math.radians(lat2 - lat1)
    dlon = math.radians(lon2 - lon1)
    a = math.sin(dlat / 2)**2 + math.cos(math.radians(lat1)) * math.cos(math.radians(lat2)) * math.sin(dlon / 2)**2
    c = 2 * math.atan2(math.sqrt(a), math.sqrt(1 - a))
    return rt * c  # Distancia en km

def generador(n_vuelos):
    
    vuelos = []

    for i in range(0, n_vuelos):
        cod_origen = random.choice(list(AEROPUERTOS.keys()))
        origen = AEROPUERTOS[cod_origen]
        cod_destino = random.choice(list(AEROPUERTOS.keys()))
        while cod_origen == cod_destino:
            cod_destino = random.choice(list(AEROPUERTOS.keys()))
        destino = AEROPUERTOS[cod_destino]
    
        distancia = calcular_distancia(origen["latitud"], origen["longitud"], destino["latitud"], destino["longitud"])

        # Fechas disponibles
        fecha_inicio = datetime.now() - timedelta(days=3)
        fecha_fin = datetime.now() + timedelta(days=3)
        fechas = [fecha_inicio + timedelta(days=j) for j in range((fecha_fin - fecha_inicio).days + 1)]

        # Duración y velocidad del vuelo
        velocidad = random.randint(700, 900)  # km/h
        duracion = distancia / velocidad
        
        # Horarios
        fecha = random.choice(fechas)
        salida = datetime(fecha.year, fecha.month, fecha.day, hour=random.randint(0, 23), minute=random.randint(0, 59))
        llegada = salida + timedelta(hours=duracion)

        if datetime.now() > salida and datetime.now() < llegada:
            estado = "En curso"
            progreso = (datetime.now() - salida) / (llegada - salida)
            combustible = (random.randint(36, 97) / 100) * 25000
            latitud = origen["latitud"] + progreso * (destino["latitud"] - origen["latitud"])
            longitud = origen["longitud"] + progreso * (destino["longitud"] - origen["longitud"])
        elif datetime.now() < salida:
            estado = "Programado"
            combustible = (random.randint(83, 100) / 100) * 25000
            latitud = origen["latitud"]
            longitud = origen["longitud"]
        else:
            estado = "Finalizado"
            combustible = (random.randint(0, 35) / 100) * 25000
            latitud = destino["latitud"]
            longitud = destino["longitud"]

        id_vuelo = random.randint(1000, 9999)
        aerolinea = random.choice(AEROLINEAS)

        vuelos.append(
            {
                "aeropuerto": cod_origen,
                "dia": fecha.strftime("%Y-%m-%d"),
                "hora": salida.strftime("%H:%M"),
                "hora_2": llegada.strftime("%H:%M"),
                "codigo_aerolinea": aerolinea,
                "numero_vuelo": id_vuelo,
                "tipo": "Salida",
                "aeropuerto_2": cod_destino,
                "velocidad": velocidad,
                "latitud": latitud,
                "longitud": longitud,
                "combustible": combustible,
                "estado": estado,
            }
        )

        vuelos.append(
            {
                "aeropuerto": cod_destino,
                "dia": fecha.strftime("%Y-%m-%d"),
                "hora": salida.strftime("%H:%M"),
                "hora_2": llegada.strftime("%H:%M"),
                "codigo_aerolinea": aerolinea,
                "numero_vuelo": id_vuelo,
                "tipo": "Entrada",
                "aeropuerto_2": cod_origen,
                "velocidad": velocidad,
                "latitud": latitud,
                "longitud": longitud,
                "combustible": combustible,
                "estado": estado,
            }
        )


    return vuelos

def escribir_vuelos(vuelos):
    if "2_vuelos.txt" in os.listdir("./demo"):
        remove("./demo/2_vuelos.txt")
    with open("./demo/2_vuelos.txt", "w") as f:
        for i, vuelo in enumerate(vuelos):
            frase = f"INSERT INTO vuelo (aeropuerto, dia, hora, hora_2, codigo_aerolinea, numero_vuelo, tipo, aeropuerto_2, velocidad, latitud, longitud, combustible, estado) VALUES ('{vuelo['aeropuerto']}', '{vuelo['dia']}', '{vuelo['hora']}', '{vuelo['hora_2']}', '{vuelo['codigo_aerolinea']}', {vuelo['numero_vuelo']}, '{vuelo['tipo']}', '{vuelo['aeropuerto_2']}', {vuelo['velocidad']}, {vuelo['latitud']}, {vuelo['longitud']}, {vuelo['combustible']}, '{vuelo['estado']}');"
            if i != 0:
                f.write(f"\n{frase}")
            else:
                f.write(f"{frase}")
    

def main():
    n_vuelos = 300
    print("Ejecutandose")
    vuelos = generador(n_vuelos)
    escribir_vuelos(vuelos)

if __name__ == "__main__":
    main()
        
        





