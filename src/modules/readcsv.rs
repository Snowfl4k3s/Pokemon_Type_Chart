use csv;
use std::path::Path;

pub fn read_csv(filename:String) -> Result<(), csv::Error> {
    let reader = csv::Reader::from_path(Path::new(&filename));
    for result in reader?.records() {
        let record = result?;
        for field in &record {
            print!("{}, ", field);
        }
        println!();
    }
    Ok(())
}

pub fn read_pokemon_types(filename: String) -> Result<>, csv::Error> {
    let mut types = Vec::new();
    let reader = csv::Reader::from_path(Path::new(&filename))?;
    for result in reader.records() {
        let record = result?;
        let type_row: Vec<String> = record.iter().map(|s| s.to_string()).collect();
        types.push(type_row);
    }
    Ok(types)
}