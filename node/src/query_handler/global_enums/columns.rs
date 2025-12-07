use std::cmp::max;

use serde::{Deserialize, Serialize};

const NON_UPDATE: i64 = -1;

/// Clave primaria de una tabla
pub struct PrimaryKey {
    pub partition_key: Vec<String>,
    pub clustering_key: Vec<String>,
}

/// Enumerador que representa los tipos de columnas de una tabla
#[derive(Clone, PartialEq, Debug)]
pub enum ColType {
    PartitionKey,
    ClusteringColumn,
    Regular,
}

/// Estructura que representa los datos de una columna de una tabla
///
/// Incluye el nombre, el tipo de columna, el tipo de dato y el índice de la columna
#[derive(Clone, Debug)]
pub struct ColumnData {
    pub name: String,
    pub col_type: ColType,
    pub data_type: String,
    pub index: usize,
}

pub type Row = Vec<(ColumnData, Cell)>;

/// Estructura que representa una celda en una tabla
///
/// Incluye el valor (si tiene) y el timestamp de su última actualización
#[derive(Serialize, Deserialize, Debug)]
pub struct Cell {
    pub value: Option<String>,
    pub timestamp: i64,
}

impl Cell {
    pub fn new(value: String, timestamp: i64) -> Cell {
        Cell {
            value: Some(value),
            timestamp,
        }
    }

    pub fn new_empty(timestamp: i64) -> Cell {
        Cell {
            value: None,
            timestamp,
        }
    }

    pub fn default_cell() -> Cell {
        Cell {
            value: None,
            timestamp: 0,
        }
    }
}

impl Clone for Cell {
    fn clone(&self) -> Cell {
        Cell {
            value: self.value.clone(),
            timestamp: self.timestamp,
        }
    }
}

/// Estructura que representa un registro en una tabla
///
/// Incluye un vector de celdas, su última actualización y un indicador de si está borrada (y cuándo) o no
///
/// # Métodos
///
/// * `new` - Crea una nueva línea vacía
/// * `from_row` - Crea una nueva línea a partir de un registro
/// * `from_values` - Crea una nueva línea a partir de un vector de valores y un timestamp
/// * `from_cells` - Crea una nueva línea a partir de un vector de celdas
/// * `get_cells` - Retorna las celdas de la línea
/// * `add_cell` - Agrega una celda a la línea
/// * `get_cell` - Retorna una celda de la línea
/// * `get_cell_values` - Retorna el valor y el timestamp de una celda
/// * `get_values` - Retorna los valores de las celdas
/// * `abs_timestamps` - Convierte los timestamps negativos a positivos
/// * `kill` - Marca la línea como borrada
/// * `is_dead` - Retorna si la línea está borrada
/// * `time_of_death` - Retorna el timestamp de la línea
/// * `last_update` - Retorna el timestamp de la última actualización
#[derive(Serialize, Deserialize, Debug)]
pub struct Line {
    tombstone: Option<i64>,
    last_update: i64,
    cells: Vec<Cell>,
}

impl Clone for Line {
    fn clone(&self) -> Line {
        Line {
            tombstone: self.tombstone,
            cells: self.cells.clone(),
            last_update: self.last_update,
        }
    }
}

impl Default for Line {
    fn default() -> Self {
        Self::new()
    }
}

impl Line {
    pub fn new() -> Line {
        Line {
            cells: Vec::new(),
            tombstone: None,
            last_update: NON_UPDATE,
        }
    }

    pub fn from_row(row: &Row) -> Line {
        let mut cells = Vec::new();
        for (_, c) in row {
            cells.push(c.clone());
        }
        let last_update = cells
            .iter()
            .map(|c| c.timestamp)
            .max()
            .unwrap_or(NON_UPDATE);
        Line {
            cells,
            tombstone: None,
            last_update,
        }
    }

    pub fn from_values(
        values: Vec<Option<String>>,
        timestamp: i64,
        tombstone: Option<i64>,
    ) -> Line {
        let mut cells = Vec::new();
        for v in values {
            match v {
                Some(v) => cells.push(Cell::new(v, timestamp)),
                None => cells.push(Cell::new_empty(timestamp)),
            }
        }
        let last_update = cells
            .iter()
            .map(|c| c.timestamp)
            .max()
            .unwrap_or(NON_UPDATE);
        Line {
            cells,
            tombstone,
            last_update,
        }
    }

