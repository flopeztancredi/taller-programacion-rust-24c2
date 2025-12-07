use node::classes::node::Node;
use serde_json::Value;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        eprintln!("Uso: {} <config_file>", args[0]);
        std::process::exit(1);
    }

    let config_content = std::fs::read_to_string(&args[1])
        .unwrap_or_else(|_| panic!("No se pudo leer el archivo de configuración {}", &args[1]));
    let config: Value = serde_json::from_str(&config_content)
        .unwrap_or_else(|_| panic!("No se pudo parsear el archivo de configuración"));

    let nodo = Node::new(
        config["node_address"].as_str().unwrap(),
        config["client_address"].as_str().unwrap(),
        config["data_file_directory"].as_str().unwrap(),
    );

    let _ = nodo.run(Some(
        config["seeds"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect(),
    ));
}
