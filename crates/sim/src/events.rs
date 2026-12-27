//! What happened in the world, for whoever wants to react: interface, chronicle, sound, statistics.
//!
//! Systems push into `World::events` and never know who reads. The caller drains the list.

/// Where a new creature came from. It tells which mechanic is really making the world grow.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Origin {
    World,
    Natural,
    House,
    Immigration,
    Player,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[repr(u8)]
pub enum Cause {
    Hunger,
    OldAge,
    Combat,
    Preyed,
    Fire,
    Drowned,
    Plague,
    Player,
    Disaster,
    /// Caught by a fishing boat.
    Fished,
    /// Went aboard a ship: it leaves the world and is back when it lands. Not a real death.
    Boarded,
}

impl Cause {
    pub const ALL: [Cause; 11] = [
        Cause::Hunger,
        Cause::OldAge,
        Cause::Combat,
        Cause::Preyed,
        Cause::Fire,
        Cause::Drowned,
        Cause::Plague,
        Cause::Player,
        Cause::Disaster,
        Cause::Fished,
        Cause::Boarded,
    ];

    /// Key of the text in `sim.tsv`, without the `cause.` prefix.
    pub fn id(self) -> &'static str {
        match self {
            Cause::Hunger => "hunger",
            Cause::OldAge => "old_age",
            Cause::Combat => "combat",
            Cause::Preyed => "preyed",
            Cause::Fire => "fire",
            Cause::Drowned => "drowned",
            Cause::Plague => "plague",
            Cause::Player => "player",
            Cause::Disaster => "disaster",
            Cause::Fished => "fished",
            Cause::Boarded => "boarded",
        }
    }
}

/// Why a war began: the motive that weighed the most. The realm, people or village goes along so the text
/// can name it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Motive {
    Undeclared,
    WillOfAGod,
    Border { realm: i32 },
    Hatred { species: usize },
    Enmity { realm: i32 },
    Grudge { realm: i32 },
    Land { realm: i32 },
    Hunger { realm: i32 },
    Weakness { realm: i32 },
    /// Came to the defense of an ally.
    Ally { realm: i32 },
    /// Dragged in by an alliance.
    Alliance { realm: i32 },
    Rebellion { village: i32 },
}

impl Motive {
    /// Key of the text in `sim.tsv`, without the `motive.` prefix. Texts use {realm}, {people} or {village}.
    pub fn id(self) -> &'static str {
        match self {
            Motive::Undeclared => "undeclared",
            Motive::WillOfAGod => "god",
            Motive::Border { .. } => "border",
            Motive::Hatred { .. } => "hatred",
            Motive::Enmity { .. } => "enmity",
            Motive::Grudge { .. } => "grudge",
            Motive::Land { .. } => "land",
            Motive::Hunger { .. } => "hunger",
            Motive::Weakness { .. } => "weakness",
            Motive::Ally { .. } => "ally",
            Motive::Alliance { .. } => "alliance",
            Motive::Rebellion { .. } => "rebellion",
        }
    }
}

macro_rules! events {
    ($($(#[$doc:meta])* $name:ident { $($field:ident: $ty:ty),* $(,)? })*) => {
        #[derive(Clone, PartialEq, Debug)]
        pub enum Event {
            $($(#[$doc])* $name { $($field: $ty),* },)*
        }

        /// One per variant of `Event`: position in `World::event_counts`.
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
        #[repr(usize)]
        pub enum EventKind {
            $($name,)*
        }

        impl EventKind {
            pub const ALL: &'static [EventKind] = &[$(EventKind::$name,)*];
        }

        impl Event {
            pub fn kind(&self) -> EventKind {
                match self {
                    $(Event::$name { .. } => EventKind::$name,)*
                }
            }
        }
    };
}

events! {
    WorldCreated {}
    WorldLoaded {}
    Born { id: usize, species: usize, x: f64, y: f64, origin: Origin }
    /// `by_species` is the species of the killer, or -1 when there was none.
    Died { id: usize, species: usize, x: f64, y: f64, cause: Cause, by_species: i32 }
    /// Someone was born with a very rare trait (today, the immortal).
    Prodigy { id: usize, species: usize, trait_id: usize }
    /// A child of two peoples. Father and mother are species, not individuals.
    HybridBorn { id: usize, species: usize, father: usize, mother: usize }
    VillageFounded { village: usize, realm: i32, x: i32, y: i32 }
    VillageDestroyed { village: usize, realm: i32, x: i32, y: i32 }
    VillageGrew { village: usize, level: i32 }
    VillageConquered { village: usize, from: i32, to: i32 }
    /// The richest citizen took office.
    NewRuler { village: usize, who: i32, before: i32 }
    /// `house` is the lineage of the new king.
    Crowned { realm: usize, who: i32, house: i32, before: i32 }
    RealmFounded { realm: usize }
    RealmFell { realm: usize }
    /// `who` brought the news, or -1 when it was the hand of the player.
    RealmsMet { a: usize, b: usize, who: i32 }
    WarDeclared { a: usize, b: usize, motive: Motive }
    PeaceSigned { a: usize, b: usize }
    NewEra { realm: usize, era: u8 }
    TechDiscovered { realm: usize, tech: usize }
    /// Part of the realm split away. `villages` is how many went along.
    Rebellion { new: usize, old: usize, village: usize, villages: i32 }
    AllianceSigned { a: usize, b: usize }
    AllianceBroken { a: usize, b: usize }
    /// `from` sold to `to` (villages); `material` is an index of `data::MATERIAL_IDS`.
    Trade { from: usize, to: usize, material: usize, amount: f64, price: f64 }
    Migration { species: usize, x: i32, y: i32, count: i32 }
    FireStarted { x: i32, y: i32 }
    /// Summer lit a tile by itself.
    DryLightning { x: i32, y: i32 }
    Eruption { x: i32, y: i32, bombs: i32 }
    BoatLaunched { village: usize, kind: u8 }
    BoatDocked { village: usize, load: f64 }
    BoatSailed { village: usize, people: i32 }
    BoatColonized { village: usize, realm: i32, x: i32, y: i32 }
    /// `power` is an index of `powers::POWERS`.
    PowerUsed { power: usize, x: f64, y: f64 }
    /// A tiny realm joined a larger one in peace.
    VillageJoined { village: usize, from: i32, to: i32 }
    /// Something that was falling hit the ground, or a black hole let go. `kind` is an index of `disasters::KINDS`.
    Impact { kind: u8, x: f64, y: f64, radius: f64 }
    /// A disaster ended, and this is what it cost.
    DisasterOver { kind: u8, x: i32, y: i32, dead: i32, wrecked: i32 }
}

pub const EVENT_KINDS: usize = EventKind::ALL.len();
