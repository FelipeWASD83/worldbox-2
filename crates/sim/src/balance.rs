//! Every balance number in one place, apart from the logic: tuning the game should not mean hunting for
//! constants inside a system. The notes are the ones that cost a measurement to learn.

pub const AI_SLICES: usize = 4;
pub const AI_SLICES_MAX: usize = 12;

// ---- pathfinding
/// The search only runs when the straight line hits something, and it is still the dearest call in the game.
pub const PATHS_PER_TICK: i32 = 12;
pub const PATH_WINDOW: i32 = 28;
pub const PATH_NODES: i32 = 1200;
/// The second try, in the large window: enough to go around a gulf.
pub const PATH_NODES_LARGE: i32 = 9000;
pub const PATH_MOUNTAIN_COST: f64 = 1.9;
/// How fast one walks up a mountain, next to the plain. Agrees with what the path search charges for it.
pub const CLIMB_SPEED: f64 = 0.6;
pub const PATH_FAIL_WAIT: f64 = 200.0;

// ---- life
pub const HUNGER_PER_TICK: f64 = 0.055;
pub const HUNGER_BOTHERS: f64 = 45.0;
/// Higher than for animals on purpose: with a low bar, big villages swept the fauna off the map.
pub const HUNGER_TO_HUNT: f64 = 68.0;
/// So close to the plaza the fire keeps beasts off people, as long as the beast is less hungry than this.
pub const FIRE_KEEPS_OFF: f64 = 14.0;
pub const FIRE_FEARED_BELOW: f64 = 88.0;
/// How many places, each farther, an animal out of its land looks at to find the way back.
pub const WAY_HOME_LOOKS: i32 = 12;
/// How much better the pasture of its own land looks, and how often it mates out of there.
pub const HOME_GRASS: i32 = 80;
pub const MATING_AWAY: f64 = 0.15;
/// Above this the people drop work, chase and strolls and go home to eat.
pub const HUNGER_DROPS_ALL: f64 = 70.0;
/// Above this, and farther than this from home, they stop to eat what grows by the way.
pub const HUNGER_ON_THE_ROAD: f64 = 85.0;
pub const LONG_WAY_HOME: f64 = 20.0;
pub const HUNGER_CRITICAL: f64 = 100.0;
pub const HUNGER_DAMAGE: f64 = 0.09;
pub const HEAL_PER_TICK: f64 = 0.035;
pub const GRASS_SATES: f64 = 34.0;
pub const GRASS_EATEN: f64 = 52.0;
pub const FRUIT_PER_MEAL: f64 = 6.0;
pub const FRUIT_SATES: f64 = 62.0;
pub const MEAT_SATES: f64 = 88.0;

// ---- breeding and growth
pub const ADULT_FRACTION: f64 = 0.12;
pub const ELDER_FRACTION: f64 = 0.9;
pub const BREEDING_MAX_HUNGER: f64 = 55.0;
/// How much less each place in the works queue is worth. Near 1 the village picks almost at random;
/// near 0 it is a slave of the first urgency and never builds a town hall.
pub const QUEUE_DECAY: f64 = 0.72;
/// Chance of a thriving village attracting someone, per pass. Houses are the main way to grow; immigration
/// is the valve for the village that has none yet. Measured, not chosen.
pub const IMMIGRATION: f64 = 0.11;
/// The chance is divided by (1 + houses × this). With 3, births in houses stay ahead of arrivals (547 to
/// 443 over twelve seeds) and the share of each people is the most even.
pub const IMMIGRATION_FADES_PER_HOUSE: f64 = 3.0;
/// Chance of leaving work to look for a house and have a child. At 0.6 no people vanished in twelve seeds.
pub const FAMILY_WILL: f64 = 0.6;
pub const TIME_INDOORS: f64 = 110.0;
pub const MATE_DISTANCE: f64 = 1.4;
pub const LOCAL_CROWDING: f64 = 16.0;
pub const CROWDING_RADIUS: f64 = 6.0;

