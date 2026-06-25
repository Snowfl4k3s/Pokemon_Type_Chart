mod modules;

use modules::readcsv;
use modules::pokemon::pokemon;


fn main() {
    let result = readcsv::read_csv_to_vector("src/chart.csv".to_string());
    println!("Result: {:?}", result);
    
    let my_team = vec![
        pokemon::Pokemon::new(Some(pokemon::PokemonName::new("Charizard")), pokemon::PokemonType::FIRE, Some(pokemon::PokemonType::FLYING)),
        pokemon::Pokemon::new(Some(pokemon::PokemonName::new("Blastoise")), pokemon::PokemonType::WATER, None),
        pokemon::Pokemon::new(Some(pokemon::PokemonName::new("Venusaur")), pokemon::PokemonType::GRASS, Some(pokemon::PokemonType::POISON)),
    ];

    let opponent_team = vec![
        pokemon::Pokemon::new(Some(pokemon::PokemonName::new("Pikachu")), pokemon::PokemonType::ELECTRIC, None),
        pokemon::Pokemon::new(Some(pokemon::PokemonName::new("Gyarados")), pokemon::PokemonType::WATER, Some(pokemon::PokemonType::FLYING)),
        pokemon::Pokemon::new(Some(pokemon::PokemonName::new("Alakazam")), pokemon::PokemonType::PSYCHIC, None),
    ];

    let effectiveness_chart = result.unwrap();
    let team_effectiveness = pokemon::compare_teams(&my_team, &opponent_team, &effectiveness_chart);
    println!("Team Effectiveness: {:?}, {}", team_effectiveness, team_effectiveness.len());
}