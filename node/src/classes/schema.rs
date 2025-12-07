use serde::{Deserialize, Serialize};
use std::path::Path;
use std::{
    fs::{self, File},
    io::{BufRead, BufReader, Write},
    path::PathBuf,
};

use super::debug;

#[derive(Debug, Serialize, Deserialize)]
pub struct DataBaseSchema {
    keyspaces: Vec<KeyspaceMetadata>,
    system_auth: Option<SystemAuth>,
}

#[derive(Debug, Serialize, Deserialize)]
struct KeyspaceMetadata {
    tables: Vec<TableMetadata>,
    metadata: Vec<Vec<String>>,
    name: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct TableMetadata {
    metadata: Vec<Vec<String>>,
    name: String,
}

#[derive(Debug, Serialize, Deserialize)]

struct SystemAuth {
    users: Vec<PartitionInfo>,
    role_metadata: Vec<Vec<String>>,
    metadata: Vec<Vec<String>>,
}

impl DataBaseSchema {
    pub fn from(node_dir_path: &mut PathBuf) -> DataBaseSchema {
        let keyspaces: Vec<KeyspaceMetadata> =
            parse_dir(node_dir_path, KeyspaceMetadata::from, |x| {
                !is_system_auth(x)
            })
            .unwrap();
        let system_auth = SystemAuth::from(node_dir_path);
        DataBaseSchema {
            keyspaces,
            system_auth,
        }
    }

    pub fn iter_partitions(self, node_dir_path: &mut PathBuf) -> Vec<PartitionInfo> {
        let mut res = vec![];
        let mut relative_path = PathBuf::new();
        for ks in self.keyspaces {
            node_dir_path.push(&ks.name);
            relative_path.push(ks.name);
            let rf = get_rf(get_metadata(node_dir_path).unwrap());
            for table in ks.tables {
                node_dir_path.push(&table.name);
                relative_path.push(table.name);
                let mut partition = parse_file(node_dir_path, PartitionInfo::build).unwrap();
                for pt in &mut partition {
                    pt.set_rf(rf);
                    pt.set_relative_path(&relative_path);
                }
                res.extend(partition);
                node_dir_path.pop();
                relative_path.pop();
            }
            node_dir_path.pop();
            relative_path.pop();
        }
        res
    }
    pub fn create(self, node_dir_path: &mut PathBuf) {
        debug("CREANDO SCHEMA EN DISCO");
        for ks in self.keyspaces {
            node_dir_path.push(ks.name);
            fs::create_dir_all(&node_dir_path).unwrap();
            DataBaseSchema::write_metadata_file(ks.metadata, node_dir_path);
            for table in ks.tables {
                node_dir_path.push(table.name);
                fs::create_dir_all(&node_dir_path).unwrap();
                DataBaseSchema::write_metadata_file(table.metadata, node_dir_path);
                node_dir_path.pop();
            }
            node_dir_path.pop();
        }
        if let Some(auth) = self.system_auth {
            node_dir_path.push("system_auth");
            fs::create_dir_all(&node_dir_path).unwrap();
            DataBaseSchema::write_metadata_file(auth.metadata, node_dir_path);
            node_dir_path.push("roles");
            fs::create_dir_all(&node_dir_path).unwrap();
            DataBaseSchema::write_metadata_file(auth.role_metadata, node_dir_path);
            node_dir_path.pop();
            node_dir_path.pop();
            for mut user in auth.users {
                user.set_relative_path(&PathBuf::from("system_auth/roles"));
                user.create_partition(node_dir_path);
            }
        }
    }

