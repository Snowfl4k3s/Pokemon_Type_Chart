pub enum PokemonType {
    NORMAL = 0,
    FIRE = 1,
    WATER = 2,
    ELEC = 3,
    GRASS = 4,
    ICE = 5,
    FIGHT = 6,
    POISON = 7,
    GROUND = 8,
    FLYIN = 9,
    PSY = 10,
    BUG = 11,
    ROCK = 12,
    GHOST = 13,
    DRAGON = 14,
    DARK = 15,
    STEEL = 16,
    FAIRY = 17
}

pub struct Pokemon{
    pub name: Option<String>,
    pub type1: PokemonType,
    pub type2: Option<PokemonType>,
}

fn compare_types(pokemon1:&Pokemon, pokemon2:&Pokemon, chart:&Vec<f32>) -> f32 {
    1.0
}

pub fn compare_teams(team1: &[Pokemon], team2: &[Pokemon], chart:&Vec<f32>) -> Vec<f32> {
    let mut result = Vec::new();
    for (x, pokemon) in team1.iter().enumerate() {
        for (y, opponent) in team2.iter().enumerate(){
            result.push(compare_types(pokemon, opponent, chart));
        }
    }
    result
}