// ---- combat
pub const STRIKE_REACH: f64 = 0.9;
pub const STRIKE_WAIT: f64 = 14.0;
pub const WAR_BONUS: f64 = 1.25;
pub const FLEE_BELOW: f64 = 0.35;
/// A beast this near is a threat anywhere; farther, only while it prowls this far around the plaza.
pub const BEAST_TOO_CLOSE: f64 = 4.5;
pub const VILLAGE_WATCH: f64 = 14.0;

// ---- migration
pub const SPECIES_FLOOR: f64 = 25.0;
pub const MIGRATION_CHANCE: f64 = 0.5;
pub const REFOUNDING_CHANCE: f64 = 0.09;
/// Most of the land each resource family may cover: [wood, food, stone]. Without a cap the regrowth closes
/// every clearing and after some hours the map is a carpet of objects.
pub const GROUND_CAP: [f64; 3] = [0.18, 0.045, 0.03];
/// Shortened when rain arrived: between two slow censuses the fruit went over its cap.
pub const GROUND_CENSUS_INTERVAL: i64 = 240;

// ---- boats
pub const SHIPYARD_INTERVAL: i64 = 180;
pub const BOATS_PER_PORT: f64 = 3.0;
pub const WOOD_PER_BOAT: f64 = 16.0;
pub const FISHING_BOAT_SPEED: f64 = 0.05;
pub const SHIP_SPEED: f64 = 0.075;
pub const FISHING_RANGE: f64 = 34.0;
pub const PATROL_RANGE: f64 = 46.0;
pub const PATROL_LEGS: f64 = 4.0;
pub const CATCH_PER_STOP: f64 = 7.0;
pub const CATCH_PER_FISH: f64 = 9.0;
pub const BOAT_HOLD: f64 = 55.0;
pub const FISHING_WAIT: f64 = 60.0;
pub const PORT_WAIT: f64 = 120.0;
pub const POPULATION_TO_SAIL: f64 = 12.0;
pub const FOOD_TO_SAIL: f64 = 70.0;
pub const SAIL_CHANCE: f64 = 0.35;
pub const SHIP_SEATS: f64 = 8.0;
pub const CROSSING_MIN: f64 = 20.0;
pub const CROSSING_MAX: f64 = 130.0;
/// In a large world the sea is wider: this share of its width, when it is more than that.
pub const CROSSING_SHARE: f64 = 0.3;

// ---- politics
pub const POLITICS_INTERVAL: i64 = 120;
/// Edge of whoever holds the post when comparing fortunes; without it the office flickered between neighbors.
pub const OFFICE_BONUS: f64 = 0.15;
pub const GOVERNOR_SHARE: f64 = 0.35;
pub const TAX_DISGUST: f64 = 22.0;
pub const DYNASTY_SHOCK: f64 = 12.0;
pub const INHERITANCE: f64 = 0.25;
pub const WAGE_PER_LOAD: f64 = 0.35;

// ---- weather
pub const CLOUDS_PER_90K_TILES: f64 = 12.0;
pub const NEW_CLOUD_CHANCE: f64 = 0.06;
pub const RAIN_CLOUD_CHANCE: f64 = 0.42;
pub const CLOUD_RADIUS: [i32; 2] = [7, 18];
/// Ticks a cloud lasts, and how many it takes to open and to close.
pub const CLOUD_LIFE: [f64; 2] = [1400.0, 3600.0];
pub const CLOUD_FADE: f64 = 180.0;
/// At 0.018 a cloud took over fifteen minutes to cross the medium map and nobody saw a front arrive.
pub const WIND_SPEED: f64 = 0.06;
pub const WIND_INTERVAL: i64 = 240;
pub const WIND_TURN: f64 = 0.22;
pub const RAIN_INTERVAL: i64 = 6;
pub const GRASS_PER_RAIN: f64 = 7.0;
pub const SNOW_TEMPERATURE: f64 = 70.0;

