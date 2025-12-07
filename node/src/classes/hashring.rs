use murmur3::murmur3_32;
use std::cmp::min;
use std::collections::btree_map::Iter;
use std::collections::BTreeMap;
use std::io::Cursor;
use std::ops::Bound::{self, Excluded, Included};
use std::path::Path;

use crate::classes::log;

const VNODES: usize = 32;

#[derive(Debug)]
pub struct HashRing {
    ring: BTreeMap<u32, String>,
    total_nodes: usize,
    vnodes: usize,
}

/// HashRing
///
/// Esta estructura representa el anillo de hash que se utiliza para distribuir los datos en los nodos del cluster.
///
/// # Atributos
///
/// * `ring` - Anillo de hash. Se utiliza un BTreeMap para mantener los nodos ordenados por su hash
/// * `total_nodes` - Número total de nodos en el anillo
/// * `vnodes` - Número de vnodes por nodo. Por defecto es 32
impl HashRing {
    /// Constructor de la estructura
    pub fn new() -> Self {
        HashRing {
            ring: BTreeMap::new(),
            total_nodes: 0,
            vnodes: VNODES,
        }
    }

    /// Añade un nuevo nodo al anillo
    pub fn add_node(&mut self, k: &str, msg: &str, data_path: &Path) {
        log(
            format!("AÑADIENDO NUEVO NODO: {} ; {}", k, msg).as_str(),
            data_path,
        );
        self.total_nodes += 1;
        for i in 0..self.vnodes {
            let hash = self.hash(&format!("{}-{}", k, i));
            self.ring.insert(hash, k.to_string());
        }
    }

    /// Remueve un nodo del anillo
    pub fn remove_node(&mut self, k: &str, msg: &str, data_path: &Path) {
        log(
            format!("REMOVIENDO NODO: {} ; {}", k, msg).as_str(),
            data_path,
        );
        self.total_nodes -= 1;
        for i in 0..self.vnodes {
            let hash = self.hash(&format!("{}-{}", k, i));
            self.ring.remove(&hash);
        }
    }

    /// Obtiene los nodos a los que se debe enviar una clave
    ///
    /// # Parámetros
    ///
    /// * `k` - Clave de partición de la que se quiere obtener los nodos
    /// * `rf` - Factor de replicación del keyspace
    ///
    /// # Retorna
    ///
    /// * `Option<Vec<String>>` - Vector con las direcciones de los nodos a los que se debe enviar la clave
    pub fn get_nodes(&self, k: &str, rf: i32) -> Option<Vec<String>> {
        if self.ring.is_empty() {
            return None;
        }
        let mut last_value = self.hash(k);
        let mut res = vec![];
        while res.len() < min(rf as usize, self.total_nodes) {
            let index: Bound<&u32> = Excluded(&last_value);
            let (value, worker) = self
                .ring
                .range((index, Bound::Unbounded))
                .next()
                .or_else(|| self.ring.iter().next())
                .unwrap();
            if !res.contains(worker) {
                res.push(worker.to_string());
            }
            last_value = *value;
        }
        Some(res)
    }

    /// Iterador para recorrer el anillo
    pub fn _iter(&self) -> Iter<u32, String> {
        self.ring.iter()
    }

    pub fn _len(&self) -> usize {
        self.total_nodes
    }

    /// Limpia el anillo
    pub fn _clear(&mut self) {
        self.ring.clear();
    }

    /// Hasheo de una clave
    fn hash(&self, key: &str) -> u32 {
        murmur3_32(&mut Cursor::new(key), 0).unwrap()
    }

    /// Obtiene los nodos a los que se debe enviar una clave para realizar pruebas
    fn _get_node_test(&self, k: &str, rf: i32) -> Option<Vec<(&u32, &String)>> {
        if self.ring.is_empty() {
            return None;
        }
        let mut last_value = self.hash(k);
        let mut res = vec![];
        for i in 0..rf {
            let index: Bound<&u32> = if i == 0 {
                Included(&last_value)
            } else {
                Excluded(&last_value)
            };
            let (value, worker) = self
                .ring
                .range((index, Bound::Unbounded))
                .next()
                .or_else(|| self.ring.iter().next())
                .unwrap();
            res.push((value, worker));
            last_value = *value;
        }
        Some(res)
    }
}

#[cfg(test)]
mod tests {
    use super::HashRing;
    use std::{collections::HashMap, path::PathBuf};

    #[test]
    fn test_basic_distribution() {
        let mut hashring = HashRing::new();
        let node_count = 5;

        for i in 0..node_count {
            hashring.add_node(&format!("node{}", i), "", &PathBuf::from("test/log.txt"));
        }

        assert_eq!(hashring.ring.len(), node_count * hashring.vnodes);
    }

    #[test]
    fn test_balance() {
        let mut hashring = HashRing::new();
        let node_count = 10;

        for i in 0..node_count {
            hashring.add_node(&format!("node{}", i), "", &PathBuf::from("test/log.txt"));
        }

        let mut vnode_count: HashMap<String, usize> = HashMap::new();
        for node in hashring.ring.values() {
            *vnode_count.entry(node.clone()).or_insert(0) += 1;
        }

        let avg_vnodes = hashring.vnodes;
        for count in vnode_count.values() {
            assert!((*count as isize - avg_vnodes as isize).abs() <= 1);
        }
    }

