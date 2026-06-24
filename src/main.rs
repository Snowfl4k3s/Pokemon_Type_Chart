mod modules;

use modules::readcsv;

fn main() {
    if let Err(e) = readcsv::read_csv("src/chart.csv".to_string()) {
        eprintln!("Error reading CSV file: {}", e);
    }
}