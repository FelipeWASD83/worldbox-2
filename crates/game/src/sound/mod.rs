//! All that is heard, made by code with no file: the effects, the voices of the animals, the sounds of each place
//! and the songs. Photos and tests never create a [`Sound`], so they never touch the speakers.

pub mod effects;
pub mod music;
pub mod synth;
pub mod voices;

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::Arc;
use std::time::{Duration, Instant};

use game_ui_kit::Cue;
use kira::sound::PlaybackState;
use kira::sound::static_sound::{StaticSoundData, StaticSoundHandle, StaticSoundSettings};
use kira::{AudioManager, AudioManagerSettings, Decibels, DefaultBackend, Frame, Panning, Tween};
use sim::data::{SPECIES, biome, species};
use sim::systems::disasters as d;
use sim::world::SPEEDS;

use crate::app::{App, Fx};
use crate::view::Being;
pub use effects::Noise;
use effects::{NOISES, PLACES, Place, Stereo, cue, noise, place, rest};
use music::{Mood, SONGS, perform};
use synth::{Hiss, RATE};
use voices::{WAYS, voice};

const CUES: [Cue; 6] = [Cue::Move, Cue::Confirm, Cue::Back, Cue::Change, Cue::Denied, Cue::Notice];
/// How many grains each noise has, so that no two hits are the same.
const GRAINS: u32 = 4;

fn data(sound: Stereo) -> StaticSoundData {
    let [left, right] = sound;
    let frames: Arc<[Frame]> = left.into_iter().zip(right).map(|(l, r)| Frame { left: l.clamp(-1.0, 1.0), right: r.clamp(-1.0, 1.0) }).collect();
    StaticSoundData { sample_rate: RATE, frames, settings: StaticSoundSettings::default(), slice: None }
}

fn loud(v: f32) -> Decibels {
    if v < 0.001 { Decibels::SILENCE } else { Decibels(20.0 * v.log10()) }
}

fn slowly(seconds: f32) -> Tween {
    Tween { duration: Duration::from_secs_f32(seconds), ..Default::default() }
}

/// What the workshop has ready, as soon as it is.
enum Made {
    Cue(Cue, StaticSoundData),
    Noise(Noise, StaticSoundData),
    Place(usize, StaticSoundData),
    Voice(usize, StaticSoundData),
    Song(usize, StaticSoundData),
}

/// Makes every sound away from the window, the buttons first, and then the songs that are asked for.
fn workshop(out: Sender<Made>, asked: Receiver<usize>, stop: Arc<AtomicBool>) {
    let closing = || stop.load(Ordering::Relaxed);
    let all = CUES
        .into_iter()
        .map(|c| Box::new(move || Some(Made::Cue(c, data(cue(c))))) as Box<dyn Fn() -> Option<Made>>)
        .chain((0..GRAINS).flat_map(|g| NOISES.into_iter().map(move |n| Box::new(move || Some(Made::Noise(n, data(noise(n, g))))) as Box<dyn Fn() -> Option<Made>>)))
        .chain((0..PLACES.len()).map(|k| Box::new(move || Some(Made::Place(k, data(place(PLACES[k]))))) as Box<dyn Fn() -> Option<Made>>))
        .chain((0..SPECIES.len()).flat_map(|s| (0..WAYS).map(move |w| Box::new(move || voice(s, w).map(|v| Made::Voice(s, data(v)))) as Box<dyn Fn() -> Option<Made>>)));
    let send = |m: Made| out.send(m).is_ok();
    // the song of the menu is asked for at once: it may not wait for everything else
    let sing = |k: usize| perform(&SONGS[k], &closing).map(|s| Made::Song(k, data(s)));
    for make in all {
        if closing() {
            return;
        }
        if let Some(m) = make()
            && !send(m)
        {
            return;
        }
        if let Ok(k) = asked.try_recv()
            && let Some(m) = sing(k)
        {
            send(m);
        }
    }
    while let Ok(k) = asked.recv() {
        let Some(m) = sing(k) else { return };
        if !send(m) {
            return;
        }
    }
}

