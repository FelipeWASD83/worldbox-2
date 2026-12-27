//! Creature pool in parallel arrays. A creature is an index, never an object: that is what allows tens of
//! thousands of living things at once. A new attribute is one more line in `creatures!`.

/// What the creature is doing. Stored as a byte in `Creatures::state`.
pub mod state {
    pub const IDLE: u8 = 0;
    pub const WANDERING: u8 = 1;
    pub const SEEKING_FOOD: u8 = 2;
    pub const HUNTING: u8 = 3;
    pub const FLEEING: u8 = 4;
    pub const MATING: u8 = 5;
    pub const ATTACKING: u8 = 6;
    pub const RETURNING: u8 = 7;
    pub const WORKING: u8 = 8;
    pub const SLEEPING: u8 = 9;
}

/// Bits of `Creatures::marks`.
pub const MARK_SOLDIER: u8 = 1 << 0;
pub const MARK_SICK: u8 = 1 << 1;
pub const MARK_TAMED: u8 = 1 << 2;
pub const MARK_LEADER: u8 = 1 << 3;
/// The profession takes bits 4 to 6. Always read and write it through `Creatures::profession` and
/// `systems::professions::set_profession`, never by hand.
pub const PROFESSION_SHIFT: u8 = 4;
pub const PROFESSION_MASK: u8 = 7 << PROFESSION_SHIFT;

