/// Representa los booleanos que determinan el flujo de un mapa
///
/// Este struct se utiliza unicamente en la funcion get_map(), la cual precisa
/// multiples booleanos para determinar que el flujo del mapa sea correcto
///
/// # Atributos
///
/// * `left_sep` - Booleano que indica si ya hubo un separador izquierdo
/// * `right_sep` - Booleano que indica si ya hubo un separador derecho
/// * `comma` - Booleano que indica si el proximo caracter debe ser una coma
///
/// # Métodos
///
/// * `new` - Crea un nuevo MapBools con todos los valores en falso
/// * `is_both_seps` - Devuelve un booleano que indica si ya hubo un separador izquierdo y derecho
pub struct MapBools {
    pub left_sep: bool,
    pub right_sep: bool,
    pub comma: bool,
}

impl Default for MapBools {
    fn default() -> Self {
        Self::new()
    }
}

impl MapBools {
    pub fn new() -> Self {
        MapBools {
            left_sep: false,
            right_sep: false,
            comma: false,
        }
    }

    pub fn is_both_seps(&self) -> bool {
        self.left_sep && self.right_sep
    }
}

/// Representa los booleanos que determinan el flujo de la entrada
///
/// Este struct se utiliza unicamente en la funcion get_input(), la cual precisa
/// multiples booleanos para determinar que el flujo de la entrada sea correcto
///
/// # Atributos
///
/// * `left_par` - Booleano que indica si ya hubo un paréntesis izquierdo
/// * `right_par` - Booleano que indica si ya hubo un paréntesis derecho
/// * `end_command` - Booleano que indica si ya hubo un comando de terminación
/// * `comma` - Booleano que indica si el proximo caracter debe ser una coma
///
/// # Métodos
///
/// * `new` - Crea un nuevo InputBools con todos los valores en falso
/// * `is_both_pars` - Devuelve un booleano que indica si ya hubo un paréntesis izquierdo y derecho
pub struct InputBools {
    pub left_par: bool,
    pub right_par: bool,
    pub end_command: bool,
    pub comma: bool,
}

impl Default for InputBools {
    fn default() -> Self {
        Self::new()
    }
}

impl InputBools {
    /// Crea un nuevo InputBools con todos los valores en falso
    pub fn new() -> Self {
        InputBools {
            left_par: false,
            right_par: false,
            end_command: false,
            comma: false,
        }
    }

    /// Devuelve un booleano que indica si ya hubo un paréntesis izquierdo y derecho
    pub fn is_both_pars(&self) -> bool {
        self.left_par && self.right_par
    }
}

/// Representa los booleanos que determinan el flujo de un upsert
///
/// Este struct se utiliza unicamente en la funcion upsert(), la cual precisa
/// multiples booleanos para determinar que la insercion o actualizacion de los valores se realice de manera correcta
///
/// # Atributos
///
/// * `inserted` - Booleano que indica si se insertaron valores
/// * `updated` - Booleano que indica si se actualizaron valores
/// * `not_enough_values` - Booleano que indica si no se ingresaron suficientes valores como para insertar
///
/// # Métodos
///
/// * `new` - Crea un nuevo UpsertBools con todos los valores en falso
pub struct UpsertBools {
    pub inserted: bool,
    pub updated: bool,
}

impl Default for UpsertBools {
    fn default() -> Self {
        Self::new()
    }
}

impl UpsertBools {
    pub fn new() -> Self {
        UpsertBools {
            inserted: false,
            updated: false,
        }
    }
}
