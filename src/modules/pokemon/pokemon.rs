use std::mem;

#[derive(Copy)]
pub struct PokemonName {
    bytes: [u8; 24],
    len: usize,
}
impl PokemonName {
    pub fn new(name: &str) -> Self {
        let mut bytes = [0u8; 24];
        let len = name.len().min(24);
        bytes[..len].copy_from_slice(&name.as_bytes()[..len]);
        PokemonName { bytes, len }
    }

    pub fn as_str(&self) -> &str {
        std::str::from_utf8(&self.bytes[..self.len]).unwrap()
    }
}

impl Clone for PokemonName {
    fn clone(&self) -> Self {
        *self
    }
}

#[derive(Copy)]
pub enum PokemonType {
    NORMAL = 0,
    FIRE = 1,
    WATER = 2,
    ELECTRIC = 3,
    GRASS = 4,
    ICE = 5,
    FIGHT = 6,
    POISON = 7,
    GROUND = 8,
    FLYING = 9,
    PSYCHIC = 10,
    BUG = 11,
    ROCK = 12,
    GHOST = 13,
    DRAGON = 14,
    DARK = 15,
    STEEL = 16,
    FAIRY = 17
}
impl Clone for PokemonType {
    fn clone(&self) -> Self {
        *self
    }
}

#[derive(Copy)]
pub struct Pokemon {
    name: Option<PokemonName>,
    type1: PokemonType,        // Required - must have 1 type
    type2: Option<PokemonType>, // Optional - can have a 2nd type
}
impl Clone for Pokemon {
    fn clone(&self) -> Self {
        *self
    }
}

impl Pokemon {
    pub fn new(name: Option<PokemonName>, type1: PokemonType, type2: Option<PokemonType>) -> Self {
        Pokemon { name, type1, type2 }
    }
}

fn compare_types(pokemon1:&Pokemon, pokemon2:&Pokemon, chart:&Vec<f32>) -> f32 {

    if !pokemon1.type2.is_some() && !pokemon2.type2.is_some() { //both pokemon have only 1 type
        chart[pokemon1.type1 as usize * 18 + pokemon2.type1 as usize]
    }
    else if pokemon1.type2.is_some() && !pokemon2.type2.is_some(){ //pokemon1 has 2 types, pokemon2 has 1 type
        chart[pokemon1.type1 as usize * 18 + pokemon2.type1 as usize] * 
        chart[pokemon1.type2.unwrap() as usize * 18 + pokemon2.type1 as usize]
    }
    else if !pokemon1.type2.is_some() && pokemon2.type2.is_some(){ //pokemon1 has 1 type, pokemon2 has 2 types
        chart[pokemon1.type1 as usize * 18 + pokemon2.type1 as usize] * 
        chart[pokemon1.type1 as usize * 18 + pokemon2.type2.unwrap() as usize]
    }
    else {
        let index1 = pokemon1.type1 as usize * 18 + pokemon2.type1 as usize;
        let index2 = pokemon1.type1 as usize * 18 + pokemon2.type2.unwrap() as usize;
        let index3 = pokemon1.type2.unwrap() as usize * 18 + pokemon2.type1 as usize;
        let index4 = pokemon1.type2.unwrap() as usize * 18 + pokemon2.type2.unwrap() as usize;

        chart[index1] * chart[index2] * chart[index3] * chart[index4]
    }
    

}

pub fn compare_teams(my_team: &[Pokemon], opponent_team: &[Pokemon], chart:&Vec<f32>) -> Vec<f32> {
    let mut result = Vec::new();
    for pokemon in my_team{
        for opponent in opponent_team {
            result.push(compare_types(pokemon, opponent, chart));
        }
    }
    result
}