// ---- seasons
/// How far the snow line climbs at midwinter. More becomes an ice age, less only shows at the foot of hills.
pub const WINTER_SNOW: f64 = 50.0;
pub const SNOW_STEP: f64 = 6.0;
/// Per season: spring, summer, autumn, winter. The mean of each row stays near 1 on purpose: seasons change
/// when things happen, not how much happens in a year.
pub const SEASON_FARMING: [f64; 4] = [1.0, 0.8, 1.6, 0.6];
pub const SEASON_VEGETATION: [f64; 4] = [1.6, 1.05, 0.85, 0.5];
pub const SEASON_MATING: [f64; 4] = [1.0, 0.7, 0.45, 0.2];
pub const SEASON_RAIN: [f64; 4] = [1.15, 0.6, 1.05, 1.2];
pub const SEASON_FIRE: [f64; 4] = [0.85, 1.45, 1.0, 0.5];
pub const FARMING_IN_SNOW: f64 = 0.4;
/// Small on purpose: the dry lightning that licks a savanna now and then, not a world in flames.
pub const SUMMER_FIRE_CHANCE: f64 = 0.22;
pub const SUMMER_FIRE_INTERVAL: i64 = 50;
pub const SUMMER_FIRE_TEMPERATURE: f64 = 150.0;
pub const SUMMER_FIRE_HUMIDITY: f64 = 120.0;

// ---- volcanoes
pub const ERUPTION_INTERVAL: i64 = 110;
pub const ERUPTION_CHANCE: f64 = 0.35;
pub const BOMBS_PER_ERUPTION: [i32; 2] = [3, 9];
pub const MAX_BOMBS: f64 = 300.0;
/// How many disasters of the player last at the same time.
pub const MAX_DISASTERS: usize = 160;
pub const BOMB_GRAVITY: f64 = 0.012;
pub const LAVA_COOL_INTERVAL: i64 = 40;
pub const LAVA_COOL_CHANCE: f64 = 0.05;
pub const BOMB_DAMAGE: f64 = 90.0;

// ---- ecology
/// Four times this closed every clearing in minutes and no village was ever seen clearing its woods.
pub const SPROUT_CHANCE: f64 = 0.007;
/// Water factor at which regrowth runs at full rate. Calibrated so the mean over fertile ground did not change
/// when water entered the sum: it moves where the woods come back, not how much.
pub const SPROUT_NEAR_WATER: f64 = 1.7;
pub const VEGETATION_GROWTH: f64 = 0.9;
/// Looks small, but there are eight neighbors and dozens of ticks: it still burns a whole forest.
pub const FIRE_SPREAD: f64 = 0.022;
pub const FIRE_DURATION: f64 = 40.0;
pub const RUINS_INTERVAL: i64 = 60;
pub const RUIN_CRUMBLE_CHANCE: f64 = 0.22;
pub const FIRE_DAMAGE: f64 = 2.2;
pub const LAVA_DAMAGE: f64 = 14.0;
pub const DROWNING_DAMAGE: f64 = 1.6;