    #[test]
    fn test_replication_distribution() {
        let mut hashring = HashRing::new();
        let node_count = 5;
        let replication_factor = 3;

        for i in 0..node_count {
            hashring.add_node(&format!("node{}", i), "", &PathBuf::from("test/log.txt"));
        }

        let keys = vec!["key1", "key2", "key3", "key4"];
        for key in keys {
            let nodes = hashring
                .get_nodes(&key.to_string(), replication_factor)
                .unwrap();
            assert_eq!(nodes.len(), replication_factor as usize);

            let unique_nodes: std::collections::HashSet<_> = nodes.iter().collect();
            assert_eq!(unique_nodes.len(), replication_factor as usize);
        }
    }

    #[test]
    fn test_node_removal() {
        let mut hashring = HashRing::new();
        let node_count = 5;

        for i in 0..node_count {
            hashring.add_node(&format!("node{}", i), "", &PathBuf::from("test/log.txt"));
        }

        let initial_vnodes = hashring.ring.len();
        assert_eq!(initial_vnodes, node_count * hashring.vnodes);

        hashring.remove_node("node2", "", &PathBuf::from("test/log.txt"));

        let after_removal_vnodes = hashring.ring.len();
        assert_eq!(after_removal_vnodes, (node_count - 1) * hashring.vnodes);
    }

    #[test]
    fn test_node_addition_impact() {
        let mut hashring = HashRing::new();
        let node_count = 5;

        for i in 0..node_count {
            hashring.add_node(&format!("node{}", i), "", &PathBuf::from("test/log.txt"));
        }

        let initial_vnodes = hashring.ring.len();

        hashring.add_node("node5", "", &PathBuf::from("test/log.txt"));

        let updated_vnodes = hashring.ring.len();
        assert_eq!(updated_vnodes, initial_vnodes + hashring.vnodes);
    }

    #[test]
    fn test_consistent_node_lookup() {
        let mut hashring = HashRing::new();
        let node_count = 5;

        for i in 0..node_count {
            hashring.add_node(&format!("node{}", i), "", &PathBuf::from("test/log.txt"));
        }

        let key = "consistent_key";
        let expected_nodes: Vec<String> = hashring.get_nodes(&key.to_string(), 3).unwrap();

        for _ in 0..10 {
            let nodes = hashring.get_nodes(&key.to_string(), 3).unwrap();
            assert_eq!(nodes, expected_nodes);
        }
    }

    #[test]
    fn test_fail() {
        let mut hashring = HashRing::new();
        hashring.add_node("127.0.0.2:8082", "", &PathBuf::from("test/log.txt"));
        hashring.add_node("127.0.0.3:8084", "", &PathBuf::from("test/log.txt"));

        let keys = vec!["AMS_2024-10-23", "AMS_2024-10-24", "AMS_2024-10-25"];

        for key in keys {
            let nodes = hashring.get_nodes(&key.to_string(), 1).unwrap();
            println!("{:?}", nodes);
        }
    }

    #[test]
    fn test_consistency() {
        let mut hashring = HashRing::new();
        hashring.add_node("127.0.0.1:8090", "", &PathBuf::from("./test/"));
        hashring.add_node("127.0.0.1:8092", "", &PathBuf::from("./test/"));
        hashring.add_node("127.0.0.1:8094", "", &PathBuf::from("./test/"));
        hashring.add_node("127.0.0.1:8080", "", &PathBuf::from("./test/"));
        hashring.add_node("127.0.0.1:8082", "", &PathBuf::from("./test/"));
        hashring.add_node("127.0.0.1:8084", "", &PathBuf::from("./test/"));
        hashring.add_node("127.0.0.1:8086", "", &PathBuf::from("./test/"));
        hashring.add_node("127.0.0.1:8088", "", &PathBuf::from("./test/"));

        let mut hashring2 = HashRing::new();
        hashring2.add_node("127.0.0.1:8080", "", &PathBuf::from("./test/"));
        hashring2.add_node("127.0.0.1:8082", "", &PathBuf::from("./test/"));
        hashring2.add_node("127.0.0.1:8084", "", &PathBuf::from("./test/"));
        hashring2.add_node("127.0.0.1:8086", "", &PathBuf::from("./test/"));
        hashring2.add_node("127.0.0.1:8088", "", &PathBuf::from("./test/"));
        hashring2.add_node("127.0.0.1:8090", "", &PathBuf::from("./test/"));
        hashring2.add_node("127.0.0.1:8092", "", &PathBuf::from("./test/"));
        hashring2.add_node("127.0.0.1:8094", "", &PathBuf::from("./test/"));

        let keys = vec!["BNE2025-02-06", "BOG2025-02-12", "BOG2025-02-08"];

        for key in keys {
            let nodes = hashring.get_nodes(&key.to_string(), 2).unwrap();
            let nodes2 = hashring2.get_nodes(&key.to_string(), 2).unwrap();
            println!("{:?} /// {:?}", nodes, nodes2);
        }
    }
}