macro_rules! creatures {
    ($($(#[$doc:meta])* $name:ident: $ty:ty = $init:expr;)*) => {
        #[derive(Clone)]
        pub struct Creatures {
            pub capacity: usize,
            $($(#[$doc])* pub $name: Vec<$ty>,)*
            free: Vec<i32>,
            limit: usize,
            count: usize,
        }

        impl Creatures {
            pub fn new(capacity: usize) -> Self {
                Creatures {
                    capacity,
                    $($name: vec![$init; capacity],)*
                    free: Vec::with_capacity(capacity),
                    limit: 0,
                    count: 0,
                }
            }
        }
    };
}

creatures! {
    alive: u8 = 0;
    species: u8 = 0;
    x: f32 = 0.0;
    y: f32 = 0.0;
    life: f32 = 0.0;
    hunger: f32 = 0.0;
    energy: f32 = 0.0;
    age: f32 = 0.0;
    longevity: f32 = 0.0;
    state: u8 = 0;
    /// Target creature (prey, enemy, mate) or -1.
    target: i32 = -1;
    dest_x: i16 = -1;
    dest_y: i16 = -1;
    /// Home village, or -1 for a wild animal.
    village: i16 = -1;
    realm: i16 = -1;
    /// Only mates when it reaches zero.
    child_wait: f32 = 0.0;
    /// 0 left, 1 right. Only for the drawing.
    dir: u8 = 0;
    /// How much material the worker is carrying, and which one.
    load: f32 = 0.0;
    load_material: u8 = 0;
    marks: u8 = 0;
    xp: f32 = 0.0;
    /// Ticks until it can strike again.
    strike_wait: f32 = 0.0;
    /// Skill in the current profession, 0 to 1.
    skill: f32 = 0.0;
    /// Tile of the house it is in, or -1 when outside. Inside it is not drawn, does not walk and is not
    /// attacked, and it is only inside, with another adult, that intelligent beings have children.
    shelter: i32 = -1;
    shelter_time: f32 = 0.0;
    /// Worn equipment: registry index plus one, 0 empty.
    weapon: u8 = 0;
    shield: u8 = 0;
    armor: u8 = 0;
    /// Gold in the pocket. The richest citizen governs the village.
    wealth: f32 = 0.0;
    /// Lineage, or -1. The crown passes along it.
    family: i16 = 0;
    /// Clan, or -1. It is where rebellion is born.
    clan: i16 = 0;
    /// Loyalty to the realm, 0 to 100.
    loyalty: f32 = 0.0;
    /// One bit per trait. Zero for every animal, which is what makes the system cheap.
    traits: u32 = 0;
    /// Foreign realm this person saw and has not told anyone about yet, or -1.
    news: i16 = -1;
    /// How many times this slot was reused. An index kept outside the pool is a trap: the king died, a baby
    /// was born in his slot and the realm was ruled by a newborn. Whoever keeps a reference keeps
    /// (index, generation) and checks both with `World::same_person`.
    generation: u32 = 0;
}

impl Creatures {
    pub fn count(&self) -> usize {
        self.count
    }

    /// Last used index + 1. Loops only go this far.
    #[inline(always)]
    pub fn limit(&self) -> usize {
        self.limit
    }

    pub fn is_full(&self) -> bool {
        self.free.is_empty() && self.limit >= self.capacity
    }

    #[inline(always)]
    pub fn is_alive(&self, i: usize) -> bool {
        self.alive[i] != 0
    }

    /// The profession bits, 0 to 7.
    #[inline(always)]
    pub fn profession(&self, i: usize) -> u8 {
        (self.marks[i] & PROFESSION_MASK) >> PROFESSION_SHIFT
    }

    /// The tile it is on. It may be outside the map: check before indexing.
    #[inline(always)]
    pub fn tile(&self, i: usize) -> (i32, i32) {
        (crate::js::int(self.x[i] as f64), crate::js::int(self.y[i] as f64))
    }

    /// Reserves an index, or `None` when the world is full.
    /// Position, life, longevity, species and direction are left for the caller, as they were.
    pub fn create(&mut self) -> Option<usize> {
        let i = if let Some(i) = self.free.pop() {
            let i = i as usize;
            // The index may be above the limit after `remove` shrank it. Without this it would be handed
            // out again by the counter and two creatures would share one slot.
            if i >= self.limit {
                self.limit = i + 1;
            }
            i
        } else if self.limit < self.capacity {
            self.limit += 1;
            self.limit - 1
        } else {
            return None;
        };
        self.alive[i] = 1;
        self.state[i] = state::IDLE;
        self.target[i] = -1;
        self.dest_x[i] = -1;
        self.dest_y[i] = -1;
        self.village[i] = -1;
        self.realm[i] = -1;
        self.child_wait[i] = 0.0;
        self.load[i] = 0.0;
        self.load_material[i] = 0;
        self.marks[i] = 0;
        self.xp[i] = 0.0;
        self.strike_wait[i] = 0.0;
        self.skill[i] = 0.0;
        self.shelter[i] = -1;
        self.shelter_time[i] = 0.0;
        self.weapon[i] = 0;
        self.shield[i] = 0;
        self.armor[i] = 0;
        self.wealth[i] = 0.0;
        self.family[i] = -1;
        self.clan[i] = -1;
        self.loyalty[i] = 70.0;
        self.news[i] = -1;
        self.traits[i] = 0;
        self.age[i] = 0.0;
        self.energy[i] = 100.0;
        self.hunger[i] = 0.0;
        self.count += 1;
        Some(i)
    }

    pub fn remove(&mut self, i: usize) {
        // whoever kept this index outside has to find out the person changed
        self.generation[i] = self.generation[i].wrapping_add(1);
        if self.alive[i] == 0 {
            return;
        }
        self.alive[i] = 0;
        self.target[i] = -1;
        self.count -= 1;
        if self.free.len() < self.capacity {
            self.free.push(i as i32);
        }
        while self.limit > 0 && self.alive[self.limit - 1] == 0 {
            self.limit -= 1;
        }
    }

    /// Rebuilds the counters after the arrays were filled directly (loading a save).
    pub fn rebuild_from_arrays(&mut self, limit: usize) {
        self.limit = limit.min(self.capacity);
        while self.limit > 0 && self.alive[self.limit - 1] == 0 {
            self.limit -= 1;
        }
        self.count = 0;
        self.free.clear();
        for i in 0..self.limit {
            if self.alive[i] != 0 {
                self.count += 1;
            } else {
                self.free.push(i as i32);
            }
        }
    }

    pub fn count_by_species(&self, out: &mut [i32]) {
        out.fill(0);
        for i in 0..self.limit {
            if self.alive[i] != 0 {
                out[self.species[i] as usize] += 1;
            }
        }
    }

    /// The free list, for the parity tool.
    pub fn free_list(&self) -> &[i32] {
        &self.free
    }
}