/// How loud each of the places should be, in the order of `PLACES`.
pub fn surroundings(app: &App) -> [f32; PLACES.len()] {
    let mut out = [0.0; PLACES.len()];
    let mut set = |p: Place, v: f32| out[p as usize] = v;
    let s = app.worker.lock();
    let v = &s.view;
    if v.width == 0 {
        return out;
    }
    let [x0, y0, x1, y1] = app.camera.area();
    let (mut water, mut fire, mut green, mut town, mut seen) = (0.0, 0.0, 0.0, 0.0, 0.0f32);
    // a net of points over the screen: what is water, what burns, where people live
    for j in 0..24 {
        for i in 0..36 {
            let (x, y) = (x0 + (x1 - x0) * (i as f32 + 0.5) / 36.0, y0 + (y1 - y0) * (j as f32 + 0.5) / 24.0);
            if x < 0.0 || y < 0.0 || x >= v.width as f32 || y >= v.height as f32 {
                continue;
            }
            let k = v.idx(x as usize, y as usize);
            seen += 1.0;
            let b = v.base[k][1] as usize;
            let count = |yes: bool| f32::from(u8::from(yes));
            water += count(b <= biome::LAKE);
            fire += count(v.extra[k][0] > 0);
            green += count(matches!(b, biome::PLAINS | biome::FOREST | biome::JUNGLE | biome::SWAMP | biome::SAVANNA));
            town += count(v.things[k].building > 0 || v.extra[k][1] > 0);
        }
    }
    let part = |n: f32| n / seen.max(1.0);
    let here = |x: f32, y: f32, r: f32| x + r > x0 && x - r < x1 && y + r > y0 && y - r < y1;
    let near = ((app.camera.scale - 5.0) / 20.0).clamp(0.0, 1.0);
    let still = if app.speed == 0 { 0.35 } else { 1.0 };
    let rain: f32 = v.clouds.iter().filter(|c| c.kind == 1 && c.strength >= 0.3 && here(c.x, c.y, c.radius)).map(|c| c.strength * 0.3).sum();
    let winter = if app.facts.season == 3 { 1.7 } else { 1.0 };
    // the higher it is seen from, the more wind and the less of everything else
    set(Place::Wind, (0.10 + (1.0 - near) * 0.16) * winter * still);
    set(Place::Sea, part(water) * (0.14 + near * 0.26) * still);
    set(Place::Rain, (rain * (0.35 + near * 0.65)).min(0.40) * still);
    set(Place::Fire, (fire * 0.05 * (0.3 + near)).min(0.45) * still);
    set(Place::Town, (part(town) * 1.6 * near).min(0.30) * if app.speed == 0 || app.night() > 0.5 { 0.0 } else { 1.0 });
    set(Place::Night, app.night() * part(green).sqrt() * (0.05 + near * 0.16) * if app.facts.season == 3 { 0.0 } else { still });
    if app.speed > 0 {
        for x in &v.disasters {
            let which = match x.kind {
                d::TORNADO => Place::Tornado,
                d::QUAKE | d::CHASM | d::NEW_VOLCANO | d::TSUNAMI => Place::Quake,
                d::BLACK_HOLE => Place::Void,
                d::RAY => Place::Ray,
                d::HAIL => Place::Hail,
                d::ACID => Place::Rain,
                d::STORM => Place::Rain,
                d::LOCUSTS => Place::Locusts,
                _ => continue,
            };
            if x.age < 0.0 {
                continue;
            }
            // it comes and goes with the thing itself, and a little of it is heard from outside of the screen
            let ends = (x.age / 12.0).min((x.life - x.age) / 16.0).clamp(0.0, 1.0);
            let level = if here(x.x, x.y, x.radius) { 0.35 + near * 0.35 } else if here(x.x, x.y, x.radius + (x1 - x0) * 0.4) { 0.12 } else { 0.0 };
            out[which as usize] = out[which as usize].max(level * ends);
        }
    }
    out
}

/// Somebody that is on the screen, for its voice to be heard: where it is and what it is.
fn somebody(app: &App, luck: &mut Hiss) -> Option<(usize, f32, f32)> {
    let s = app.worker.lock();
    let seen: Vec<&Being> = {
        let [x0, y0, x1, y1] = app.camera.area();
        s.view.beings.iter().filter(|b| b.x > x0 && b.x < x1 && b.y > y0 && b.y < y1).collect()
    };
    if seen.is_empty() {
        return None;
    }
    // among some of them, whoever is rarer talks: a whole town should not cover the only lion
    let some: Vec<&&Being> = (0..5).map(|_| &seen[(luck.chance() * (seen.len() - 1) as f32) as usize]).collect();
    let rare = |b: &Being| if SPECIES[b.species as usize].intelligent { 0 } else { 1 };
    let one = if luck.chance() < 0.6 { some.into_iter().max_by_key(|b| rare(b))? } else { some.into_iter().next()? };
    Some((one.species as usize, one.x, one.y))
}

