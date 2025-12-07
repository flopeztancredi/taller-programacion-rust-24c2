use node::classes::node::Node;
use serde_json::Value;

fn main() {
    let config = r#"
    {
        "node_address": "127.0.0.7:8092",
        "client_address": "127.0.0.7:8093",
        "seeds": [
            "127.0.0.1:8080",
            "127.0.0.2:8082"
        ],
        "data_file_directory" : "./data"
    }
    "#;
    let value: Value = serde_json::from_str(config).unwrap();
    let vec_address: Vec<&str> = value["seeds"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    let nodo = Node::new(
        value["node_address"].as_str().unwrap(),
        value["client_address"].as_str().unwrap(),
        value["data_file_directory"].as_str().unwrap(),
    );
    let _ = nodo.run(Some(vec_address));
}