    pub fn from_cells(cells: Vec<Cell>, tombstone: Option<i64>) -> Self {
        let last_update = cells
            .iter()
            .map(|c| c.timestamp)
            .max()
            .unwrap_or(NON_UPDATE);
        Line {
            cells,
            tombstone,
            last_update,
        }
    }

    pub fn get_cells(&self) -> Vec<Cell> {
        self.cells.clone()
    }

    pub fn add_cell(&mut self, cell: Cell) {
        self.last_update = max(self.last_update, cell.timestamp);
        self.cells.push(cell);
    }

    pub fn get_cell(&self, index: usize) -> Option<&Cell> {
        self.cells.get(index)
    }

    pub fn get_cell_values(&self, index: usize) -> Option<(Option<String>, i64)> {
        self.cells
            .get(index)
            .map(|c| (c.value.clone(), c.timestamp))
    }

    pub fn get_values(&self) -> Vec<String> {
        self.cells
            .iter()
            .map(|c| match &c.value {
                Some(v) => v.clone(),
                None => String::from(""),
            })
            .collect()
    }

    pub fn abs_timestamps(&mut self) {
        self.cells.iter_mut().for_each(|c| {
            if c.timestamp < 0 {
                c.timestamp = -c.timestamp;
            }
        });
    }

    pub fn kill(&mut self, tombstone: i64) {
        self.tombstone = Some(tombstone);
        self.last_update = tombstone;
    }

    pub fn is_dead(&self) -> bool {
        self.tombstone.is_some()
    }

    pub fn time_of_death(&self) -> i64 {
        if let Some(i) = self.tombstone {
            return i;
        }
        -1
    }

    pub fn last_update(&self) -> i64 {
        self.last_update
    }
}

/// Estructura que se utiliza para almacenar los datos de una tabla y repararlos
///
/// Incluye las líneas de la tabla, la ruta del archivo, los índices de las claves primarias y los índices de las columnas por las que se ordena
///
/// # Métodos
///
/// * `new` - Crea una nueva estructura de datos de tabla
/// * `get_data` - Retorna las líneas de la tabla
/// * `set_data` - Setea las líneas de la tabla
/// * `get_indexes` - Retorna los índices de las claves primarias
/// * `get_order_by_indexes` - Retorna los índices de las columnas por las que se ordena
/// * `get_path` - Retorna la ruta del archivo
#[derive(Serialize, Deserialize, Debug)]
pub struct TableData {
    lines: Vec<Line>,
    path: String,
    primary_key_indexes: Vec<usize>,
    order_by: Vec<usize>,
    indexes_to_show: Vec<usize>,
}

impl Clone for TableData {
    fn clone(&self) -> Self {
        Self {
            lines: self.lines.clone(),
            path: self.path.clone(),
            primary_key_indexes: self.primary_key_indexes.clone(),
            order_by: self.order_by.clone(),
            indexes_to_show: self.indexes_to_show.clone(),
        }
    }
}

impl TableData {
    pub fn new(
        lines: Vec<Line>,
        path: String,
        primary_key_indexes: Vec<usize>,
        order_by: Vec<usize>,
        indexes_to_show: Vec<usize>,
    ) -> Self {
        TableData {
            lines,
            path,
            primary_key_indexes,
            order_by,
            indexes_to_show,
        }
    }

    pub fn get_data(&self) -> Vec<Line> {
        self.lines.clone()
    }

    pub fn set_data(&mut self, lines: Vec<Line>) {
        self.lines = lines
    }

    pub fn get_indexes(&self) -> Vec<usize> {
        self.primary_key_indexes.clone()
    }

    pub fn get_order_by_indexes(&self) -> Vec<usize> {
        self.order_by.clone()
    }

    pub fn get_path(&self) -> String {
        self.path.clone()
    }

    pub fn get_indexes_to_show(&self) -> Vec<usize> {
        self.indexes_to_show.clone()
    }
}
