use native_protocol::Frame;
/// Enumerador de resultados para la ejecución del coordinador
pub enum CoordinatorResult {
    Use,
    SchemaChange(Frame),
    PartitionKeys(Vec<String>),
}
