use csv;
use std::path::Path;

pub fn read_csv(filename:String) -> Result<(), csv::Error> {
    let reader = csv::Reader::from_path(Path::new(&filename));
    for result in reader?.records() {
        let record = result?;
        println!("Record: {:?}", record.len());
        for field in &record {
            print!("{}, ", field);
        }
        println!();
    }
    Ok(())
}

pub fn read_csv_to_vector(filename:String) -> Result<Vec<f32>,csv::Error> {
    let reader = csv::Reader::from_path(Path::new(&filename));
    let mut chart = Vec::new();
    for result in reader?.records() {
        let record = result?;
        println!("Record: {:?}", record.len());
        for field in &record {
            //print!("{}, ", field);
            chart.push(field.parse::<f32>().unwrap());
        }
        //println!();
    }
    Ok(chart)
}