//! They came from the registries of version 2 and are edited by hand since.
//! The `id` strings are the ones the save files use, so they stay in Portuguese.
#![allow(clippy::excessive_precision, clippy::approx_constant)]
#![cfg_attr(rustfmt, rustfmt_skip)]
use super::*;

/// Biome indices, as stored in `Grid::biome`.
pub mod biome {
    pub const DEEP_OCEAN: usize = 0; // oceano_profundo
    pub const OCEAN: usize = 1; // oceano
    pub const SHALLOWS: usize = 2; // raso
    pub const RIVER: usize = 3; // rio
    pub const LAKE: usize = 4; // lago
    pub const BEACH: usize = 5; // praia
    pub const DESERT: usize = 6; // deserto
    pub const SAVANNA: usize = 7; // savana
    pub const PLAINS: usize = 8; // planicie
    pub const FOREST: usize = 9; // floresta
    pub const JUNGLE: usize = 10; // selva
    pub const SWAMP: usize = 11; // pantano
    pub const TAIGA: usize = 12; // taiga
    pub const TUNDRA: usize = 13; // tundra
    pub const SNOW: usize = 14; // neve
    pub const MOUNTAIN: usize = 15; // montanha
    pub const PEAK: usize = 16; // pico
    pub const LAVA: usize = 17; // lava
    pub const ASHES: usize = 18; // cinzas
    pub const FERTILE_FIELD: usize = 19; // campo_fertil
    pub const MANGROVE: usize = 20; // mangue
    pub const OASIS: usize = 21; // oasis
    pub const CRACKED_EARTH: usize = 22; // terra_rachada
    pub const ICE: usize = 23; // gelo
    pub const VOLCANO: usize = 24; // vulcao
}
/// Species indices, as stored in `Creatures::species`.
pub mod species {
    pub const HUMAN: usize = 0; // humano
    pub const ELF: usize = 1; // elfo
    pub const DWARF: usize = 2; // anao
    pub const ORC: usize = 3; // orc
    pub const RABBIT: usize = 4; // coelho
    pub const SHEEP: usize = 5; // ovelha
    pub const DEER: usize = 6; // veado
    pub const BOAR: usize = 7; // javali
    pub const PENGUIN: usize = 8; // pinguim
    pub const WOLF: usize = 9; // lobo
    pub const FOX: usize = 10; // raposa
    pub const BEAR: usize = 11; // urso
    pub const TIGER: usize = 12; // tigre
    pub const SNAKE: usize = 13; // cobra
    pub const FISH: usize = 14; // peixe
    pub const SHARK: usize = 15; // tubarao
    pub const BIRD: usize = 16; // passaro
    pub const DRAGON: usize = 17; // dragao
    pub const GIANT_SPIDER: usize = 18; // aranha_gigante
    pub const ZOMBIE: usize = 19; // zumbi
    pub const HUMAN_ELF: usize = 20; // humano_elfo
    pub const HUMAN_DWARF: usize = 21; // humano_anao
    pub const HUMAN_ORC: usize = 22; // humano_orc
    pub const ELF_DWARF: usize = 23; // elfo_anao
    pub const ELF_ORC: usize = 24; // elfo_orc
    pub const DWARF_ORC: usize = 25; // anao_orc
}
/// Building indices. `Grid::building` stores this plus one.
pub mod building {
    pub const CAMPFIRE: usize = 0; // fogueira
    pub const HOUSE: usize = 1; // casa
    pub const GRANARY: usize = 2; // celeiro
    pub const FARM: usize = 3; // fazenda
    pub const WALL: usize = 4; // muralha
    pub const TOWER: usize = 5; // torre
    pub const CASTLE: usize = 6; // castelo
    pub const SAWMILL: usize = 7; // serraria
    pub const MINE: usize = 8; // mina
    pub const FORGE: usize = 9; // ferraria
    pub const MARKET: usize = 10; // mercado
    pub const TEMPLE: usize = 11; // templo
    pub const TOWN_HALL: usize = 12; // prefeitura
    pub const BANK: usize = 13; // banco
    pub const LIBRARY: usize = 14; // biblioteca
    pub const TAVERN: usize = 15; // taverna
    pub const BARRACKS: usize = 16; // quartel
    pub const WELL: usize = 17; // poco
    pub const WINDMILL: usize = 18; // moinho
    pub const PORT: usize = 19; // porto
    pub const VOLCANO: usize = 20; // vulcao
    pub const RUIN: usize = 21; // ruina
}
/// Equipment indices. The creature slots store this plus one.
pub mod equipment {
    pub const CLUB: usize = 0; // porrete
    pub const SPEAR: usize = 1; // lanca
    pub const SWORD: usize = 2; // espada
    pub const BOW: usize = 3; // arco
    pub const WAR_AXE: usize = 4; // machado
    pub const WOODEN_SHIELD: usize = 5; // escudo_madeira
    pub const IRON_SHIELD: usize = 6; // escudo_ferro
    pub const LEATHER: usize = 7; // couro
    pub const CHAINMAIL: usize = 8; // cota
    pub const PLATE: usize = 9; // placas
}
/// Resource indices. `Grid::resource` stores this plus one.
pub mod resource {
    pub const TREE: usize = 0; // arvore
    pub const JUNGLE_TREE: usize = 1; // arvore_selva
    pub const PINE: usize = 2; // pinheiro
    pub const SWAMP_TREE: usize = 3; // arvore_pantano
    pub const DEAD_TREE: usize = 4; // arvore_seca
    pub const BERRY_BUSH: usize = 5; // arbusto
    pub const PALM: usize = 6; // palmeira
    pub const CACTUS: usize = 7; // cacto
    pub const ROCK: usize = 8; // pedra
    pub const IRON: usize = 9; // ferro
    pub const COAL: usize = 10; // carvao
    pub const COPPER: usize = 11; // cobre
    pub const TIN: usize = 12; // estanho
    pub const GOLD: usize = 13; // ouro
    pub const GEM: usize = 14; // gema
}
/// Technology indices.
pub mod tech {
    pub const FIRE: usize = 0; // fogo
    pub const CHIPPED_STONE: usize = 1; // pedra_lascada
    pub const GATHERING: usize = 2; // coleta
    pub const HUNTING: usize = 3; // caca
    pub const SHELTER: usize = 4; // abrigo
    pub const AGRICULTURE: usize = 5; // agricultura
    pub const BASKETRY: usize = 6; // cestaria
    pub const BOW_AND_ARROW: usize = 7; // arco_e_flecha
    pub const CARPENTRY: usize = 8; // carpintaria
    pub const FERMENTATION: usize = 9; // fermentacao
    pub const MASONRY: usize = 10; // alvenaria
    pub const MILLING: usize = 11; // moagem
    pub const METALLURGY: usize = 12; // metalurgia
    pub const NAVIGATION: usize = 13; // navegacao
    pub const WRITING: usize = 14; // escrita
    pub const COINAGE: usize = 15; // moeda
    pub const STONECUTTING: usize = 16; // cantaria
    pub const STEEL: usize = 17; // aco
    pub const BANKING: usize = 18; // banca
}
/// Trait indices: the bit in `Creatures::traits`.
pub mod trait_ {
    pub const STRONG: usize = 0; // forte
    pub const PUNY: usize = 1; // franzino
    pub const AGILE: usize = 2; // agil
    pub const SLOW: usize = 3; // lento
    pub const FAT: usize = 4; // gordo
    pub const THIN: usize = 5; // magro
    pub const ROBUST: usize = 6; // robusto
    pub const SICKLY: usize = 7; // doentio
    pub const WISE: usize = 8; // sabio
    pub const FOOLISH: usize = 9; // tolo
    pub const GREEDY: usize = 10; // ganancioso
    pub const GENEROUS: usize = 11; // generoso
    pub const FEARLESS: usize = 12; // destemido
    pub const COWARD: usize = 13; // covarde
    pub const BEAUTIFUL: usize = 14; // belo
    pub const UGLY: usize = 15; // feio
    pub const FERTILE: usize = 16; // fertil
    pub const STERILE: usize = 17; // esteril
    pub const IMMORTAL: usize = 18; // imortal
}
/// Material indices, used by `Stock` and by the prices.
pub mod material {
    pub const FOOD: usize = 0; // comida
    pub const WOOD: usize = 1; // madeira
    pub const STONE: usize = 2; // pedra
    pub const IRON: usize = 3; // ferro
    pub const COAL: usize = 4; // carvao
    pub const COPPER: usize = 5; // cobre
    pub const TIN: usize = 6; // estanho
    pub const GOLD: usize = 7; // ouro
    pub const GEM: usize = 8; // gema
}

pub const MATERIAL_IDS: [&str; 9] = ["comida", "madeira", "pedra", "ferro", "carvao", "cobre", "estanho", "ouro", "gema"];
pub static MATERIAL_VALUE: [f64; 9] = [0.35, 0.5, 0.6, 2.2, 1.1, 1.6, 1.9, 1.0, 6.0];