    fn write_metadata_file(metadata: Vec<Vec<String>>, output_path: &mut PathBuf) {
        output_path.push("metadata");
        output_path.set_extension("csv");
        write_file(output_path, metadata);
        output_path.pop();
        output_path.set_extension("");
    }
}

impl SystemAuth {
    fn from(path: &mut PathBuf) -> Option<SystemAuth> {
        path.push("system_auth");
        if !path.exists() {
            path.pop();
            return None;
        }
        let metadata = get_metadata(path).unwrap(); // system_auth/metadata.csv
        path.push("roles");
        let users = parse_file(path, PartitionInfo::build).unwrap(); // system_auth/roles/{{users}}
        let role_metadata = get_metadata(path).unwrap(); // system_auth/roles/metadata.csv
        path.pop();
        path.pop();
        Some(SystemAuth {
            users,
            metadata,
            role_metadata,
        })
    }
}

impl KeyspaceMetadata {
    fn from(path: &mut PathBuf) -> KeyspaceMetadata {
        let tables: Vec<TableMetadata> = parse_dir(path, TableMetadata::from, |_| true).unwrap();
        let mt = get_metadata(path).unwrap();
        KeyspaceMetadata {
            tables,
            metadata: mt,
            name: path.file_name().unwrap().to_string_lossy().to_string(),
        }
    }
}

impl TableMetadata {
    fn from(path: &mut PathBuf) -> TableMetadata {
        let metadata = get_metadata(path).unwrap();
        TableMetadata {
            metadata,
            name: path.file_name().unwrap().to_string_lossy().to_string(),
        }
    }
}

impl Clone for TableMetadata {
    fn clone(&self) -> Self {
        Self {
            metadata: self.metadata.clone(),
            name: self.name.clone(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PartitionInfo {
    table_name: String,
    relative_path: PathBuf,
    rows: Vec<Vec<String>>,
    rf: i32,
}

impl PartitionInfo {
    pub fn name(&self) -> String {
        let mut tablename = PathBuf::from(&self.table_name);
        tablename.set_extension("");
        tablename.to_string_lossy().to_string()
    }
    pub fn get_rf(&self) -> i32 {
        self.rf
    }

    fn set_rf(&mut self, rf: i32) {
        self.rf = rf;
    }

    fn set_relative_path(&mut self, relative_path: &Path) {
        let mut path = relative_path.to_path_buf();
        path.push(&self.table_name);
        path.set_extension("csv");
        self.relative_path = path
    }

    pub fn get_relative_path(&self) -> PathBuf {
        self.relative_path.clone()
    }

    pub fn create_partition(self, node_data_path: &Path) {
        let mut path = node_data_path.to_path_buf();
        path.push(&self.relative_path);
        write_file(&path, self.rows);
    }

    fn build(path: &mut PathBuf) -> PartitionInfo {
        PartitionInfo {
            table_name: path.file_name().unwrap().to_string_lossy().to_string(),
            relative_path: path.clone(),
            rows: read_file(path),
            rf: 1,
        }
    }
}

pub fn get_metadata(path: &mut PathBuf) -> Result<Vec<Vec<String>>, ()> {
    path.push("metadata");
    path.set_extension("csv");
    let metadata = read_file(path);
    path.pop();
    path.set_extension("");
    Ok(metadata)
}

fn get_rf(metadata: Vec<Vec<String>>) -> i32 {
    let rf = metadata[0][1].to_string();
    rf.parse::<i32>().unwrap()
}

fn read_file(path: &PathBuf) -> Vec<Vec<String>> {
    let file = match File::open(path) {
        Ok(f) => f,
        Err(_) => return vec![],
    };
    let reader = BufReader::new(file);
    let lines = reader.lines();
    let mut res = Vec::new();
    for line in lines {
        match line {
            Ok(l) => {
                let col: Vec<String> = l.split(",").map(|s| s.to_string()).collect();
                res.push(col);
            }
            Err(_) => return vec![],
        }
    }
    res
}

fn write_file(path: &PathBuf, data: Vec<Vec<String>>) {
    debug(path.to_str().unwrap().to_string().as_str());
    let mut file = File::create(path).unwrap();
    for row in data {
        let line = row.join(",");
        writeln!(file, "{}", line).unwrap();
    }
}

pub fn parse_dir<F, S, C>(path: &PathBuf, mut function: F, mut compare: C) -> Result<Vec<S>, ()>
where
    F: FnMut(&mut PathBuf) -> S,
    C: FnMut(&mut PathBuf) -> bool,
{
    let mut res: Vec<S> = vec![];
    match fs::read_dir(path) {
        Ok(dirs) => {
            for result_dir in dirs.flatten() {
                let mut path = result_dir.path();
                if path.is_dir() && compare(&mut path) {
                    res.push(function(&mut path));
                }
            }
            Ok(res)
        }
        Err(e) => {
            println!("{:?}", e);
            println!("{:?}", path);
            Err(())
        }
    }
}

pub fn parse_file<F, S>(path: &PathBuf, mut function: F) -> Result<Vec<S>, ()>
where
    F: FnMut(&mut PathBuf) -> S,
{
    let mut res: Vec<S> = vec![];
    match fs::read_dir(path) {
        Ok(dirs) => {
            for result_dir in dirs.flatten() {
                let mut path = result_dir.path();
                if path.file_name().unwrap().to_string_lossy() != "metadata.csv" {
                    res.push(function(&mut path));
                }
            }
            Ok(res)
        }
        Err(e) => {
            println!("{:?}", e);
            println!("{:?}", path);
            Err(())
        }
    }
}

fn is_system_auth(path: &Path) -> bool {
    path.ends_with("system_auth")
}

#[cfg(test)]
mod test {
    use std::{fs, path::PathBuf};

    use crate::classes::schema::DataBaseSchema;

    #[test]
    fn test_schema() {
        let mut path = PathBuf::from("../data/node1/data_127.0.0.1:8080/");
        let schema = DataBaseSchema::from(&mut path);
        for ks in schema.keyspaces {
            println!("{:?}", ks);
            println!("----------------------------");
            for table in ks.tables {
                println!("{:?}\n", table);
            }
        }
    }

    #[test]
    fn test_create() {
        let temp_dir = PathBuf::from("./test_dir");
        let mut schema_dir = PathBuf::from("../data/node1/data_127.0.0.1:8080/");
        if temp_dir.exists() {
            fs::remove_dir_all(&temp_dir).unwrap();
        }
        fs::create_dir_all(&temp_dir).unwrap();

        let schema = DataBaseSchema::from(&mut schema_dir);

        schema.create(&mut temp_dir.clone());

        let metadata_path = temp_dir.join("airlines").join("metadata.csv");
        assert!(
            metadata_path.exists(),
            "El archivo de metadata para el keyspace no se ha creado."
        );

        let table_metadata_path = temp_dir
            .join("airlines")
            .join("aeropuerto")
            .join("metadata.csv");
        assert!(
            table_metadata_path.exists(),
            "El archivo de metadata para la tabla no se ha creado."
        );

        let table_metadata_path = temp_dir.join("airlines").join("vuelo").join("metadata.csv");
        assert!(
            table_metadata_path.exists(),
            "El archivo de metadata para la tabla no se ha creado."
        );

        fs::remove_dir_all(&temp_dir).unwrap();
    }
}
