/// Enumerador de consistencia de la consulta
#[derive(Debug, PartialEq, Clone)]
pub enum Consistency {
    One,
    Two,
    Three,
    Quorum,
    All,
    Invalid,
}

impl Consistency {
    pub fn new(consistency: &str) -> Consistency {
        match consistency.to_uppercase().as_str() {
            "ONE" => Consistency::One,
            "TWO" => Consistency::Two,
            "THREE" => Consistency::Three,
            "QUORUM" => Consistency::Quorum,
            "ALL" => Consistency::All,
            _ => Consistency::Invalid,
        }
    }
}
