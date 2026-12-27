# sim: how the game uses it

Everything is plain data in `World`, with public fields. `World` is `Send`, there is no global state, and any
number of worlds can run at once. Numbers are JavaScript's on purpose (see `js.rs`): the same seed gives
always the same world.

## Module map

| Module | What is there |
|---|---|
| `world` | `World`, `Village`, `Realm`, `Clan`, `Boat`, `Cloud`, `Bomb`, `Stats`, `MAP_SIZES`, `SPEEDS`, `TICKS_PER_SECOND` |
| `grid` | `Grid`: one array per layer, `idx`, `xy`, `inside`, `is_water`, `is_land`, `is_mountain`, `walkable`, dirty chunks |
| `creatures` | `Creatures`: one array per attribute, `state::*`, `MARK_*` |
| `data` | registries (`SPECIES`, `BIOMES`, `BUILDINGS`, `RESOURCES`, `EQUIPMENT`, `TECHS`, `TRAITS`, `MATERIAL_IDS`) and index constants (`species::HUMAN`, `biome::SNOW`, `building::HOUSE`...) |
| `events` | `Event`, `EventKind`, `Cause`, `Motive`, `Origin` |
| `generation` | `new_world`, `Options`, `size_by_id`, `random_seed` |
| `save` | `pack(&World) -> String`, `unpack(&str) -> Result<World, LoadError>` |
| `powers` | `POWERS`, `CATEGORIES`, `use_power` |
| `commands` | orders to villages and realms: `FOCUSES`, `TAXES`, `set_tax`, `order_war`... Each answers a `Reply` |
| `systems` | the rules of each tick, and helpers the interface may read: `seasons`, `genetics`, `professions`, `economy`, `politics`, `urbanism` |
| `balance` | every number of the design |
| `parity` | the state as named fields with a hash each, for the golden tests |

## A world

```rust
use sim::{World, generation::{self, Options}};
let mut w = generation::new_world(generation::size_by_id("medio"), "seed", &Options::default());
w.advance();                       // one tick; TICKS_PER_SECOND at speed 1, times SPEEDS
let events = w.take_events();      // Vec<Event>, everything since the last call
w.count_of(EventKind::Trade);      // counters since the world was created or loaded
```

Creating a world already emits `Born`, `VillageFounded` and `RealmFounded` for the founders: drain them before
the first tick if you do not want them. `advance` never drains: whoever runs many ticks must call
`take_events` (or clear `w.events`), or the list grows.

`w.systems` has one `Entry` per system: `id`, `interval`, `cost_ms` (last timed run; one in thirty is timed),
`on` (turn a system off in tests). `w.summer_lightning = false` and `w.routes.per_tick = 0` turn off the fires of
summer and the path search, also for tests.

## What the renderer needs

Tiles are `i = y * width + x`. On `w.grid`: `alt`, `biome`, `humidity`, `temp`, `vegetation`, `fire`,
`territory` (realm or -1), `village` (or -1), `road`, `hue` (fixed noise per tile).

- **Buildings**: `building[i]` is 0 or index + 1, only on the anchor (top left tile). Footprint in
  `BD_FOOTPRINT[k*2], [k*2+1]`, drawing in `BUILDINGS[k].sprite`. `finish[i]`: `data::finish_material` (0 straw,
  1 wood, 2 stone, 3 iron, see `BUILD_MATERIALS`) and `data::finish_species` (who built it).
  `occupancy[i]` is the anchor that covers a tile, or -1. `systems::urbanism::building_anchor(&grid, i)`.
- **Resources**: `resource[i]` is 0 or index + 1, `resource_amount[i]` how much is left, drawing in
  `RESOURCES[k].sprite`.
- **Dirty chunks**: `dirty[cy * chunks_w + cx]` is 1 when something in that 16×16 chunk (`grid::CHUNK`) changed.
  The simulation only sets, the renderer only clears.
- **Snow**: a tile is under snow now when `(temp[i] as f64) < w.snow_line`. `w.snow_version` goes up at each step
  of the line, in every tile of the map at once and without touching `dirty`.