/// Which song fits what is happening.
pub fn mood(app: &App, war: bool) -> Mood {
    match app.facts.season {
        _ if app.playing.is_none() => Mood::Menu,
        _ if war => Mood::War,
        _ if app.night() > 0.6 => Mood::Night,
        0 => Mood::Spring,
        1 => Mood::Summer,
        2 => Mood::Autumn,
        _ => Mood::Winter,
    }
}

struct Playing {
    song: usize,
    handle: StaticSoundHandle,
    set: f32,
}

/// Chooses the songs, waits between one and the other and makes room for what is loud.
struct Player {
    now: Option<Playing>,
    /// The one that was asked for and is being made.
    waiting: Option<usize>,
    last: Option<usize>,
    /// When the next one may begin.
    next: Instant,
    /// The war that is still news.
    war: Option<Instant>,
    sung: Option<Instant>,
    /// Until when the songs step back.
    hush: Instant,
}

/// Seconds of silence between two songs in the world, at least and at most.
const PAUSE: (f32, f32) = (18.0, 55.0);
/// Seconds that a war is news, and seconds between two songs of war.
const NEWS: u64 = 25;
const TRUCE: u64 = 260;

pub struct Sound {
    manager: AudioManager<DefaultBackend>,
    made: Receiver<Made>,
    ask: Sender<usize>,
    stop: Arc<AtomicBool>,
    noises: HashMap<Noise, Vec<StaticSoundData>>,
    cues: Vec<(Cue, StaticSoundData)>,
    voices: HashMap<usize, Vec<StaticSoundData>>,
    loops: [Option<StaticSoundHandle>; PLACES.len()],
    set: [f32; PLACES.len()],
    last: HashMap<Noise, Instant>,
    looked: Instant,
    /// When somebody may speak again.
    spoke: Instant,
    player: Player,
    luck: Hiss,
}

impl Drop for Sound {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl Sound {
    /// None when the computer has no way to play. Returns at once: the sounds arrive while the window opens.
    pub fn new() -> Option<Self> {
        let manager = AudioManager::<DefaultBackend>::new(AudioManagerSettings::default()).ok()?;
        let ((out, made), (ask, asked)) = (channel(), channel());
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        std::thread::Builder::new().name("sounds".into()).spawn(move || workshop(out, asked, flag)).ok()?;
        let now = Instant::now();
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.subsec_nanos()) | 1;
        Some(Self {
            manager,
            made,
            ask,
            stop,
            noises: HashMap::new(),
            cues: vec![],
            voices: HashMap::new(),
            loops: std::array::from_fn(|_| None),
            set: [-1.0; PLACES.len()],
            last: HashMap::new(),
            looked: now,
            spoke: now,
            player: Player { now: None, waiting: None, last: None, next: now, war: None, sung: None, hush: now },
            luck: Hiss(seed),
        })
    }

    fn receive(&mut self) {
        while let Ok(m) = self.made.try_recv() {
            match m {
                Made::Cue(c, s) => self.cues.push((c, s)),
                Made::Noise(n, s) => self.noises.entry(n).or_default().push(s),
                Made::Voice(who, s) => self.voices.entry(who).or_default().push(s),
                Made::Place(k, s) => self.loops[k] = self.manager.play(s.loop_region(0.0..).volume(Decibels::SILENCE)).ok(),
                Made::Song(k, s) => {
                    if self.player.waiting == Some(k) {
                        self.player.waiting = None;
                        if let Ok(handle) = self.manager.play(s.volume(Decibels::SILENCE)) {
                            self.player.now = Some(Playing { song: k, handle, set: 0.0 });
                            self.player.last = Some(k);
                        }
                    }
                }
            }
        }
    }

