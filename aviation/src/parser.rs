use native_protocol::builder::CQLValue;
use std::collections::HashMap;

pub fn parse_airports<T>(
    rows: Vec<Vec<CQLValue>>,
    convert: fn(String, String, String, f64, f64) -> T,
    airports: &mut HashMap<String, T>,
) -> Result<(), String> {
    for row in rows.into_iter() {
        let mut iter = row.iter();
        let continent = CQLValue::text(iter.next())?;
        let iata = CQLValue::text(iter.next())?;
        let name = CQLValue::text(iter.next())?;
        let latitude = CQLValue::double(iter.next())?;
        let longitude = CQLValue::double(iter.next())?;

        airports.insert(
            iata.clone(),
            convert(continent, iata, name, latitude, longitude),
        );
    }
    Ok(())
}
