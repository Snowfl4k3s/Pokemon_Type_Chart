mod modules;

use modules::readcsv;
use modules::pokemon::pokemon;

fn main() {
    let result = readcsv::read_csv_to_vector("src/chart.csv".to_string());
    println!("Result: {:?}", result);
    
    let my_team: [pokemon::Pokemon; 6] = [
        pokemon::Pokemon { name: Some("Pikachu".to_string()), type1: pokemon::PokemonType::ELEC, type2: None },
        pokemon::Pokemon { name: Some("Charizard".to_string()), type1: pokemon::PokemonType::FIRE, type2: Some(pokemon::PokemonType::FLYIN) },
        pokemon::Pokemon { name: Some("Blastoise".to_string()), type1: pokemon::PokemonType::WATER, type2: None },
        pokemon::Pokemon { name: Some("Venusaur".to_string()), type1: pokemon::PokemonType::GRASS, type2: Some(pokemon::PokemonType::POISON) },
        pokemon::Pokemon { name: Some("Alakazam".to_string()), type1: pokemon::PokemonType::PSY, type2: None },
        pokemon::Pokemon { name: Some("Gengar".to_string()), type1: pokemon::PokemonType::GHOST, type2: Some(pokemon::PokemonType::POISON) },
    ];

    let opponent_team: [pokemon::Pokemon; 6] = [
        pokemon::Pokemon { name: Some("Gyarados".to_string()), type1: pokemon::PokemonType::WATER, type2: Some(pokemon::PokemonType::FLYIN) },
        pokemon::Pokemon { name: Some("Machamp".to_string()), type1: pokemon::PokemonType::FIGHT, type2: None },
        pokemon::Pokemon { name: Some("Jolteon".to_string()), type1: pokemon::PokemonType::ELEC, type2: None },
        pokemon::Pokemon { name: Some("Exeggutor".to_string()), type1: pokemon::PokemonType::GRASS, type2: Some(pokemon::PokemonType::PSY) },
        pokemon::Pokemon { name: Some("Steelix".to_string()), type1: pokemon::PokemonType::STEEL, type2: Some(pokemon::PokemonType::GROUND) },
        pokemon::Pokemon { name: Some("Dragonite".to_string()), type1: pokemon::PokemonType::DRAGON, type2: Some(pokemon::PokemonType::FLYIN) },
    ];

    let effectiveness_chart = result.unwrap();
    let team_effectiveness = pokemon::compare_teams(&my_team, &opponent_team, &effectiveness_chart);
    println!("Team Effectiveness: {:?}, {}", team_effectiveness, team_effectiveness.len());
}