    /// Plays what was heard in this frame and follows the place that is on the screen.
    pub fn update(&mut self, app: &mut App, awake: bool) {
        self.receive();
        let c = &app.choices;
        let master = if awake { c.master } else { 0.0 };
        let (effects, quiet, songs) = (master * c.effects, master * c.ambient, master * c.music);
        for fx in std::mem::take(&mut app.sounds) {
            match fx {
                Fx::Interface(c) => {
                    if let Some((_, d)) = self.cues.iter().find(|(k, _)| *k == c) {
                        let _ = self.manager.play(d.clone().volume(loud(effects * 0.45)));
                    }
                }
                Fx::World(n, side, volume) => {
                    let now = Instant::now();
                    if self.last.get(&n).is_some_and(|t| now - *t < Duration::from_millis(rest(n))) {
                        continue;
                    }
                    self.last.insert(n, now);
                    match n {
                        Noise::Horn => self.player.war = Some(now),
                        Noise::Nuke | Noise::Release => self.player.hush = now + Duration::from_secs(5),
                        _ => {}
                    }
                    if let Some(some) = self.noises.get(&n) {
                        let one = &some[(self.luck.chance() * (some.len() as f32 - 0.01)) as usize];
                        // a little higher or lower each time; what falls arrives sooner when time runs
                        let falls = matches!(n, Noise::Fall | Noise::Drop);
                        let speed = if falls { SPEEDS[app.speed].clamp(0.5, 4.0) } else { 1.0 + f64::from(self.luck.next()) * 0.05 };
                        let _ = self.manager.play(one.clone().volume(loud(effects * volume)).panning(Panning(side)).playback_rate(speed));
                    }
                }
            }
        }
        if self.looked.elapsed() < Duration::from_millis(200) {
            return;
        }
        self.looked = Instant::now();
        let levels = if app.playing.is_some() {
            surroundings(app)
        } else {
            let mut calm = [0.0; PLACES.len()];
            (calm[Place::Wind as usize], calm[Place::Sea as usize]) = (0.05, 0.09);
            calm
        };
        for (k, l) in self.loops.iter_mut().enumerate() {
            let wanted = levels[k] * quiet;
            if let Some(l) = l
                && ((wanted - self.set[k]).abs() > 0.004 || (wanted == 0.0 && self.set[k] > 0.0))
            {
                self.set[k] = wanted;
                l.set_volume(loud(wanted), slowly(0.8));
            }
        }
        self.speak(app, effects.min(quiet * 1.4));
        self.sing(app, songs);
    }

    /// Now and then somebody that is near is heard.
    fn speak(&mut self, app: &App, volume: f32) {
        let near = ((app.camera.scale - 9.0) / 16.0).clamp(0.0, 1.0);
        if app.playing.is_none() || app.speed == 0 || app.skipping.is_some() || near <= 0.0 || volume <= 0.0 || Instant::now() < self.spoke {
            return;
        }
        self.spoke = Instant::now() + Duration::from_secs_f32(self.luck.between(0.7, 2.6 - near));
        let Some((who, x, y)) = somebody(app, &mut self.luck) else { return };
        let Some((side, close)) = app.place(x, y) else { return };
        // at night the day animals sleep
        if app.night() > 0.6 && !matches!(who, species::WOLF | species::FOX | species::ZOMBIE | species::GIANT_SPIDER | species::LION | species::TIGER) && self.luck.chance() < 0.75 {
            return;
        }
        if let Some(some) = self.voices.get(&who) {
            let one = &some[(self.luck.chance() * (some.len() as f32 - 0.01)) as usize];
            let level = if SPECIES[who].intelligent { 0.13 } else { 0.24 };
            let speed = 1.0 + f64::from(self.luck.next()) * 0.06;
            let _ = self.manager.play(one.clone().volume(loud(volume * level * close * (0.4 + near * 0.6))).panning(Panning(side)).playback_rate(speed));
        }
    }