pub static BIOMES: [Biome; 25] = [
    Biome { id: "oceano_profundo", color: [21, 44, 84], variation: 6, water: true, fertility: 0.15, flammable: 0.0, habitable: 0.0 },
    Biome { id: "oceano", color: [32, 72, 128], variation: 8, water: true, fertility: 0.3, flammable: 0.0, habitable: 0.0 },
    Biome { id: "raso", color: [58, 116, 176], variation: 10, water: true, fertility: 0.45, flammable: 0.0, habitable: 0.0 },
    Biome { id: "rio", color: [64, 124, 186], variation: 8, water: true, fertility: 0.6, flammable: 0.0, habitable: 0.0 },
    Biome { id: "lago", color: [52, 104, 162], variation: 5, water: true, fertility: 0.7, flammable: 0.0, habitable: 0.0 },
    Biome { id: "praia", color: [214, 197, 141], variation: 10, water: false, fertility: 0.15, flammable: 0.05, habitable: 0.35 },
    Biome { id: "deserto", color: [206, 178, 116], variation: 12, water: false, fertility: 0.06, flammable: 0.1, habitable: 0.15 },
    Biome { id: "savana", color: [155, 158, 82], variation: 12, water: false, fertility: 0.4, flammable: 0.8, habitable: 0.6 },
    Biome { id: "planicie", color: [104, 145, 72], variation: 12, water: false, fertility: 0.85, flammable: 0.5, habitable: 1.0 },
    Biome { id: "floresta", color: [62, 105, 56], variation: 12, water: false, fertility: 1.0, flammable: 0.9, habitable: 0.8 },
    Biome { id: "selva", color: [42, 92, 48], variation: 14, water: false, fertility: 1.0, flammable: 0.6, habitable: 0.45 },
    Biome { id: "pantano", color: [72, 88, 62], variation: 12, water: false, fertility: 0.75, flammable: 0.2, habitable: 0.25 },
    Biome { id: "taiga", color: [58, 92, 78], variation: 10, water: false, fertility: 0.6, flammable: 0.7, habitable: 0.55 },
    Biome { id: "tundra", color: [130, 138, 122], variation: 10, water: false, fertility: 0.25, flammable: 0.2, habitable: 0.3 },
    Biome { id: "neve", color: [226, 232, 238], variation: 8, water: false, fertility: 0.08, flammable: 0.05, habitable: 0.15 },
    Biome { id: "montanha", color: [118, 116, 116], variation: 12, water: false, fertility: 0.15, flammable: 0.1, habitable: 0.2 },
    Biome { id: "pico", color: [242, 244, 248], variation: 6, water: false, fertility: 0.0, flammable: 0.0, habitable: 0.0 },
    Biome { id: "lava", color: [206, 78, 30], variation: 20, water: false, fertility: 0.0, flammable: 0.0, habitable: 0.0 },
    Biome { id: "cinzas", color: [56, 50, 48], variation: 8, water: false, fertility: 0.35, flammable: 0.0, habitable: 0.4 },
    Biome { id: "campo_fertil", color: [86, 132, 62], variation: 12, water: false, fertility: 1.0, flammable: 0.55, habitable: 1.0 },
    Biome { id: "mangue", color: [58, 82, 66], variation: 12, water: false, fertility: 0.85, flammable: 0.25, habitable: 0.3 },
    Biome { id: "oasis", color: [96, 142, 96], variation: 12, water: false, fertility: 0.7, flammable: 0.3, habitable: 0.55 },
    Biome { id: "terra_rachada", color: [162, 116, 84], variation: 14, water: false, fertility: 0.05, flammable: 0.1, habitable: 0.1 },
    Biome { id: "gelo", color: [206, 224, 236], variation: 8, water: false, fertility: 0.0, flammable: 0.0, habitable: 0.05 },
    Biome { id: "vulcao", color: [74, 58, 56], variation: 14, water: false, fertility: 0.05, flammable: 0.4, habitable: 0.05 },
];
pub static BIOME_WATER: [u8; 25] = [1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
pub static BIOME_FERTILITY: [f32; 25] = [0.15000000596046448, 0.30000001192092896, 0.44999998807907104, 0.6000000238418579, 0.699999988079071, 0.15000000596046448, 0.05999999865889549, 0.4000000059604645, 0.8500000238418579, 1.0, 1.0, 0.75, 0.6000000238418579, 0.25, 0.07999999821186066, 0.15000000596046448, 0.0, 0.0, 0.3499999940395355, 1.0, 0.8500000238418579, 0.699999988079071, 0.05000000074505806, 0.0, 0.05000000074505806];
pub static BIOME_FLAMMABLE: [f32; 25] = [0.0, 0.0, 0.0, 0.0, 0.0, 0.05000000074505806, 0.10000000149011612, 0.800000011920929, 0.5, 0.8999999761581421, 0.6000000238418579, 0.20000000298023224, 0.699999988079071, 0.20000000298023224, 0.05000000074505806, 0.10000000149011612, 0.0, 0.0, 0.0, 0.550000011920929, 0.25, 0.30000001192092896, 0.10000000149011612, 0.0, 0.4000000059604645];
pub static BIOME_HABITABLE: [f32; 25] = [0.0, 0.0, 0.0, 0.0, 0.0, 0.3499999940395355, 0.15000000596046448, 0.6000000238418579, 1.0, 0.800000011920929, 0.44999998807907104, 0.25, 0.550000011920929, 0.30000001192092896, 0.15000000596046448, 0.20000000298023224, 0.0, 0.0, 0.4000000059604645, 1.0, 0.30000001192092896, 0.550000011920929, 0.10000000149011612, 0.05000000074505806, 0.05000000074505806];

pub static SPECIES: [Species; 26] = [
    Species { id: "humano", category: Category::Civilized, intelligent: true, brain: Brain::Intelligent, domain: Domain::Land, colors: [0xd9a066, 0x3f6ba8, 0x8f5b3a], build: [0.75, 1.05], size: 3, shape: None, speed: 0.055, max_life: 100.0, damage: 12.0, sight: 14.0, diet: Diet::Omnivore, prey: &[4, 6, 5, 7, 14], fears: &[], aggression: 0.35, longevity: [9000.0, 15000.0], child_wait: 1400.0, litter: [1, 2], biomes: &[8, 9, 7, 5], frequency: 1.0, hybrid: None, people: Some(People { realm_color: 0x4a7ec8, prefers_biomes: &[8, 7, 5], natality: 1.15, martial: 1.0, belligerence: 0.5, xenophobia: 0.35, hates: &[3] }) },
    Species { id: "elfo", category: Category::Civilized, intelligent: true, brain: Brain::Intelligent, domain: Domain::Land, colors: [0xe8d5a8, 0x4f9e5c, 0x9a8c60], build: [0.75, 1.15], size: 3, shape: None, speed: 0.065, max_life: 90.0, damage: 14.0, sight: 18.0, diet: Diet::Herbivore, prey: &[4, 6], fears: &[], aggression: 0.25, longevity: [16000.0, 26000.0], child_wait: 1500.0, litter: [1, 2], biomes: &[9, 10], frequency: 1.0, hybrid: None, people: Some(People { realm_color: 0x4fbf72, prefers_biomes: &[9, 10], natality: 1.1, martial: 1.05, belligerence: 0.3, xenophobia: 0.55, hates: &[3, 2] }) },
    Species { id: "anao", category: Category::Civilized, intelligent: true, brain: Brain::Intelligent, domain: Domain::Land, colors: [0xc98f5e, 0x9b4b3a, 0x6d4630], build: [0.7, 0.9], size: 3, shape: None, speed: 0.045, max_life: 130.0, damage: 16.0, sight: 11.0, diet: Diet::Omnivore, prey: &[4, 7], fears: &[], aggression: 0.4, longevity: [12000.0, 20000.0], child_wait: 2000.0, litter: [1, 2], biomes: &[15, 12, 13], frequency: 1.0, hybrid: None, people: Some(People { realm_color: 0xd2a24c, prefers_biomes: &[15, 12, 13], natality: 0.9, martial: 1.25, belligerence: 0.45, xenophobia: 0.5, hates: &[3, 1] }) },
    Species { id: "orc", category: Category::Civilized, intelligent: true, brain: Brain::Intelligent, domain: Domain::Land, colors: [0x7fa05a, 0x54341f, 0x4d6337], build: [0.9, 1.25], size: 4, shape: None, speed: 0.05, max_life: 145.0, damage: 20.0, sight: 12.0, diet: Diet::Carnivore, prey: &[4, 6, 5, 7, 0, 1, 2], fears: &[], aggression: 0.85, longevity: [7000.0, 12000.0], child_wait: 1300.0, litter: [1, 2], biomes: &[7, 11, 6, 10], frequency: 1.0, hybrid: None, people: Some(People { realm_color: 0xc4553f, prefers_biomes: &[7, 11, 10], natality: 1.15, martial: 1.18, belligerence: 0.9, xenophobia: 0.85, hates: &[0, 1, 2] }) },
    Species { id: "coelho", category: Category::Animal, intelligent: false, brain: Brain::Animal, domain: Domain::Land, colors: [0xd8cdbc, 0xf2ece2, 0x8d8477], build: [0.6, 0.5], size: 2, shape: None, speed: 0.075, max_life: 18.0, damage: 1.0, sight: 10.0, diet: Diet::Herbivore, prey: &[], fears: &[9, 10, 11, 12, 13, 0, 3, 18, 19], aggression: 0.0, longevity: [1400.0, 2400.0], child_wait: 300.0, litter: [2, 5], biomes: &[8, 9, 7], frequency: 3.4, hybrid: None, people: None },
    Species { id: "ovelha", category: Category::Animal, intelligent: false, brain: Brain::Animal, domain: Domain::Land, colors: [0xece7dd, 0x3a352f, 0xb3ada2], build: [0.85, 0.7], size: 3, shape: None, speed: 0.04, max_life: 40.0, damage: 1.0, sight: 8.0, diet: Diet::Herbivore, prey: &[], fears: &[9, 11, 12, 0, 3, 19], aggression: 0.0, longevity: [2400.0, 3800.0], child_wait: 400.0, litter: [1, 3], biomes: &[8, 7], frequency: 2.6, hybrid: None, people: None },
    Species { id: "veado", category: Category::Animal, intelligent: false, brain: Brain::Animal, domain: Domain::Land, colors: [0xa4703f, 0xe0cdb4, 0x6b4726], build: [0.9, 1.0], size: 3, shape: None, speed: 0.08, max_life: 45.0, damage: 3.0, sight: 14.0, diet: Diet::Herbivore, prey: &[], fears: &[9, 11, 12, 0, 1, 3, 19], aggression: 0.0, longevity: [2600.0, 4200.0], child_wait: 380.0, litter: [1, 3], biomes: &[9, 8, 12], frequency: 3.2, hybrid: None, people: None },
    Species { id: "javali", category: Category::Animal, intelligent: false, brain: Brain::Animal, domain: Domain::Land, colors: [0x5c4634, 0x2f2620, 0x3d2f24], build: [1.0, 0.7], size: 3, shape: None, speed: 0.055, max_life: 60.0, damage: 10.0, sight: 9.0, diet: Diet::Omnivore, prey: &[4], fears: &[11, 12], aggression: 0.45, longevity: [2200.0, 3600.0], child_wait: 600.0, litter: [2, 4], biomes: &[9, 10, 11], frequency: 1.5, hybrid: None, people: None },
    Species { id: "pinguim", category: Category::Animal, intelligent: false, brain: Brain::Animal, domain: Domain::Land, colors: [0x232830, 0xf0f2f5, 0xe0a020], build: [0.55, 0.75], size: 2, shape: None, speed: 0.035, max_life: 25.0, damage: 2.0, sight: 8.0, diet: Diet::Omnivore, prey: &[14], fears: &[11], aggression: 0.05, longevity: [2000.0, 3200.0], child_wait: 640.0, litter: [1, 2], biomes: &[14, 13], frequency: 1.4, hybrid: None, people: None },
    Species { id: "lobo", category: Category::Animal, intelligent: false, brain: Brain::Animal, domain: Domain::Land, colors: [0x6d7278, 0x3a3d42, 0x4b5057], build: [1.0, 0.7], size: 3, shape: None, speed: 0.085, max_life: 55.0, damage: 14.0, sight: 16.0, diet: Diet::Carnivore, prey: &[4, 5, 6, 8], fears: &[11], aggression: 0.8, longevity: [2600.0, 4200.0], child_wait: 760.0, litter: [1, 3], biomes: &[9, 12, 13], frequency: 1.0, hybrid: None, people: None },
    Species { id: "raposa", category: Category::Animal, intelligent: false, brain: Brain::Animal, domain: Domain::Land, colors: [0xc26a2e, 0xf0e6dc, 0x8c4a20], build: [0.85, 0.6], size: 2, shape: None, speed: 0.09, max_life: 28.0, damage: 7.0, sight: 13.0, diet: Diet::Carnivore, prey: &[4, 16], fears: &[9, 11], aggression: 0.6, longevity: [2000.0, 3200.0], child_wait: 470.0, litter: [1, 3], biomes: &[8, 9, 12], frequency: 1.1, hybrid: None, people: None },
    Species { id: "urso", category: Category::Animal, intelligent: false, brain: Brain::Animal, domain: Domain::Land, colors: [0x584231, 0x33271d, 0x3f3024], build: [1.3, 1.0], size: 4, shape: None, speed: 0.05, max_life: 130.0, damage: 26.0, sight: 13.0, diet: Diet::Omnivore, prey: &[4, 5, 6, 7, 9, 14, 8, 0, 1, 2, 3], fears: &[], aggression: 0.7, longevity: [3600.0, 5600.0], child_wait: 1150.0, litter: [1, 2], biomes: &[9, 12, 15], frequency: 0.6, hybrid: None, people: None },
    Species { id: "tigre", category: Category::Animal, intelligent: false, brain: Brain::Animal, domain: Domain::Land, colors: [0xd88a2c, 0x2a1c12, 0xa5641c], build: [1.3, 0.85], size: 4, shape: None, speed: 0.095, max_life: 105.0, damage: 30.0, sight: 17.0, diet: Diet::Carnivore, prey: &[6, 7, 5, 4, 0, 1, 3], fears: &[], aggression: 0.85, longevity: [3200.0, 5000.0], child_wait: 840.0, litter: [1, 2], biomes: &[10, 9], frequency: 0.5, hybrid: None, people: None },
    Species { id: "cobra", category: Category::Animal, intelligent: false, brain: Brain::Animal, domain: Domain::Land, colors: [0x6f8b3a, 0x2e3a18, 0x94ac54], build: [0.9, 0.4], size: 2, shape: None, speed: 0.045, max_life: 20.0, damage: 16.0, sight: 7.0, diet: Diet::Carnivore, prey: &[4, 16], fears: &[], aggression: 0.5, longevity: [1800.0, 3000.0], child_wait: 520.0, litter: [1, 3], biomes: &[6, 10, 7, 11], frequency: 1.2, hybrid: None, people: None },
    Species { id: "peixe", category: Category::Animal, intelligent: false, brain: Brain::Animal, domain: Domain::Water, colors: [0x8fc8d8, 0xe6f2f5, 0x4d8a9c], build: [0.7, 0.4], size: 2, shape: None, speed: 0.06, max_life: 10.0, damage: 0.0, sight: 8.0, diet: Diet::Herbivore, prey: &[], fears: &[15, 8], aggression: 0.0, longevity: [1100.0, 1900.0], child_wait: 620.0, litter: [1, 3], biomes: &[1, 2, 3], frequency: 2.8, hybrid: None, people: None },
    Species { id: "tubarao", category: Category::Animal, intelligent: false, brain: Brain::Animal, domain: Domain::Water, colors: [0x5a6b78, 0xe8eef2, 0x39454e], build: [1.4, 0.6], size: 4, shape: None, speed: 0.085, max_life: 95.0, damage: 28.0, sight: 16.0, diet: Diet::Carnivore, prey: &[14, 8], fears: &[], aggression: 0.85, longevity: [3000.0, 4800.0], child_wait: 700.0, litter: [1, 2], biomes: &[1, 0], frequency: 0.7, hybrid: None, people: None },
    Species { id: "passaro", category: Category::Animal, intelligent: false, brain: Brain::Animal, domain: Domain::Air, colors: [0x4d7fb8, 0xdfe8f0, 0x2f5480], build: [0.6, 0.5], size: 2, shape: None, speed: 0.11, max_life: 8.0, damage: 1.0, sight: 12.0, diet: Diet::Herbivore, prey: &[], fears: &[10, 13, 17], aggression: 0.0, longevity: [1100.0, 1800.0], child_wait: 650.0, litter: [1, 2], biomes: &[8, 9, 10, 7, 5], frequency: 1.5, hybrid: None, people: None },
    Species { id: "dragao", category: Category::Monster, intelligent: false, brain: Brain::Monster, domain: Domain::Air, colors: [0xa32f2f, 0xe08a3a, 0x5e1a1a], build: [2.6, 1.8], size: 6, shape: None, speed: 0.1, max_life: 900.0, damage: 90.0, sight: 26.0, diet: Diet::Carnivore, prey: &[0, 1, 2, 3, 5, 6, 7, 11, 12, 9], fears: &[], aggression: 1.0, longevity: [40000.0, 80000.0], child_wait: 12000.0, litter: [1, 1], biomes: &[15, 16], frequency: 0.0, hybrid: None, people: None },
    Species { id: "aranha_gigante", category: Category::Monster, intelligent: false, brain: Brain::Monster, domain: Domain::Land, colors: [0x3d2f42, 0x8f3f6a, 0x241a28], build: [1.0, 0.7], size: 4, shape: None, speed: 0.07, max_life: 120.0, damage: 34.0, sight: 15.0, diet: Diet::Carnivore, prey: &[0, 1, 2, 3, 4, 6, 5, 7], fears: &[], aggression: 1.0, longevity: [5000.0, 9000.0], child_wait: 1600.0, litter: [1, 3], biomes: &[10, 11, 9], frequency: 0.0, hybrid: None, people: None },
    Species { id: "zumbi", category: Category::Monster, intelligent: false, brain: Brain::Monster, domain: Domain::Land, colors: [0x6b8757, 0x3a4a2e, 0x8a5a4a], build: [0.75, 1.05], size: 3, shape: None, speed: 0.03, max_life: 70.0, damage: 18.0, sight: 11.0, diet: Diet::Carnivore, prey: &[0, 1, 2, 3, 5, 6, 4, 7], fears: &[], aggression: 1.0, longevity: [2600.0, 4200.0], child_wait: 1000000000.0, litter: [0, 0], biomes: &[], frequency: 0.0, hybrid: None, people: None },
    Species { id: "humano_elfo", category: Category::Civilized, intelligent: true, brain: Brain::Intelligent, domain: Domain::Land, colors: [0xe1bb87, 0x478582, 0x95744d], build: [0.75, 1.1], size: 3, shape: None, speed: 0.06, max_life: 95.0, damage: 13.0, sight: 16.0, diet: Diet::Omnivore, prey: &[4, 6, 5, 7, 14], fears: &[], aggression: 0.3, longevity: [12500.0, 20500.0], child_wait: 1450.0, litter: [1, 2], biomes: &[8, 9, 7, 5, 10], frequency: 0.0, hybrid: Some((0, 1)), people: Some(People { realm_color: 0x4d9f9d, prefers_biomes: &[8, 7, 5, 9, 10], natality: 1.125, martial: 1.025, belligerence: 0.4, xenophobia: 0.315, hates: &[3] }) },
    Species { id: "humano_anao", category: Category::Civilized, intelligent: true, brain: Brain::Intelligent, domain: Domain::Land, colors: [0xd19862, 0x6d5b71, 0x7e5135], build: [0.725, 0.9750000000000001], size: 3, shape: None, speed: 0.05, max_life: 115.0, damage: 14.0, sight: 13.0, diet: Diet::Omnivore, prey: &[4, 6, 5, 7, 14], fears: &[], aggression: 0.375, longevity: [10500.0, 17500.0], child_wait: 1700.0, litter: [1, 2], biomes: &[8, 9, 7, 5, 15, 12, 13], frequency: 0.0, hybrid: Some((0, 2)), people: Some(People { realm_color: 0x8e908a, prefers_biomes: &[8, 7, 5, 15, 12, 13], natality: 1.025, martial: 1.125, belligerence: 0.475, xenophobia: 0.2975, hates: &[3] }) },
    Species { id: "humano_orc", category: Category::Civilized, intelligent: true, brain: Brain::Intelligent, domain: Domain::Land, colors: [0xaca060, 0x4a5064, 0x6e5f39], build: [0.825, 1.15], size: 4, shape: None, speed: 0.052500000000000005, max_life: 123.0, damage: 16.0, sight: 13.0, diet: Diet::Omnivore, prey: &[4, 6, 5, 7, 14], fears: &[], aggression: 0.6, longevity: [8000.0, 13500.0], child_wait: 1350.0, litter: [1, 2], biomes: &[8, 9, 7, 5, 11, 6, 10], frequency: 0.0, hybrid: Some((0, 3)), people: Some(People { realm_color: 0x876a84, prefers_biomes: &[8, 7, 5, 11, 10], natality: 1.15, martial: 1.0899999999999999, belligerence: 0.7, xenophobia: 0.42, hates: &[] }) },
    Species { id: "elfo_anao", category: Category::Civilized, intelligent: true, brain: Brain::Intelligent, domain: Domain::Land, colors: [0xd9b283, 0x75754b, 0x846948], build: [0.725, 1.025], size: 3, shape: None, speed: 0.055, max_life: 110.0, damage: 15.0, sight: 15.0, diet: Diet::Omnivore, prey: &[4, 6, 7], fears: &[], aggression: 0.325, longevity: [14000.0, 23000.0], child_wait: 1750.0, litter: [1, 2], biomes: &[9, 10, 15, 12, 13], frequency: 0.0, hybrid: Some((1, 2)), people: Some(People { realm_color: 0x91b15f, prefers_biomes: &[9, 10, 15, 12, 13], natality: 1.0, martial: 1.15, belligerence: 0.375, xenophobia: 0.3675, hates: &[3] }) },
    Species { id: "elfo_orc", category: Category::Civilized, intelligent: true, brain: Brain::Intelligent, domain: Domain::Land, colors: [0xb4bb81, 0x52693e, 0x74784c], build: [0.825, 1.2], size: 4, shape: None, speed: 0.0575, max_life: 118.0, damage: 17.0, sight: 15.0, diet: Diet::Omnivore, prey: &[4, 6, 5, 7], fears: &[], aggression: 0.55, longevity: [11500.0, 19000.0], child_wait: 1400.0, litter: [1, 2], biomes: &[9, 10, 7, 11, 6], frequency: 0.0, hybrid: Some((1, 3)), people: Some(People { realm_color: 0x8a8a59, prefers_biomes: &[9, 10, 7, 11], natality: 1.125, martial: 1.115, belligerence: 0.6, xenophobia: 0.48999999999999994, hates: &[2] }) },
    Species { id: "anao_orc", category: Category::Civilized, intelligent: true, brain: Brain::Intelligent, domain: Domain::Land, colors: [0xa4985c, 0x78402d, 0x5d5534], build: [0.8, 1.075], size: 4, shape: None, speed: 0.0475, max_life: 138.0, damage: 18.0, sight: 12.0, diet: Diet::Omnivore, prey: &[4, 7, 6, 5], fears: &[], aggression: 0.625, longevity: [9500.0, 16000.0], child_wait: 1650.0, litter: [1, 2], biomes: &[15, 12, 13, 7, 11, 6, 10], frequency: 0.0, hybrid: Some((2, 3)), people: Some(People { realm_color: 0xcb7c46, prefers_biomes: &[15, 12, 13, 7, 11, 10], natality: 1.025, martial: 1.2149999999999999, belligerence: 0.675, xenophobia: 0.4725, hates: &[1] }) },
];
pub static SP_SPEED: [f32; 26] = [0.054999999701976776, 0.06499999761581421, 0.04500000178813934, 0.05000000074505806, 0.07500000298023224, 0.03999999910593033, 0.07999999821186066, 0.054999999701976776, 0.03500000014901161, 0.08500000089406967, 0.09000000357627869, 0.05000000074505806, 0.0949999988079071, 0.04500000178813934, 0.05999999865889549, 0.08500000089406967, 0.10999999940395355, 0.10000000149011612, 0.07000000029802322, 0.029999999329447746, 0.05999999865889549, 0.05000000074505806, 0.05249999836087227, 0.054999999701976776, 0.057500001043081284, 0.04749999940395355];
pub static SP_LIFE: [f32; 26] = [100.0, 90.0, 130.0, 145.0, 18.0, 40.0, 45.0, 60.0, 25.0, 55.0, 28.0, 130.0, 105.0, 20.0, 10.0, 95.0, 8.0, 900.0, 120.0, 70.0, 95.0, 115.0, 123.0, 110.0, 118.0, 138.0];
pub static SP_DAMAGE: [f32; 26] = [12.0, 14.0, 16.0, 20.0, 1.0, 1.0, 3.0, 10.0, 2.0, 14.0, 7.0, 26.0, 30.0, 16.0, 0.0, 28.0, 1.0, 90.0, 34.0, 18.0, 13.0, 14.0, 16.0, 15.0, 17.0, 18.0];
pub static SP_SIGHT: [f32; 26] = [14.0, 18.0, 11.0, 12.0, 10.0, 8.0, 14.0, 9.0, 8.0, 16.0, 13.0, 13.0, 17.0, 7.0, 8.0, 16.0, 12.0, 26.0, 15.0, 11.0, 16.0, 13.0, 13.0, 15.0, 15.0, 12.0];
pub static SP_AGGRESSION: [f32; 26] = [0.3499999940395355, 0.25, 0.4000000059604645, 0.8500000238418579, 0.0, 0.0, 0.0, 0.44999998807907104, 0.05000000074505806, 0.800000011920929, 0.6000000238418579, 0.699999988079071, 0.8500000238418579, 0.5, 0.0, 0.8500000238418579, 0.0, 1.0, 1.0, 1.0, 0.30000001192092896, 0.375, 0.6000000238418579, 0.32499998807907104, 0.550000011920929, 0.625];
pub static SP_SIZE: [u8; 26] = [3, 3, 3, 4, 2, 3, 3, 3, 2, 3, 2, 4, 4, 2, 2, 4, 2, 6, 4, 3, 3, 3, 4, 3, 4, 4];
/// [width, height] of the drawing in tiles, flat: `[s * 2]` and `[s * 2 + 1]`.
pub static SP_BUILD: [f32; 52] = [0.75, 1.0499999523162842, 0.75, 1.149999976158142, 0.699999988079071, 0.8999999761581421, 0.8999999761581421, 1.25, 0.6000000238418579, 0.5, 0.8500000238418579, 0.699999988079071, 0.8999999761581421, 1.0, 1.0, 0.699999988079071, 0.550000011920929, 0.75, 1.0, 0.699999988079071, 0.8500000238418579, 0.6000000238418579, 1.2999999523162842, 1.0, 1.2999999523162842, 0.8500000238418579, 0.8999999761581421, 0.4000000059604645, 0.699999988079071, 0.4000000059604645, 1.399999976158142, 0.6000000238418579, 0.6000000238418579, 0.5, 2.5999999046325684, 1.7999999523162842, 1.0, 0.699999988079071, 0.75, 1.0499999523162842, 0.75, 1.100000023841858, 0.7250000238418579, 0.9750000238418579, 0.824999988079071, 1.149999976158142, 0.7250000238418579, 1.024999976158142, 0.824999988079071, 1.2000000476837158, 0.800000011920929, 1.0750000476837158];
pub static SP_CHILD_WAIT: [f32; 26] = [1400.0, 1500.0, 2000.0, 1300.0, 300.0, 400.0, 380.0, 600.0, 640.0, 760.0, 470.0, 1150.0, 840.0, 520.0, 620.0, 700.0, 650.0, 12000.0, 1600.0, 1000000000.0, 1450.0, 1700.0, 1350.0, 1750.0, 1400.0, 1650.0];
pub static SP_CIVILIZED: [u8; 26] = [1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1];
pub static SP_INTELLIGENT: [u8; 26] = [1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1];
pub static SP_MONSTER: [u8; 26] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 0, 0, 0, 0, 0, 0];
/// 0 land, 1 water, 2 air.
pub static SP_DOMAIN: [u8; 26] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 2, 2, 0, 0, 0, 0, 0, 0, 0, 0];
pub static SP_HERBIVORE: [u8; 26] = [1, 1, 1, 0, 1, 1, 1, 1, 1, 0, 0, 1, 0, 0, 1, 0, 1, 0, 0, 0, 1, 1, 1, 1, 1, 1];
pub static SP_NATALITY: [f32; 26] = [1.149999976158142, 1.100000023841858, 0.8999999761581421, 1.149999976158142, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.125, 1.024999976158142, 1.149999976158142, 1.0, 1.125, 1.024999976158142];
pub static SP_MARTIAL: [f32; 26] = [1.0, 1.0499999523162842, 1.25, 1.1799999475479126, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.024999976158142, 1.125, 1.090000033378601, 1.149999976158142, 1.1150000095367432, 1.215000033378601];
pub static SP_CROWDING: [f32; 26] = [30.0, 30.0, 30.0, 30.0, 22.0, 11.0, 13.0, 5.0, 8.0, 3.0, 3.0, 2.0, 2.0, 3.0, 26.0, 2.0, 7.0, 1.0, 4.0, 30.0, 30.0, 30.0, 30.0, 30.0, 30.0, 30.0];
pub static SP_XENOPHOBIA: [f32; 26] = [0.3499999940395355, 0.550000011920929, 0.5, 0.8500000238418579, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.3149999976158142, 0.29750001430511475, 0.41999998688697815, 0.3675000071525574, 0.49000000953674316, 0.4724999964237213];
pub static SP_HYBRID: [u8; 26] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1];
/// How fast hunger grows by diet. A carnivore eats seldom and a lot: at the herbivore pace
/// every specialist predator went extinct while the omnivores took the map.
pub static SP_METABOLISM: [f32; 26] = [0.7799999713897705, 1.0, 0.7799999713897705, 0.5, 1.0, 1.0, 1.0, 0.7799999713897705, 0.7799999713897705, 0.5, 0.5, 0.7799999713897705, 0.5, 0.5, 1.0, 0.5, 1.0, 0.5, 0.5, 0.5, 0.7799999713897705, 0.7799999713897705, 0.7799999713897705, 0.7799999713897705, 0.7799999713897705, 0.7799999713897705];
/// N×N: `[hunter * N + prey]` is 1 when the hunter eats the prey.
pub static SP_HUNTS: [u8; 676] = [0, 0, 0, 0, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 0, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 0, 1, 1, 1, 0, 1, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
/// N×N: `[who * N + of]` is 1 when "who" runs from "of".
pub static SP_FEARS: [u8; 676] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 1, 1, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 1, 0, 1, 1, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
/// N×N, symmetric: the mixed species born of two peoples, or -1.
pub static HYBRID_OF: [i16; 676] = [-1, 20, 21, 22, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 20, -1, 23, 24, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 21, 23, -1, 25, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 22, 24, 25, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1];
/// N×N, symmetric: how much two peoples hate each other, 0 to 1.
pub static PEOPLE_HATRED: [f32; 676] = [0.0, 0.2475000023841858, 0.23375000059604645, 0.7799999713897705, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.18287500739097595, 0.17806249856948853, 0.21175000071525574, 0.19731250405311584, 0.23100000619888306, 0.22618749737739563, 0.2475000023841858, 0.0, 0.7387499809265137, 0.8349999785423279, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.23787499964237213, 0.2330625057220459, 0.2667500078678131, 0.2523125112056732, 0.28600001335144043, 0.7311875224113464, 0.23375000059604645, 0.7387499809265137, 0.0, 0.8212500214576721, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.2241249978542328, 0.21931250393390656, 0.2529999911785126, 0.23856249451637268, 0.7222499847412109, 0.26743748784065247, 0.7799999713897705, 0.8349999785423279, 0.8212500214576721, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.7703750133514404, 0.7655624747276306, 0.3492499887943268, 0.7848125100135803, 0.3684999942779541, 0.3636874854564667, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.18287500739097595, 0.23787499964237213, 0.2241249978542328, 0.7703750133514404, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.16843749582767487, 0.20212499797344208, 0.18768750131130219, 0.2213750034570694, 0.21656249463558197, 0.17806249856948853, 0.2330625057220459, 0.21931250393390656, 0.7655624747276306, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.16843749582767487, 0.0, 0.19731250405311584, 0.18287500739097595, 0.21656249463558197, 0.21175000071525574, 0.21175000071525574, 0.2667500078678131, 0.2529999911785126, 0.3492499887943268, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.20212499797344208, 0.19731250405311584, 0.0, 0.21656249463558197, 0.2502500116825104, 0.24543750286102295, 0.19731250405311584, 0.2523125112056732, 0.23856249451637268, 0.7848125100135803, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.18768750131130219, 0.18287500739097595, 0.21656249463558197, 0.0, 0.2358125001192093, 0.23100000619888306, 0.23100000619888306, 0.28600001335144043, 0.7222499847412109, 0.3684999942779541, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.2213750034570694, 0.21656249463558197, 0.2502500116825104, 0.2358125001192093, 0.0, 0.26468750834465027, 0.22618749737739563, 0.7311875224113464, 0.26743748784065247, 0.3636874854564667, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.21656249463558197, 0.21175000071525574, 0.24543750286102295, 0.23100000619888306, 0.26468750834465027, 0.0];
pub static WILD_SPECIES: [usize; 13] = [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
pub static CIVILIZED_SPECIES: [usize; 10] = [0, 1, 2, 3, 20, 21, 22, 23, 24, 25];
/// The peoples a world starts with: the civilized ones minus the mixed.
pub static FOUNDING_SPECIES: [usize; 4] = [0, 1, 2, 3];

pub static BUILD_MATERIALS: [BuildMaterial; 4] = [
    BuildMaterial { id: "palha", factor: 0.7, wood_cost: 0.6, stone_cost: 0.0 },
    BuildMaterial { id: "madeira", factor: 0.9, wood_cost: 1.0, stone_cost: 0.3 },
    BuildMaterial { id: "pedra", factor: 1.12, wood_cost: 0.7, stone_cost: 1.0 },
    BuildMaterial { id: "lavrada", factor: 1.35, wood_cost: 0.7, stone_cost: 1.5 },
];
pub static MAT_FACTOR: [f32; 4] = [0.699999988079071, 0.8999999761581421, 1.1200000047683716, 1.350000023841858];
pub static BUILDINGS: [Building; 22] = [
    Building { id: "fogueira", color: [188, 118, 60], wood_cost: 4.0, stone_cost: 0.0, shelters: 6, resistance: 6.0, min_level: 1, wood_bonus: None, ore_bonus: None, food_bonus: None, forge: None, trade: false, morale: None, max: Some(10), footprint: [1, 1], sprite: [1.4, 1.3], sows_around: None, on_mountain: false, natural: false, needs_water: false, landmark: false, beds: 6, min_material: 0 },
    Building { id: "casa", color: [150, 96, 62], wood_cost: 10.0, stone_cost: 0.0, shelters: 9, resistance: 20.0, min_level: 1, wood_bonus: None, ore_bonus: None, food_bonus: None, forge: None, trade: false, morale: None, max: None, footprint: [2, 2], sprite: [3.0, 3.6], sows_around: None, on_mountain: false, natural: false, needs_water: false, landmark: false, beds: 6, min_material: 0 },
    Building { id: "celeiro", color: [176, 138, 74], wood_cost: 18.0, stone_cost: 4.0, shelters: 0, resistance: 25.0, min_level: 1, wood_bonus: None, ore_bonus: None, food_bonus: None, forge: None, trade: false, morale: None, max: None, footprint: [3, 2], sprite: [3.0, 2.6], sows_around: None, on_mountain: false, natural: false, needs_water: false, landmark: false, beds: 0, min_material: 0 },
    Building { id: "fazenda", color: [190, 176, 88], wood_cost: 8.0, stone_cost: 0.0, shelters: 0, resistance: 10.0, min_level: 1, wood_bonus: None, ore_bonus: None, food_bonus: None, forge: None, trade: false, morale: None, max: None, footprint: [2, 2], sprite: [2.0, 0.9], sows_around: None, on_mountain: false, natural: false, needs_water: false, landmark: false, beds: 0, min_material: 0 },
    Building { id: "muralha", color: [128, 124, 118], wood_cost: 4.0, stone_cost: 16.0, shelters: 0, resistance: 90.0, min_level: 2, wood_bonus: None, ore_bonus: None, food_bonus: None, forge: None, trade: false, morale: None, max: None, footprint: [1, 1], sprite: [1.0, 1.6], sows_around: None, on_mountain: false, natural: false, needs_water: false, landmark: false, beds: 0, min_material: 2 },
    Building { id: "torre", color: [106, 102, 98], wood_cost: 10.0, stone_cost: 24.0, shelters: 2, resistance: 70.0, min_level: 2, wood_bonus: None, ore_bonus: None, food_bonus: None, forge: None, trade: false, morale: None, max: None, footprint: [1, 1], sprite: [1.0, 3.2], sows_around: None, on_mountain: false, natural: false, needs_water: false, landmark: false, beds: 0, min_material: 2 },
    Building { id: "castelo", color: [92, 96, 108], wood_cost: 40.0, stone_cost: 80.0, shelters: 12, resistance: 160.0, min_level: 3, wood_bonus: None, ore_bonus: None, food_bonus: None, forge: None, trade: false, morale: None, max: None, footprint: [4, 3], sprite: [5.0, 5.0], sows_around: None, on_mountain: false, natural: false, needs_water: false, landmark: false, beds: 0, min_material: 3 },
    Building { id: "serraria", color: [138, 104, 60], wood_cost: 26.0, stone_cost: 6.0, shelters: 1, resistance: 30.0, min_level: 2, wood_bonus: Some(0.5), ore_bonus: None, food_bonus: None, forge: None, trade: false, morale: None, max: Some(3), footprint: [3, 2], sprite: [3.0, 2.6], sows_around: None, on_mountain: false, natural: false, needs_water: false, landmark: false, beds: 0, min_material: 1 },
    Building { id: "mina", color: [92, 86, 82], wood_cost: 22.0, stone_cost: 14.0, shelters: 1, resistance: 40.0, min_level: 2, wood_bonus: None, ore_bonus: Some(0.6), food_bonus: None, forge: None, trade: false, morale: None, max: Some(3), footprint: [2, 2], sprite: [2.0, 2.5], sows_around: None, on_mountain: true, natural: false, needs_water: false, landmark: false, beds: 0, min_material: 1 },
    Building { id: "ferraria", color: [110, 78, 66], wood_cost: 20.0, stone_cost: 20.0, shelters: 1, resistance: 45.0, min_level: 2, wood_bonus: None, ore_bonus: None, food_bonus: None, forge: Some(3), trade: false, morale: None, max: Some(2), footprint: [2, 2], sprite: [2.0, 2.5], sows_around: None, on_mountain: false, natural: false, needs_water: false, landmark: false, beds: 0, min_material: 2 },
    Building { id: "mercado", color: [186, 148, 78], wood_cost: 30.0, stone_cost: 10.0, shelters: 2, resistance: 25.0, min_level: 3, wood_bonus: None, ore_bonus: None, food_bonus: None, forge: None, trade: true, morale: None, max: Some(2), footprint: [3, 2], sprite: [3.0, 2.6], sows_around: None, on_mountain: false, natural: false, needs_water: false, landmark: false, beds: 0, min_material: 1 },
    Building { id: "templo", color: [206, 200, 186], wood_cost: 18.0, stone_cost: 22.0, shelters: 2, resistance: 60.0, min_level: 3, wood_bonus: None, ore_bonus: None, food_bonus: None, forge: None, trade: false, morale: Some(2.5), max: Some(2), footprint: [3, 3], sprite: [3.0, 4.0], sows_around: None, on_mountain: false, natural: false, needs_water: false, landmark: false, beds: 0, min_material: 3 },
    Building { id: "prefeitura", color: [190, 176, 150], wood_cost: 26.0, stone_cost: 26.0, shelters: 3, resistance: 110.0, min_level: 2, wood_bonus: None, ore_bonus: None, food_bonus: None, forge: None, trade: false, morale: None, max: Some(1), footprint: [2, 2], sprite: [3.0, 4.0], sows_around: None, on_mountain: false, natural: false, needs_water: false, landmark: true, beds: 0, min_material: 2 },
    Building { id: "banco", color: [176, 160, 96], wood_cost: 24.0, stone_cost: 38.0, shelters: 2, resistance: 120.0, min_level: 4, wood_bonus: None, ore_bonus: None, food_bonus: None, forge: None, trade: false, morale: None, max: Some(1), footprint: [2, 2], sprite: [3.0, 3.2], sows_around: None, on_mountain: false, natural: false, needs_water: false, landmark: true, beds: 0, min_material: 2 },
    Building { id: "biblioteca", color: [162, 140, 168], wood_cost: 26.0, stone_cost: 16.0, shelters: 2, resistance: 60.0, min_level: 3, wood_bonus: None, ore_bonus: None, food_bonus: None, forge: None, trade: false, morale: None, max: Some(1), footprint: [2, 2], sprite: [3.0, 3.2], sows_around: None, on_mountain: false, natural: false, needs_water: false, landmark: true, beds: 0, min_material: 2 },
    Building { id: "taverna", color: [160, 106, 62], wood_cost: 32.0, stone_cost: 10.0, shelters: 3, resistance: 40.0, min_level: 2, wood_bonus: None, ore_bonus: None, food_bonus: None, forge: None, trade: false, morale: None, max: Some(2), footprint: [2, 2], sprite: [3.0, 3.2], sows_around: None, on_mountain: false, natural: false, needs_water: false, landmark: true, beds: 0, min_material: 1 },
    Building { id: "quartel", color: [110, 104, 92], wood_cost: 22.0, stone_cost: 24.0, shelters: 4, resistance: 100.0, min_level: 2, wood_bonus: None, ore_bonus: None, food_bonus: None, forge: None, trade: false, morale: None, max: Some(2), footprint: [2, 2], sprite: [3.0, 3.2], sows_around: None, on_mountain: false, natural: false, needs_water: false, landmark: true, beds: 0, min_material: 2 },
    Building { id: "poco", color: [130, 128, 126], wood_cost: 6.0, stone_cost: 18.0, shelters: 0, resistance: 50.0, min_level: 2, wood_bonus: None, ore_bonus: None, food_bonus: None, forge: None, trade: false, morale: None, max: Some(2), footprint: [1, 1], sprite: [1.0, 1.6], sows_around: None, on_mountain: false, natural: false, needs_water: false, landmark: true, beds: 0, min_material: 2 },
    Building { id: "moinho", color: [196, 178, 140], wood_cost: 34.0, stone_cost: 12.0, shelters: 1, resistance: 35.0, min_level: 2, wood_bonus: None, ore_bonus: None, food_bonus: Some(0.45), forge: None, trade: false, morale: None, max: Some(3), footprint: [2, 2], sprite: [3.0, 4.6], sows_around: Some(3), on_mountain: false, natural: false, needs_water: false, landmark: false, beds: 0, min_material: 1 },
    Building { id: "porto", color: [124, 96, 62], wood_cost: 34.0, stone_cost: 12.0, shelters: 2, resistance: 70.0, min_level: 2, wood_bonus: None, ore_bonus: None, food_bonus: None, forge: None, trade: false, morale: None, max: Some(1), footprint: [4, 3], sprite: [5.0, 3.4], sows_around: None, on_mountain: false, natural: false, needs_water: true, landmark: false, beds: 0, min_material: 1 },
    Building { id: "vulcao", color: [86, 62, 58], wood_cost: 0.0, stone_cost: 0.0, shelters: 0, resistance: 9999.0, min_level: 99, wood_bonus: None, ore_bonus: None, food_bonus: None, forge: None, trade: false, morale: None, max: None, footprint: [1, 1], sprite: [4.5, 3.2], sows_around: None, on_mountain: true, natural: true, needs_water: false, landmark: false, beds: 0, min_material: 0 },
    Building { id: "ruina", color: [72, 66, 62], wood_cost: 0.0, stone_cost: 0.0, shelters: 0, resistance: 5.0, min_level: 99, wood_bonus: None, ore_bonus: None, food_bonus: None, forge: None, trade: false, morale: None, max: None, footprint: [1, 1], sprite: [1.0, 1.0], sows_around: None, on_mountain: false, natural: false, needs_water: false, landmark: false, beds: 0, min_material: 0 },
];
pub static BD_SHELTERS: [u8; 22] = [6, 9, 0, 0, 0, 2, 12, 1, 1, 1, 2, 2, 3, 2, 2, 3, 4, 0, 1, 2, 0, 0];
pub static BD_RESISTANCE: [f32; 22] = [6.0, 20.0, 25.0, 10.0, 90.0, 70.0, 160.0, 30.0, 40.0, 45.0, 25.0, 60.0, 110.0, 120.0, 60.0, 40.0, 100.0, 50.0, 35.0, 70.0, 9999.0, 5.0];
pub static BD_MAX: [i32; 22] = [10, 999, 999, 999, 999, 999, 999, 3, 3, 2, 2, 2, 1, 1, 1, 2, 2, 2, 3, 1, 999, 999];
pub static BD_FOOTPRINT: [u8; 44] = [1, 1, 2, 2, 3, 2, 2, 2, 1, 1, 1, 1, 4, 3, 3, 2, 2, 2, 2, 2, 3, 2, 3, 3, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 1, 1, 2, 2, 4, 3, 1, 1, 1, 1];
pub static BD_MOUNTAIN: [u8; 22] = [0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0];
pub static BD_NATURAL: [u8; 22] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0];
pub static BD_NEEDS_WATER: [u8; 22] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0];
pub static BD_BEDS: [u8; 22] = [6, 6, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
pub static BD_SPRITE: [f32; 44] = [1.399999976158142, 1.2999999523162842, 3.0, 3.5999999046325684, 3.0, 2.5999999046325684, 2.0, 0.8999999761581421, 1.0, 1.600000023841858, 1.0, 3.200000047683716, 5.0, 5.0, 3.0, 2.5999999046325684, 2.0, 2.5, 2.0, 2.5, 3.0, 2.5999999046325684, 3.0, 4.0, 3.0, 4.0, 3.0, 3.200000047683716, 3.0, 3.200000047683716, 3.0, 3.200000047683716, 3.0, 3.200000047683716, 1.0, 1.600000023841858, 3.0, 4.599999904632568, 5.0, 3.4000000953674316, 4.5, 3.200000047683716, 1.0, 1.0];
pub static BD_MIN_MATERIAL: [u8; 22] = [0, 0, 0, 0, 2, 2, 3, 1, 1, 2, 1, 3, 2, 2, 2, 1, 2, 2, 1, 1, 0, 0];
/// Technology that unlocks each building, or -1.
pub static BD_TECH: [i16; 22] = [0, 4, 6, 5, 10, 10, 16, 8, 12, 12, 15, 16, 14, 18, 14, 9, 17, 10, 11, 13, -1, -1];

pub static EQUIPMENT: [Equipment; 10] = [
    Equipment { id: "porrete", slot: Slot::Weapon, damage: 4.0, defense: 0.0, reach: 0.9, weight: 1.0, cost: &[(1, 6.0)], min_level: 1, color: 0x7a5a3a },
    Equipment { id: "lanca", slot: Slot::Weapon, damage: 9.0, defense: 0.0, reach: 1.5, weight: 0.98, cost: &[(1, 8.0), (3, 3.0)], min_level: 2, color: 0xb8bcc4 },
    Equipment { id: "espada", slot: Slot::Weapon, damage: 15.0, defense: 2.0, reach: 1.0, weight: 0.97, cost: &[(3, 10.0), (4, 4.0)], min_level: 2, color: 0xd8dde4 },
    Equipment { id: "arco", slot: Slot::Weapon, damage: 11.0, defense: 0.0, reach: 7.0, weight: 1.0, cost: &[(1, 12.0)], min_level: 2, color: 0x9a7040 },
    Equipment { id: "machado", slot: Slot::Weapon, damage: 21.0, defense: 0.0, reach: 1.0, weight: 0.93, cost: &[(3, 14.0), (1, 8.0), (4, 6.0)], min_level: 3, color: 0xc0c6cf },
    Equipment { id: "escudo_madeira", slot: Slot::Shield, damage: 0.0, defense: 4.0, reach: 0.0, weight: 0.98, cost: &[(1, 10.0)], min_level: 1, color: 0x8a6238 },
    Equipment { id: "escudo_ferro", slot: Slot::Shield, damage: 0.0, defense: 9.0, reach: 0.0, weight: 0.94, cost: &[(3, 12.0), (1, 4.0)], min_level: 3, color: 0xa8aeb8 },
    Equipment { id: "couro", slot: Slot::Armor, damage: 0.0, defense: 5.0, reach: 0.0, weight: 0.98, cost: &[(0, 14.0), (1, 4.0)], min_level: 1, color: 0x8c5a34 },
    Equipment { id: "cota", slot: Slot::Armor, damage: 0.0, defense: 12.0, reach: 0.0, weight: 0.92, cost: &[(3, 16.0), (4, 6.0)], min_level: 3, color: 0x9aa0aa },
    Equipment { id: "placas", slot: Slot::Armor, damage: 0.0, defense: 20.0, reach: 0.0, weight: 0.85, cost: &[(3, 28.0), (4, 12.0), (7, 4.0)], min_level: 4, color: 0xc4cad4 },
];
pub static EQ_DAMAGE: [f32; 10] = [4.0, 9.0, 15.0, 11.0, 21.0, 0.0, 0.0, 0.0, 0.0, 0.0];
pub static EQ_DEFENSE: [f32; 10] = [0.0, 0.0, 2.0, 0.0, 0.0, 4.0, 9.0, 5.0, 12.0, 20.0];
pub static EQ_REACH: [f32; 10] = [0.8999999761581421, 1.5, 1.0, 7.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0];
pub static EQ_WEIGHT: [f32; 10] = [1.0, 0.9800000190734863, 0.9700000286102295, 1.0, 0.9300000071525574, 0.9800000190734863, 0.9399999976158142, 0.9800000190734863, 0.9200000166893005, 0.8500000238418579];
pub static EQ_TECH: [i16; 10] = [1, 3, 12, 7, 17, 1, 12, 12, 17, 17];
/// Weakest to strongest.
pub static WEAPONS: [usize; 5] = [0, 1, 3, 2, 4];
/// Weakest to strongest.
pub static SHIELDS: [usize; 2] = [5, 6];
/// Weakest to strongest.
pub static ARMORS: [usize; 3] = [7, 8, 9];

pub static RESOURCES: [Resource; 15] = [
    Resource { id: "arvore", color: [46, 78, 42], yields: 1, per_harvest: 6.0, amount: 60, regrow: 0.0015, density: 0.17, footprint: [1, 1], sprite: [2.4, 3.4], flammable: true, min_level: 1 },
    Resource { id: "arvore_selva", color: [38, 72, 40], yields: 1, per_harvest: 7.0, amount: 70, regrow: 0.00175, density: 0.19, footprint: [1, 1], sprite: [2.6, 3.4], flammable: true, min_level: 1 },
    Resource { id: "pinheiro", color: [42, 74, 62], yields: 1, per_harvest: 6.0, amount: 55, regrow: 0.00125, density: 0.16, footprint: [1, 1], sprite: [1.8, 3.3], flammable: true, min_level: 1 },
    Resource { id: "arvore_pantano", color: [52, 72, 50], yields: 1, per_harvest: 5.0, amount: 45, regrow: 0.0015, density: 0.15, footprint: [1, 1], sprite: [1.8, 2.7], flammable: true, min_level: 1 },
    Resource { id: "arvore_seca", color: [96, 84, 60], yields: 1, per_harvest: 4.0, amount: 30, regrow: 0.0005, density: 0.05, footprint: [1, 1], sprite: [1.5, 2.1], flammable: true, min_level: 1 },
    Resource { id: "arbusto", color: [122, 62, 74], yields: 0, per_harvest: 5.0, amount: 28, regrow: 0.014, density: 0.13, footprint: [1, 1], sprite: [0.9, 0.9], flammable: true, min_level: 1 },
    Resource { id: "palmeira", color: [70, 112, 58], yields: 0, per_harvest: 5.0, amount: 34, regrow: 0.009, density: 0.1, footprint: [1, 1], sprite: [2.2, 2.8], flammable: true, min_level: 1 },
    Resource { id: "cacto", color: [78, 118, 66], yields: 0, per_harvest: 3.0, amount: 18, regrow: 0.006, density: 0.06, footprint: [1, 1], sprite: [0.9, 1.4], flammable: false, min_level: 1 },
    Resource { id: "pedra", color: [124, 122, 120], yields: 2, per_harvest: 7.0, amount: 90, regrow: 0.0, density: 0.007, footprint: [1, 1], sprite: [1.5, 0.9], flammable: false, min_level: 1 },
    Resource { id: "ferro", color: [150, 108, 92], yields: 3, per_harvest: 4.0, amount: 55, regrow: 0.0, density: 0.003, footprint: [1, 1], sprite: [1.5, 0.9], flammable: false, min_level: 2 },
    Resource { id: "carvao", color: [58, 56, 60], yields: 4, per_harvest: 5.0, amount: 50, regrow: 0.0, density: 0.0025, footprint: [1, 1], sprite: [1.5, 0.9], flammable: true, min_level: 2 },
    Resource { id: "cobre", color: [176, 116, 70], yields: 5, per_harvest: 5.0, amount: 48, regrow: 0.0, density: 0.0022, footprint: [1, 1], sprite: [1.5, 0.9], flammable: false, min_level: 1 },
    Resource { id: "estanho", color: [148, 156, 164], yields: 6, per_harvest: 4.0, amount: 40, regrow: 0.0, density: 0.002, footprint: [1, 1], sprite: [1.5, 0.9], flammable: false, min_level: 1 },
    Resource { id: "ouro", color: [198, 162, 62], yields: 7, per_harvest: 3.0, amount: 26, regrow: 0.0, density: 0.001, footprint: [1, 1], sprite: [1.5, 0.9], flammable: false, min_level: 3 },
    Resource { id: "gema", color: [126, 92, 186], yields: 8, per_harvest: 2.0, amount: 18, regrow: 0.0, density: 0.0005, footprint: [1, 1], sprite: [1.5, 0.9], flammable: false, min_level: 3 },
];
/// `[resource * BIOMES + biome]`: share of the tiles of that biome that get the resource. Used by the
/// generation and by the regrowth, so a palm is never born in the snow by copying its neighbor.
pub static RES_BIOME_DENSITY: [f32; 375] = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.050999999046325684, 0.17000000178813934, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.050999999046325684, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.1899999976158142, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.05700000002980232, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.1599999964237213, 0.04800000041723251, 0.04800000041723251, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.15000000596046448, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.05000000074505806, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.014999999664723873, 0.0, 0.0, 0.0, 0.014999999664723873, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.039000000804662704, 0.12999999523162842, 0.039000000804662704, 0.039000000804662704, 0.0, 0.039000000804662704, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.039000000804662704, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.10000000149011612, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.029999999329447746, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.05999999865889549, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.017999999225139618, 0.0, 0.0, 0.0, 0.007000000216066837, 0.007000000216066837, 0.007000000216066837, 0.007000000216066837, 0.007000000216066837, 0.007000000216066837, 0.007000000216066837, 0.007000000216066837, 0.007000000216066837, 0.007000000216066837, 0.007000000216066837, 0.007000000216066837, 0.007000000216066837, 0.014000000432133675, 0.0, 0.03500000014901161, 0.0, 0.007000000216066837, 0.007000000216066837, 0.007000000216066837, 0.007000000216066837, 0.007000000216066837, 0.020999999716877937, 0.0, 0.020999999716877937, 0.003000000026077032, 0.003000000026077032, 0.003000000026077032, 0.003000000026077032, 0.003000000026077032, 0.003000000026077032, 0.003000000026077032, 0.003000000026077032, 0.003000000026077032, 0.003000000026077032, 0.003000000026077032, 0.003000000026077032, 0.003000000026077032, 0.003000000026077032, 0.0, 0.017999999225139618, 0.0, 0.003000000026077032, 0.003000000026077032, 0.003000000026077032, 0.003000000026077032, 0.003000000026077032, 0.012000000104308128, 0.0, 0.003000000026077032, 0.0024999999441206455, 0.0024999999441206455, 0.0024999999441206455, 0.0024999999441206455, 0.0024999999441206455, 0.0024999999441206455, 0.0024999999441206455, 0.0024999999441206455, 0.0024999999441206455, 0.0024999999441206455, 0.0024999999441206455, 0.007499999832361937, 0.007499999832361937, 0.004999999888241291, 0.0, 0.012500000186264515, 0.0, 0.0024999999441206455, 0.0024999999441206455, 0.0024999999441206455, 0.0024999999441206455, 0.0024999999441206455, 0.0024999999441206455, 0.0, 0.0024999999441206455, 0.002199999988079071, 0.002199999988079071, 0.002199999988079071, 0.002199999988079071, 0.002199999988079071, 0.002199999988079071, 0.006599999964237213, 0.006599999964237213, 0.002199999988079071, 0.002199999988079071, 0.002199999988079071, 0.002199999988079071, 0.002199999988079071, 0.002199999988079071, 0.0, 0.010999999940395355, 0.0, 0.002199999988079071, 0.002199999988079071, 0.002199999988079071, 0.002199999988079071, 0.002199999988079071, 0.006599999964237213, 0.0, 0.002199999988079071, 0.0020000000949949026, 0.0020000000949949026, 0.0020000000949949026, 0.0020000000949949026, 0.0020000000949949026, 0.004000000189989805, 0.0020000000949949026, 0.0020000000949949026, 0.0020000000949949026, 0.0020000000949949026, 0.0020000000949949026, 0.0020000000949949026, 0.0020000000949949026, 0.006000000052154064, 0.0, 0.00800000037997961, 0.0, 0.0020000000949949026, 0.0020000000949949026, 0.0020000000949949026, 0.0020000000949949026, 0.0020000000949949026, 0.0020000000949949026, 0.0, 0.0020000000949949026, 0.0010000000474974513, 0.0010000000474974513, 0.0010000000474974513, 0.003000000026077032, 0.0010000000474974513, 0.0010000000474974513, 0.0010000000474974513, 0.0010000000474974513, 0.0010000000474974513, 0.0010000000474974513, 0.0010000000474974513, 0.0010000000474974513, 0.0010000000474974513, 0.0010000000474974513, 0.0, 0.006000000052154064, 0.0, 0.0010000000474974513, 0.0010000000474974513, 0.0010000000474974513, 0.0010000000474974513, 0.0010000000474974513, 0.0010000000474974513, 0.0, 0.004999999888241291, 0.0005000000237487257, 0.0005000000237487257, 0.0005000000237487257, 0.0005000000237487257, 0.0005000000237487257, 0.0005000000237487257, 0.0005000000237487257, 0.0005000000237487257, 0.0005000000237487257, 0.0005000000237487257, 0.0005000000237487257, 0.0005000000237487257, 0.0005000000237487257, 0.0005000000237487257, 0.0, 0.003000000026077032, 0.0, 0.0005000000237487257, 0.0005000000237487257, 0.0005000000237487257, 0.0005000000237487257, 0.0005000000237487257, 0.0005000000237487257, 0.0, 0.003000000026077032];
pub static RES_AMOUNT: [u8; 15] = [60, 70, 55, 45, 30, 28, 34, 18, 90, 55, 50, 48, 40, 26, 18];
pub static RES_REGROW: [f32; 15] = [0.001500000013038516, 0.0017500000540167093, 0.0012499999720603228, 0.001500000013038516, 0.0005000000237487257, 0.014000000432133675, 0.008999999612569809, 0.006000000052154064, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
pub static RES_PER_HARVEST: [f32; 15] = [6.0, 7.0, 6.0, 5.0, 4.0, 5.0, 5.0, 3.0, 7.0, 4.0, 5.0, 5.0, 4.0, 3.0, 2.0];
pub static RES_FLAMMABLE: [u8; 15] = [1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 1, 0, 0, 0, 0];
pub static RES_LEVEL: [u8; 15] = [1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 3, 3];
pub static RES_SPRITE: [f32; 30] = [2.4000000953674316, 3.4000000953674316, 2.5999999046325684, 3.4000000953674316, 1.7999999523162842, 3.299999952316284, 1.7999999523162842, 2.700000047683716, 1.5, 2.0999999046325684, 0.8999999761581421, 0.8999999761581421, 2.200000047683716, 2.799999952316284, 0.8999999761581421, 1.399999976158142, 1.5, 0.8999999761581421, 1.5, 0.8999999761581421, 1.5, 0.8999999761581421, 1.5, 0.8999999761581421, 1.5, 0.8999999761581421, 1.5, 0.8999999761581421, 1.5, 0.8999999761581421];
pub static RES_MATERIAL: [usize; 15] = [1, 1, 1, 1, 1, 0, 0, 0, 2, 3, 4, 5, 6, 7, 8];
pub static RES_FOOD: [u8; 15] = [0, 0, 0, 0, 0, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0];

pub static TECHS: [Tech; 19] = [
    Tech { id: "fogo", era: 0, cost: 0.0, requires: &[], unlocks_buildings: &[0], unlocks_equipment: &[], build_material: None },
    Tech { id: "pedra_lascada", era: 0, cost: 0.0, requires: &[], unlocks_buildings: &[], unlocks_equipment: &[0, 5], build_material: Some(0) },
    Tech { id: "coleta", era: 0, cost: 12.0, requires: &[0], unlocks_buildings: &[], unlocks_equipment: &[], build_material: None },
    Tech { id: "caca", era: 0, cost: 18.0, requires: &[1], unlocks_buildings: &[], unlocks_equipment: &[1], build_material: None },
    Tech { id: "abrigo", era: 1, cost: 26.0, requires: &[0], unlocks_buildings: &[1], unlocks_equipment: &[], build_material: None },
    Tech { id: "agricultura", era: 1, cost: 38.0, requires: &[2], unlocks_buildings: &[3], unlocks_equipment: &[], build_material: None },
    Tech { id: "cestaria", era: 1, cost: 48.0, requires: &[5], unlocks_buildings: &[2], unlocks_equipment: &[], build_material: None },
    Tech { id: "arco_e_flecha", era: 1, cost: 45.0, requires: &[3], unlocks_buildings: &[], unlocks_equipment: &[3], build_material: None },
    Tech { id: "carpintaria", era: 1, cost: 65.0, requires: &[4], unlocks_buildings: &[7], unlocks_equipment: &[], build_material: Some(1) },
    Tech { id: "fermentacao", era: 1, cost: 78.0, requires: &[5], unlocks_buildings: &[15], unlocks_equipment: &[], build_material: None },
    Tech { id: "alvenaria", era: 2, cost: 100.0, requires: &[8], unlocks_buildings: &[4, 5, 17], unlocks_equipment: &[], build_material: Some(2) },
    Tech { id: "moagem", era: 2, cost: 112.0, requires: &[8, 5], unlocks_buildings: &[18], unlocks_equipment: &[], build_material: None },
    Tech { id: "metalurgia", era: 2, cost: 120.0, requires: &[10], unlocks_buildings: &[8, 9], unlocks_equipment: &[2, 6, 7], build_material: None },
    Tech { id: "navegacao", era: 2, cost: 126.0, requires: &[8], unlocks_buildings: &[19], unlocks_equipment: &[], build_material: None },
    Tech { id: "escrita", era: 2, cost: 138.0, requires: &[9], unlocks_buildings: &[12, 14], unlocks_equipment: &[], build_material: None },
    Tech { id: "moeda", era: 2, cost: 105.0, requires: &[10], unlocks_buildings: &[10], unlocks_equipment: &[], build_material: None },
    Tech { id: "cantaria", era: 3, cost: 140.0, requires: &[10, 14], unlocks_buildings: &[6, 11], unlocks_equipment: &[], build_material: Some(3) },
    Tech { id: "aco", era: 3, cost: 160.0, requires: &[12], unlocks_buildings: &[16], unlocks_equipment: &[4, 8, 9], build_material: None },
    Tech { id: "banca", era: 3, cost: 180.0, requires: &[15], unlocks_buildings: &[13], unlocks_equipment: &[], build_material: None },
];
pub static STARTING_TECHS: [usize; 2] = [0, 1];
pub static TECH_ERA: [u8; 19] = [0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 3, 3, 3];
pub static TECH_COST: [f32; 19] = [0.0, 0.0, 12.0, 18.0, 26.0, 38.0, 48.0, 45.0, 65.0, 78.0, 100.0, 112.0, 120.0, 126.0, 138.0, 105.0, 140.0, 160.0, 180.0];

pub static TRAITS: [Trait; 19] = [
    Trait { id: "forte", weight: 10.0, immortal: false, fearless: false },
    Trait { id: "franzino", weight: 8.0, immortal: false, fearless: false },
    Trait { id: "agil", weight: 10.0, immortal: false, fearless: false },
    Trait { id: "lento", weight: 7.0, immortal: false, fearless: false },
    Trait { id: "gordo", weight: 8.0, immortal: false, fearless: false },
    Trait { id: "magro", weight: 8.0, immortal: false, fearless: false },
    Trait { id: "robusto", weight: 7.0, immortal: false, fearless: false },
    Trait { id: "doentio", weight: 6.0, immortal: false, fearless: false },
    Trait { id: "sabio", weight: 6.0, immortal: false, fearless: false },
    Trait { id: "tolo", weight: 6.0, immortal: false, fearless: false },
    Trait { id: "ganancioso", weight: 9.0, immortal: false, fearless: false },
    Trait { id: "generoso", weight: 7.0, immortal: false, fearless: false },
    Trait { id: "destemido", weight: 6.0, immortal: false, fearless: true },
    Trait { id: "covarde", weight: 6.0, immortal: false, fearless: false },
    Trait { id: "belo", weight: 8.0, immortal: false, fearless: false },
    Trait { id: "feio", weight: 7.0, immortal: false, fearless: false },
    Trait { id: "fertil", weight: 7.0, immortal: false, fearless: false },
    Trait { id: "esteril", weight: 5.0, immortal: false, fearless: false },
    Trait { id: "imortal", weight: 0.25, immortal: true, fearless: false },
];
pub static TRAIT_OPPOSITES: [u32; 19] = [2, 1, 8, 4, 32, 16, 128, 64, 512, 256, 2048, 1024, 8192, 4096, 32768, 16384, 131072, 65536, 0];
pub static TRAIT_WEIGHT: [f32; 19] = [10.0, 8.0, 10.0, 7.0, 8.0, 8.0, 7.0, 6.0, 6.0, 6.0, 9.0, 7.0, 6.0, 6.0, 8.0, 7.0, 7.0, 5.0, 0.25];
pub const TRAIT_WEIGHT_TOTAL: f64 = 131.25;
/// `[trait * FIELDS + Field]`: multipliers, 1 where the trait changes nothing.
pub static TRAIT_FACTOR: [f32; 190] = [1.1799999475479126, 1.399999976158142, 0.949999988079071, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.800000011920929, 0.6800000071525574, 1.0800000429153442, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.949999988079071, 1.3200000524520874, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.1200000047683716, 1.0, 0.7200000286102295, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.2200000286102295, 1.0, 0.8600000143051147, 1.0, 1.4500000476837158, 1.0, 1.0, 1.0, 1.0, 1.0, 0.8999999761581421, 1.0, 1.100000023841858, 1.0, 0.7200000286102295, 1.0, 1.0, 1.0, 1.0, 1.0, 1.1200000047683716, 1.0, 1.0, 1.399999976158142, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.8500000238418579, 1.0, 1.0, 0.6800000071525574, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.8999999761581421, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.4000000953674316, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.4000000059604645, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.7000000476837158, 0.7799999713897705, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.6499999761581421, 1.2799999713897705, 1.0, 1.0, 1.0, 1.1200000047683716, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.8500000238418579, 1.059999942779541, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0800000429153442, 1.0, 2.5999999046325684, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.3499999940395355, 1.0, 1.0, 1.0, 1.0, 1.0, 0.550000011920929, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1000000000.0, 1.0, 1.0, 1.0, 1.0, 1.25, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0];
pub const MASK_IMMORTAL: u32 = 262144;
pub const MASK_RARE: u32 = 262144;
pub const MASK_FEARLESS: u32 = 4096;