// ---- civilization
pub const VILLAGE_CONSUMPTION: f64 = 0.032;
/// Hunger added per tick to everyone while the granary is empty. At 0.5, ten times the normal one, a village
/// died in two hundred ticks and there was no time for anybody to bring food.
pub const FAMINE_HUNGER: f64 = 0.06;
pub const GRANARY_REACH: f64 = 7.0;
pub const WORK_LOAD: f64 = 22.0;
pub const FOOD_PER_BIRTH: f64 = 130.0;
pub const WORK_RANGE: f64 = 24.0;
/// Raised when the regrowth of fruit was cut: a settled people lives on farming, not on what it finds.
pub const FARM_INCOME: f64 = 0.1;
/// Not zero: a level 1 village cannot build a mill yet and would starve waiting.
pub const FARMS_WITHOUT_MILL: f64 = 8.0;
/// Fields a mill holds around it.
pub const FARMS_PER_MILL: f64 = 14.0;
pub const WORKS_WAIT: f64 = 90.0;
/// One entry per level, like the other level tables: with one missing, level 5 is out of reach.
pub const LEVEL_UP_FOOD: [f64; 6] = [0.0, 60.0, 140.0, 260.0, 440.0, 700.0];
pub const LEVEL_UP_POPULATION: [f64; 6] = [0.0, 6.0, 13.0, 24.0, 40.0, 66.0];
/// Each cap must be above the population the next level asks for, or the village gets stuck.
pub const LEVEL_CAP: [f64; 6] = [0.0, 24.0, 44.0, 74.0, 115.0, 165.0];
/// Doubled once: a small territory does not cause expansion, it causes confetti.
pub const LEVEL_RADIUS: [i32; 6] = [0, 10, 17, 26, 36, 48];
pub const TILES_PER_EXPANSION: f64 = 26.0;
pub const FRINGE_MAX: f64 = 3000.0;
pub const COLONIZE_POPULATION: f64 = 20.0;
pub const COLONIZE_CHANCE: f64 = 0.008;
pub const COLONIZE_CHANCE_FULL: f64 = 0.22;
/// Must be more than two grown territories, or the colony is born inside its mother and suffocates.
pub const VILLAGE_DISTANCE: f64 = 36.0;
/// Pieces of wall in one work.
pub const WALL_STRETCH: usize = 8;
/// So few people are not a village: they move to the one next door.
pub const HANDFUL: i32 = 3;
pub const HANDFUL_AFTER: i64 = 1200;
/// How far villages look at each other: to move in, to join and to open a road.
pub const NEIGHBOR_RANGE: f64 = 78.0;
pub const BOND_CHANCE: f64 = 0.012;
pub const ROAD_CHANCE: f64 = 0.004;
/// A realm of one village below this population and past this age may join a larger one.
pub const JOINS_BELOW: i32 = 14;
pub const JOINS_AFTER: i64 = 1600;
pub const JOINED_LOYALTY: f32 = 58.0;
pub const DECLINE_CHANCE: f64 = 0.03;
/// Most tiles a shrinking village lets go in a pass.
pub const TILES_LEFT_PER_PASS: usize = 40;
pub const SOLDIER_FRACTION: f64 = 0.35;
pub const SOLDIER_FRACTION_TOTAL_WAR: f64 = 0.7;

/// The plaza and what is around it: whoever is here counts in the siege.
pub const SIEGE_RANGE: f64 = 10.0;
/// Fewest soldiers that can take a village, and how many for each one that defends it.
pub const SIEGE_MIN: f64 = 3.0;
pub const SIEGE_ADVANTAGE: f64 = 1.0;
/// How much a resident who is not a soldier is worth in the defense.
pub const CIVILIAN_DEFENDS: f64 = 0.2;
/// Morale lost per pass (20 ticks) with even strength, up to three times that.
pub const SIEGE_WEARS: f64 = 4.0;
pub const CONQUERED_MORALE: f64 = 45.0;
/// Above what makes a village rebel on the spot; from there it is up to the new lord.
pub const CONQUERED_LOYALTY: f32 = 42.0;

/// Every how many ticks, and how far, whoever lost the village looks for another.
pub const HOMELESS_INTERVAL: i64 = 100;
pub const HOMELESS_RANGE: f64 = 70.0;