    fn sing(&mut self, app: &App, volume: f32) {
        let now = Instant::now();
        let p = &mut self.player;
        let menu = app.playing.is_none();
        let news = !menu && p.war.is_some_and(|t| t.elapsed().as_secs() < NEWS) && p.sung.is_none_or(|t| t.elapsed().as_secs() > TRUCE);
        if let Some(playing) = &mut p.now {
            let is = SONGS[playing.song].mood;
            // the menu and the world have songs of their own, and a war does not wait for the song to end
            let leaves = (is == Mood::Menu) != menu || (news && is != Mood::War);
            if leaves || playing.handle.state() == PlaybackState::Stopped {
                playing.handle.stop(slowly(2.5));
                p.now = None;
                p.next = now + if leaves { Duration::from_secs(2) } else { Duration::from_secs_f32(if menu { 4.0 } else { self.luck.between(PAUSE.0, PAUSE.1) }) };
            } else {
                let wanted = volume * 0.55 * if now < p.hush { 0.25 } else { 1.0 };
                if (wanted - playing.set).abs() > 0.002 {
                    playing.set = wanted;
                    playing.handle.set_volume(loud(wanted), slowly(1.2));
                }
            }
        }
        // whoever turned the music off does not pay for it
        if p.now.is_some() || p.waiting.is_some() || now < p.next || volume <= 0.0 {
            return;
        }
        let wanted = mood(app, news);
        let fits: Vec<usize> = (0..SONGS.len()).filter(|k| SONGS[*k].mood == wanted && (p.last != Some(*k) || wanted == Mood::Menu)).collect();
        // the song of the season just played: any other of the peaceful ones
        let fits = if fits.is_empty() { (0..SONGS.len()).filter(|k| !matches!(SONGS[*k].mood, Mood::Menu | Mood::War) && p.last != Some(*k)).collect() } else { fits };
        let k = fits[(self.luck.chance() * (fits.len() as f32 - 0.01)) as usize];
        if wanted == Mood::War {
            p.sung = Some(now);
        }
        p.waiting = self.ask.send(k).is_ok().then_some(k);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(name: &str, s: &Stereo, quietest: f32) {
        let n = s[0].len() as f32;
        assert_eq!(s[0].len(), s[1].len(), "{name}");
        for ear in s {
            let peak = ear.iter().fold(0.0f32, |a, v| a.max(v.abs()));
            let mean = ear.iter().sum::<f32>() / n;
            let level = (ear.iter().map(|v| v * v).sum::<f32>() / n).sqrt();
            assert!(ear.iter().all(|v| v.is_finite()), "{name}");
            assert!((0.05..=1.0).contains(&peak), "{name} peaks at {peak}");
            assert!(mean.abs() < 0.02, "{name} is off its center: {mean}");
            assert!(level > quietest, "{name} is nearly silent: {level}");
        }
    }

    #[test]
    fn every_sound_is_heard_and_none_hurts() {
        for n in NOISES {
            for g in 0..GRAINS {
                check(&format!("{n:?} {g}"), &noise(n, g), 0.01);
            }
        }
        for c in CUES {
            check(&format!("{c:?}"), &cue(c), 0.01);
        }
        for s in 0..SPECIES.len() {
            for w in 0..WAYS {
                match voice(s, w) {
                    Some(v) => check(&format!("{} {w}", SPECIES[s].id), &v, 0.01),
                    None => assert!(matches!(s, species::FISH | species::SHARK | species::TURTLE), "{} has no voice", SPECIES[s].id),
                }
            }
        }
    }

    #[test]
    fn the_places_go_around_without_a_click() {
        for p in PLACES {
            let s = place(p);
            check(&format!("{p:?}"), &s, 0.01);
            for ear in &s {
                // the jump from the end to the beginning is one like any other
                let jump = (ear[0] - ear[ear.len() - 1]).abs();
                let mut all: Vec<f32> = ear.windows(2).step_by(37).map(|w| (w[1] - w[0]).abs()).collect();
                all.sort_by(f32::total_cmp);
                assert!(jump <= all[all.len() - 1] * 1.2 + 0.01, "{p:?} jumps {jump}");
            }
        }
    }

    #[test]
    fn every_song_plays_to_the_end_at_the_same_loudness() {
        for song in &SONGS {
            let began = Instant::now();
            let s = perform(song, &|| false).expect(song.name);
            let level = (s.iter().flatten().map(|v| v * v).sum::<f32>() / (s[0].len() * 2) as f32).sqrt();
            println!("{} {:.0} s, level {level:.3}, made in {:.1} s", song.name, s[0].len() as f32 / RATE as f32, began.elapsed().as_secs_f32());
            check(song.name, &s, 0.05);
            assert!(level < 0.16, "{} {level}", song.name);
            assert!(s[0][s[0].len() - 1].abs() < 0.001, "{} is cut at the end", song.name);
        }
        assert!(perform(&SONGS[0], &|| true).is_none());
    }

    /// The whole way to the speakers, too low to be heard: everything arrives, the menu sings, the world has a song
    /// of its own and a war takes its place.
    #[test]
    #[ignore = "opens the speakers"]
    fn everything_reaches_the_speakers() {
        use crate::facts::Facts;
        use crate::files::{Choices, Files};
        let mut app = App::new(crate::worker::Worker::still(Facts::default(), vec![]), Files { home: None }, Choices { master: 0.0015, effects: 0.0, ambient: 0.0, music: 1.0, ..Default::default() });
        let mut s = Sound::new().expect("speakers");
        let until = |s: &mut Sound, app: &mut App, what: &str, done: &dyn Fn(&Sound) -> bool| {
            let began = Instant::now();
            while !done(s) {
                assert!(began.elapsed().as_secs() < 30, "{what} never came");
                s.update(app, true);
                std::thread::sleep(Duration::from_millis(16));
            }
            println!("{what} after {:.1} s", began.elapsed().as_secs_f32());
        };
        let sings = |s: &Sound, m: &[Mood]| s.player.now.as_ref().is_some_and(|p| m.contains(&SONGS[p.song].mood) && p.handle.state() == PlaybackState::Playing);
        until(&mut s, &mut app, "the buttons", &|s| s.cues.len() == CUES.len());
        until(&mut s, &mut app, "the song of the menu", &|s| sings(s, &[Mood::Menu]));
        until(&mut s, &mut app, "every noise", &|s| s.noises.len() == NOISES.len() && s.loops.iter().all(Option::is_some));
        until(&mut s, &mut app, "every voice", &|s| s.voices.len() == SPECIES.len() - 3);
        app.playing = Some("x".into());
        until(&mut s, &mut app, "the song of the world", &|s| sings(s, &[Mood::Spring, Mood::Summer, Mood::Autumn, Mood::Winter]));
        app.sounds.push(Fx::World(Noise::Horn, 0.0, 1.0));
        until(&mut s, &mut app, "the song of the war", &|s| sings(s, &[Mood::War]));
        app.playing = None;
        until(&mut s, &mut app, "the menu again", &|s| sings(s, &[Mood::Menu]));
    }

    /// `KEEP=folder cargo test -p worldbox2 --lib keep -- --ignored`: all of it as files, to be heard and measured.
    #[test]
    #[ignore = "writes files"]
    fn keep_every_sound() {
        let Some(folder) = std::env::var_os("KEEP").map(std::path::PathBuf::from) else { return };
        std::fs::create_dir_all(&folder).unwrap();
        let keep = |name: String, s: Stereo| {
            let mut out = Vec::with_capacity(44 + s[0].len() * 4);
            let size = (s[0].len() * 4) as u32;
            out.extend(b"RIFF");
            out.extend((36 + size).to_le_bytes());
            out.extend(b"WAVEfmt ");
            out.extend(16u32.to_le_bytes());
            out.extend([1u8, 0, 2, 0]);
            out.extend(RATE.to_le_bytes());
            out.extend((RATE * 4).to_le_bytes());
            out.extend([4u8, 0, 16, 0]);
            out.extend(b"data");
            out.extend(size.to_le_bytes());
            for (l, r) in s[0].iter().zip(&s[1]) {
                out.extend(((l * 32767.0) as i16).to_le_bytes());
                out.extend(((r * 32767.0) as i16).to_le_bytes());
            }
            std::fs::write(folder.join(format!("{name}.wav")), out).unwrap();
        };
        NOISES.into_iter().for_each(|n| keep(format!("noise_{n:?}"), noise(n, 0)));
        CUES.into_iter().for_each(|c| keep(format!("cue_{c:?}"), cue(c)));
        PLACES.into_iter().for_each(|p| keep(format!("place_{p:?}"), place(p)));
        (0..SPECIES.len()).for_each(|s| if let Some(v) = voice(s, 0) { keep(format!("voice_{}", SPECIES[s].id), v) });
        SONGS.iter().for_each(|s| keep(format!("song_{}", s.name), perform(s, &|| false).unwrap()));
    }
}