- **Creatures**: loop `0..c.limit()`, skip `c.alive[i] == 0` and `c.shelter[i] >= 0` (inside a house). `x`, `y` in
  tiles (f32), `dir` 0 left 1 right, `state`, `species`, `load` and `load_material`, `weapon`/`shield`/`armor` (0 or
  index + 1), `marks & MARK_SOLDIER`..., `profession(i)`. Positions change once per tick: keep the previous ones to
  interpolate, and drop the pair when `generation[i]` changed.
- **Disasters**: `w.disasters`, with `kind` (constants of `systems::disasters`), place, radius, `age` and `life`. Each impact is an
  `Event::Impact` and each end tells its toll.
- **Others**: `w.clouds` (kind 0 shade, 1 rain, 2 snow), `w.bombs` (`z` is height), `w.boats` (`kind` 0 fishing,
  1 warship), `w.flames.iter()` (tiles on fire), `w.volcanoes`.

References to people kept outside the pool are pairs (index, generation): `v.ruler`/`v.ruler_gen`,
`r.king`/`r.king_gen`. Check with `w.same_person(index, generation)`. Ids are `i32` with -1 for none when they
may be missing; `w.active_village(id)`, `w.active_realm(id)` and `w.clan(id)` answer `Option`.
`w.creature_name(i)` gives the name of anyone.

## Powers

```rust
let k = sim::powers::by_id("meteoro").unwrap();
let p = &sim::powers::POWERS[k];   // id, icon, category, radius, continuous
sim::powers::use_power(&mut w, k, x, y, radius, species);   // x and y in tiles, with fraction
sim::powers::use_tool(&mut w, k, x, y, radius, species, Tip::Square);   // the same with another shape of brush
```

`POWERS` is in button order; group it by `category` (an index of `CATEGORIES`). The last argument is the species
chosen by the player and only `criar` (create a being) and `aldeia` (found a realm) read it. `continuous` powers are
applied again while the button is held. Each use emits `Event::PowerUsed`.

Generated ids: `bioma_<biome>`, `plantar_<resource>`, `erguer_<building>`, `dom_<trait>`, `ensinar_<tech>`; the rest
are one of a kind. They are named by the thing itself (`power.erguer_casa` is just "casa"), so the tab gives the verb.

## Commands

Orders of the village and realm panels. Each returns a `Reply`: its `id()` is the key of the text and its fields fill
the holes. `commands::diplomatic_neighbors(&w, realm)` lists the realms it knows and `strangers` the ones it does not.

```rust
use sim::commands::{self, Reply};
commands::set_focus(&mut w, village, commands::focus::FOOD);           // FOCUSES, in this order
let reply = commands::set_tax(&mut w, village, commands::TAXES[2].1);  // (id, rate)
let reply = commands::order_war(&mut w, realm_a, realm_b);
```

## Checking a change

- `cargo test -p sim --profile quick` (two minutes; the debug profile takes much longer). `tests/golden.rs` fails
  when a seed stops giving the same world: an optimization must never do that, and a new rule must be
  a decision, with the hashes written again in the same change (the command is at the top of that file).
- `lab run`, `lab diag`, `lab balance` and `lab pulse` report on one world, on deaths, on the peoples over many
  seeds and on whether anything happens (famine, trade, conquests); `lab`
  alone lists the options.

## Text

No text for the player in here. `assets/text/sim.tsv` (`key<TAB>português<TAB>english`) has all of it:

`species.<id>`, `species.<id>.plural`, `biome.<id>`, `building.<id>`,
`resource.<id>`, `material.<id>`, `build_material.<id>`, `equipment.<id>`, `tech.<id>`, `tech.<id>.about`,
`trait.<id>`, `trait.<id>.about`, `profession.<n>`, `season.<n>`, `era.<n>`, `level.<n>` (village), `state.<n>`,
`cause.<Cause::id>`, `motive.<Motive::id>`, `focus.<id>`, `focus.<id>.about`, `tax.<id>`, `tax.<id>.about`,
`category.<id>`, `power.<id>`, `power.<id>.about`, `size.<id>`, `reply.<Reply::id>`.

Texts with holes use `{realm}`, `{village}`, `{people}`, `{tech}`, `{percent}`.
