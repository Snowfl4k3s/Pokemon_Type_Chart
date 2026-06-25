mod modules;

use modules::readcsv;

fn main() {
    let result = readcsv::read_csv_to_vector("src/chart.csv".to_string());
    println!("Result: {:?}", result);
    
}