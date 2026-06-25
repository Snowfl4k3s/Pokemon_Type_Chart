pub enum PokemonType {
    Normal,
    Fire,
    Water,
    Grass,
    Electric,
    Ice,
    Fighting,
    Poison,
    Ground,
    Flying,
    Psychic,
    Bug,
    Rock,
    Ghost,
    Dragon,
    Dark,
    Steel,
    Fairy
}

pub struct Pokemon{
    name: Option<String>,
    type1: PokemonType,
    type2: Option<PokemonType>,
}

fn compare_types(pokemon1:&Pokemon, pokemon2:&Pokemmon, chart:&Vec<i32>) -> f32 {
    for pokemon in &[pokemon1, pokemon2] {
        let type1_index = pokemon.type1 as usize;
        let type2_index = match &pokemon.type2 {
            Some(t) => *t as usize,
            None => 0,
        };
        let effectiveness = chart[type1_index] * chart[type2_index];
        println!("Effectiveness: {}", effectiveness);
    }

    1.0
}

pub compare_teams(team1: &[Pokemon], team2: &[Pokemon], chart:&Vec<i32>) -> [[i32; team1.len()]; team2.len()] {
    let mut result =  [[i32; team1.len()]; team2.len()];
    for (x, pokemon) in team1.iter().enumerate() {
        for (y, opponent) in team2.iter().enumerate(){
            result[x][y] = compare_types(pokemon, opponent, chart);
        }
    }
    result
}