// ---- professions
pub const PROFESSIONS_INTERVAL: i64 = 100;
/// Small shares: each home profession is one pair of hands less in the fields.
pub const BUILDER_SHARE: f64 = 0.1;
pub const SMITH_SHARE: f64 = 0.06;
pub const SMITHS_PER_FORGE: f64 = 2.0;
pub const MERCHANT_SHARE: f64 = 0.06;
pub const MERCHANTS_MAX: f64 = 4.0;
pub const SCHOLAR_SHARE: f64 = 0.06;
pub const SCHOLARS_PER_LIBRARY: f64 = 3.0;
pub const SKILL_BONUS: f64 = 0.5;
pub const SKILL_PER_LOAD: f64 = 0.1;
pub const SKILL_PER_PASS: f64 = 0.02;
pub const SKILL_KEPT_ON_CHANGE: f64 = 0.35;
/// The chance of being moved is 1 minus this × skill. Without it the average skill never passed 7%.
pub const PROFESSION_ATTACHMENT: f64 = 0.8;
pub const HASTE_PER_BUILDER: f64 = 0.12;
pub const DISCOUNT_PER_SMITH: f64 = 0.15;
pub const EXPORT_PER_MERCHANT: f64 = 0.06;
pub const KNOWLEDGE_PER_SCHOLAR: f64 = 0.35;
pub const BARRACKS_DAMAGE: f64 = 1.2;
pub const BARRACKS_TRAINING: f64 = 0.4;

// ---- genetics
/// Most hatred two peoples can have and still have children together. 0.35 allows human with elf and with
/// dwarf and locks out everything else.
pub const HATRED_TO_CROSS: f64 = 0.35;
pub const TRAIT_INHERITANCE: f64 = 0.45;
pub const TRAIT_INHERITANCE_BOTH: f64 = 0.82;
pub const MUTATION_CHANCE: f64 = 0.18;
/// The only door through which two peoples come to live together, and so the only origin of mixed children.
pub const FOREIGN_IMMIGRANT: f64 = 0.14;
pub const TRAIT_ON_ARRIVAL: f64 = 0.55;

// ---- knowledge and eras
pub const KNOWLEDGE_INTERVAL: i64 = 200;
/// Low on purpose: to leave the age of villages a realm must build landmarks.
pub const KNOWLEDGE_BASE: f64 = 1.6;
pub const KNOWLEDGE_PER_HEAD: f64 = 0.08;
/// Worth more than fifty inhabitants: it was the most expensive building with no use.
pub const KNOWLEDGE_PER_LIBRARY: f64 = 4.0;
pub const KNOWLEDGE_PER_TOWN_HALL: f64 = 1.5;
pub const KNOWLEDGE_PER_TEMPLE: f64 = 1.0;
pub const KNOWLEDGE_PER_TAVERN: f64 = 0.6;
/// At 1.7 the sages alone cut the time to the imperial age in half.
pub const KNOWLEDGE_PER_SAGE: f64 = 0.6;
pub const KNOWLEDGE_OF_WRITING: f64 = 1.3;

// ---- culture and clans
/// At 1 the war took half the village from work and houses stopped going up.
pub const CLAN_WEIGHT_ON_ARMY: f64 = 0.5;
pub const CLAN_WEIGHT_ON_TAX: f64 = 1.0;
pub const CULTURE_INTERVAL: i64 = 200;
/// Low on purpose: rebellion should come from a bad period, not from a bad instant.
pub const LOYALTY_TIDE: f64 = 0.18;
pub const LOYALTY_BASE: f64 = 52.0;
pub const LOYALTY_PLENTY: f64 = 16.0;
pub const LOYALTY_SUBMISSION: f64 = 24.0;
pub const LOYALTY_FOREIGN_GOVERNOR: f64 = 34.0;
pub const LOYALTY_FOREIGN_KING: f64 = 16.0;
pub const LOYALTY_WAR: f64 = 22.0;
pub const LOYALTY_HUNGER: f64 = 0.5;
pub const REBEL_BELOW: f64 = 28.0;
pub const JOIN_REBELLION_BELOW: f64 = 40.0;
pub const REBEL_MIN_AGE: f64 = 3000.0;
pub const REBEL_POPULATION: f64 = 6.0;
pub const REBELLION_RANGE: f64 = 70.0;
/// Without it the world has one clan per people and nobody to disagree with.
pub const NEW_CLAN_CHANCE: f64 = 0.35;

// ---- diplomatic fog
pub const CONTACT_INTERVAL: i64 = 30;
pub const REPORT_DISTANCE: f64 = 8.0;

// ---- diplomacy
pub const DIPLOMACY_INTERVAL: i64 = 300;
/// About a generation for a grudge at the ceiling to fade.
pub const GRUDGE_FADES: f64 = 1.5;
pub const HATRED_ON_RELATION: f64 = 2.2;
/// Counterweight of the border friction. Without it every pair with a common border drifted to -100 and no
/// alliance was ever signed.
pub const KINSHIP_AT_BORDER: f64 = 3.2;
/// Sum of motives that starts a war. No motive alone is usually enough; two or three are.
pub const CASUS_BELLI: f64 = 45.0;
/// Below 1 on purpose: if peace needed the motives at zero, a war of old hatred would never end.
pub const PEACE_FRACTION: f64 = 0.55;
/// Ten years. The chance of peace grows with the square of the weariness.
pub const WAR_WEARY_TICKS: f64 = 4000.0;
pub const WEARY_PEACE_CHANCE: f64 = 0.45;
/// Without it peace lasted one pass: the motive is still whole the minute after signing.
pub const TRUCE: f64 = 2600.0;
/// How much each open war makes another one dearer. Keeps the conflicts local.
pub const OPEN_FRONT_WEIGHT: f64 = 0.55;
pub const MOTIVE_BORDER: f64 = 22.0;
pub const MOTIVE_HATRED: f64 = 30.0;
pub const MOTIVE_ENMITY: f64 = 30.0;
pub const MOTIVE_GRUDGE: f64 = 28.0;
pub const MOTIVE_LAND: f64 = 18.0;
pub const MOTIVE_HUNGER: f64 = 16.0;
pub const MOTIVE_WEAKNESS: f64 = 16.0;
pub const MOTIVE_ALLY: f64 = 20.0;
pub const ALLIANCE_ABOVE: f64 = 38.0;
/// What fighting the same realm brings two others together, per pass.
pub const COMMON_ENEMY: f64 = 5.0;
pub const ALLIANCE_BREAKS_BELOW: f64 = 12.0;

// ---- trade
pub const TRADE_INTERVAL: i64 = 120;
pub const TRADE_LOT: f64 = 25.0;
pub const TRADE_RANGE: f64 = 120.0;
pub const TRADE_MARGIN: f64 = 1.25;
pub const FRIENDSHIP_PER_DEAL: f64 = 1.2;
pub const BANK_VAULT: f64 = 4.0;
pub const BANK_INTEREST: f64 = 0.012;
pub const TREASURY_INTEREST: f64 = 0.004;
pub const BANK_MARGIN: f64 = 1.08;
pub const WELL_IRRIGATION: f64 = 0.12;
pub const WELL_FIRE_BURNS_OUT: f64 = 3.0;
pub const WELL_FIRE_SPREAD: f64 = 0.4;
pub const EXPORT_SLACK: f64 = 1.6;
pub const EXPORT_PRICE: f64 = 0.7;
/// Step toward the target, the root of (buyers + 1) / (sellers + 1). The raw ratio jumped five times.
pub const PRICE_TIDE: f64 = 0.12;
pub const PRICE_MIN: f64 = 0.4;
pub const PRICE_MAX: f64 = 3.0;
pub const PRICE_UP_PER_DEAL: f64 = 1.03;
pub const PRICE_DOWN_PER_EXPORT: f64 = 0.985;
/// Negative on purpose: trade asks only that nobody is too angry to sit down.
pub const TRADE_RELATION: f64 = -20.0;
/// No longer the trigger, since the casus belli decides; still one of the motives and shown by the interface.
pub const WAR_BELOW: f64 = -45.0;
pub const PEACE_ABOVE: f64 = -15.0;
pub const FRICTION_DISTANCE: f64 = 34.0;
pub const BORDER_FRICTION: f64 = -4.0;
pub const NATURAL_APPROACH: f64 = 2.6;
