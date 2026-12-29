use macroquad::audio::{load_sound_from_bytes, play_sound, stop_sound, PlaySoundParams, Sound};
use macroquad::prelude::*;

const RATE: u32 = 22050;

fn wav(samples: &[i16]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut b = Vec::with_capacity(44 + samples.len() * 2);
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + data_len).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&RATE.to_le_bytes());
    b.extend_from_slice(&(RATE * 2).to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        b.extend_from_slice(&s.to_le_bytes());
    }
    b
}

fn square(phase: f32) -> f32 {
    if phase.fract() < 0.5 { 1.0 } else { -1.0 }
}

fn sweep(f0: f32, f1: f32, dur: f32, vol: f32) -> Vec<i16> {
    let n = (dur * RATE as f32) as usize;
    let mut phase = 0.0f32;
    (0..n)
        .map(|i| {
            let t = i as f32 / n as f32;
            phase += (f0 + (f1 - f0) * t) / RATE as f32;
            (square(phase) * vol * (1.0 - t) * 32000.0) as i16
        })
        .collect()
}

fn noise(dur: f32, vol: f32) -> Vec<i16> {
    let n = (dur * RATE as f32) as usize;
    let mut r = Rng(0x1234_5678_9ABC_DEF1);
    let mut held = 0.0f32;
    (0..n)
        .map(|i| {
            let t = i as f32 / n as f32;
            if i % 3 == 0 {
                held = r.f() * 2.0 - 1.0;
            }
            (held * vol * (1.0 - t).powi(2) * 32000.0) as i16
        })
        .collect()
}

fn melody(notes: &[(f32, f32)], vol: f32) -> Vec<i16> {
    let mut out = Vec::new();
    for &(f, d) in notes {
        let n = (d * RATE as f32) as usize;
        let mut phase = 0.0f32;
        for i in 0..n {
            let t = i as f32 / n as f32;
            phase += f / RATE as f32;
            let env = if f == 0.0 { 0.0 } else { (1.0 - t).min(1.0) * (i as f32 / 200.0).min(1.0) };
            out.push((square(phase) * vol * env * 32000.0) as i16);
        }
    }
    out
}

struct Sounds {
    laser: Sound,
    bomb: Sound,
    boom: Sound,
    die: Sound,
    alarm: Sound,
    intro: Sound,
    bgm: Sound,
}

async fn load_sounds() -> Sounds {
    let mut die = noise(1.2, 0.9);
    die.extend(vec![0; 0]);
    let intro = melody(
        &[(262.0, 0.15), (330.0, 0.15), (392.0, 0.15), (523.0, 0.3), (392.0, 0.15), (523.0, 0.15), (659.0, 0.4), (0.0, 0.8)],
        0.4,
    );
    let am = [220.0, 261.6, 329.6, 261.6, 220.0, 261.6, 329.6, 440.0];
    let g = [196.0, 246.9, 293.7, 246.9, 196.0, 246.9, 293.7, 392.0];
    let mut notes = vec![];
    for chord in [am, am, g, am] {
        for f in chord {
            notes.push((f, 0.16));
        }
    }
    Sounds {
        laser: load_sound_from_bytes(&wav(&sweep(1800.0, 400.0, 0.12, 0.45))).await.unwrap(),
        bomb: load_sound_from_bytes(&wav(&sweep(900.0, 150.0, 0.35, 0.45))).await.unwrap(),
        boom: load_sound_from_bytes(&wav(&noise(0.45, 0.8))).await.unwrap(),
        die: load_sound_from_bytes(&wav(&die)).await.unwrap(),
        alarm: load_sound_from_bytes(&wav(&sweep(1200.0, 1200.0, 0.12, 0.4))).await.unwrap(),
        intro: load_sound_from_bytes(&wav(&intro)).await.unwrap(),
        bgm: load_sound_from_bytes(&wav(&melody(&notes, 0.18))).await.unwrap(),
    }
}

const W: f32 = 256.0;
const H: f32 = 224.0;
const COL: f32 = 4.0;
const NCOLS: usize = 1200;
const SEC: usize = 200;
const TOP: f32 = 16.0;
const BOT: f32 = 200.0;
const WORLD: f32 = NCOLS as f32 * COL;
const BASE_SPEED: f32 = 40.0;
const FUEL_MAX: f32 = 100.0;
const FUEL_DRAIN: f32 = 1.6;
const FUEL_TANK: f32 = 25.0;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 32) as u32
    }
    fn f(&mut self) -> f32 {
        self.next() as f32 / 4294967296.0
    }
    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Rocket,
    Tank,
    Mystery,
    Ufo,
    Meteor,
    Base,
}

#[derive(Clone)]
struct Ent {
    kind: Kind,
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    y0: f32,
    amp: f32,
    phase: f32,
    trig: f32,
    can_launch: bool,
    launched: bool,
    active: bool,
}

impl Ent {
    fn new(kind: Kind, x: f32, y: f32) -> Ent {
        Ent { kind, x, y, vx: 0.0, vy: 0.0, y0: y, amp: 0.0, phase: 0.0, trig: 80.0, can_launch: false, launched: false, active: false }
    }
    fn air(&self) -> bool {
        matches!(self.kind, Kind::Ufo | Kind::Meteor)
    }
    fn size(&self) -> (f32, f32) {
        match self.kind {
            Kind::Rocket => (8.0, 16.0),
            Kind::Tank => (14.0, 12.0),
            Kind::Mystery => (12.0, 12.0),
            Kind::Ufo => (14.0, 8.0),
            Kind::Meteor => (8.0, 8.0),
            Kind::Base => (24.0, 18.0),
        }
    }
    fn rect(&self) -> Rect {
        let (w, h) = self.size();
        if self.air() {
            Rect::new(self.x - w / 2.0, self.y - h / 2.0, w, h)
        } else {
            Rect::new(self.x - w / 2.0, self.y - h, w, h)
        }
    }
}

struct Terrain {
    ground: Vec<f32>,
    ceil: Vec<f32>,
    ents: Vec<Ent>,
}

fn gen() -> Terrain {
    let mut r = Rng(0x9E3779B97F4A7C15);
    let mut ground = vec![190.0f32; NCOLS];
    let mut ceil = vec![TOP; NCOLS];
    let (mut g, mut tgt, mut left) = (185.0f32, 185.0f32, 0i32);
    let (mut cg, mut ctgt) = (TOP, TOP);
    let (mut block_left, mut bg, mut bc) = (0i32, 185.0f32, TOP);
    for c in 0..NCOLS {
        let sec = c / SEC;
        let lc = c % SEC;
        if lc == 0 {
            block_left = 0;
            left = 0;
        }
        match sec {
            0 | 1 | 2 => {
                let (lo, hi) = match sec {
                    0 => (150.0, 190.0),
                    1 => (180.0, 196.0),
                    _ => (160.0, 196.0),
                };
                if left <= 0 {
                    tgt = r.range(lo, hi);
                    left = r.range(5.0, 12.0) as i32;
                }
                left -= 1;
                g += (tgt - g).clamp(-3.0, 3.0);
                g = g.clamp(lo, hi);
                cg = TOP;
            }
            3 => {
                if left <= 0 {
                    tgt = r.range(150.0, 196.0);
                    ctgt = r.range(TOP, 70.0);
                    left = r.range(6.0, 14.0) as i32;
                }
                if lc >= 185 {
                    ctgt = TOP;
                    left = 100;
                }
                left -= 1;
                g += (tgt - g).clamp(-3.0, 3.0);
                cg += (ctgt - cg).clamp(-2.0, 2.0);
            }
            4 => {
                if block_left <= 0 {
                    bg = r.range(120.0, 185.0);
                    block_left = r.range(4.0, 8.0) as i32;
                }
                block_left -= 1;
                g = bg;
                cg = TOP;
            }
            _ => {
                if lc >= 150 {
                    g = 190.0;
                    cg = TOP;
                } else {
                    if block_left <= 0 {
                        bg = r.range(150.0, 192.0);
                        bc = if r.f() < 0.5 { TOP } else { r.range(TOP + 10.0, bg - 80.0) };
                        block_left = r.range(8.0, 14.0) as i32;
                    }
                    block_left -= 1;
                    g = bg;
                    cg = bc;
                }
            }
        }
        ground[c] = if sec == 3 { g.max(cg + 64.0).min(198.0) } else { g };
        ceil[c] = cg;
    }

    let mut ents = Vec::new();
    let (mut nr, mut nt, mut nu, mut nm, mut nmy) = (20.0f32, 30.0f32, 215.0f32, 410.0f32, 810.0f32);
    for c in 20..NCOLS {
        let sec = c / SEC;
        let lc = c % SEC;
        let cf = c as f32;
        let x = c as f32 * COL + 2.0;
        let (rg, tg) = match sec {
            0 => (16.0, 24.0),
            1 => (60.0, 40.0),
            2 => (50.0, 36.0),
            3 => (22.0, 28.0),
            4 => (18.0, 22.0),
            _ => (22.0, 24.0),
        };
        let ground_ok = !(sec == 5 && lc >= 150);
        if ground_ok && cf >= nr {
            let mut e = Ent::new(Kind::Rocket, x, ground[c]);
            e.can_launch = sec != 0 || r.f() < 0.7;
            e.trig = r.range(50.0, 110.0);
            ents.push(e);
            nr = cf + rg * r.range(0.7, 1.3);
        }
        if ground_ok && cf >= nt {
            ents.push(Ent::new(Kind::Tank, x + 6.0, ground[(c + 1).min(NCOLS - 1)]));
            nt = cf + tg * r.range(0.7, 1.3);
        }
        if sec == 4 && cf >= nmy {
            ents.push(Ent::new(Kind::Mystery, x + 10.0, ground[c]));
            nmy = cf + 45.0 * r.range(0.8, 1.2);
        }
        if sec == 1 && cf >= nu {
            let mut e = Ent::new(Kind::Ufo, x + 200.0, r.range(50.0, 140.0));
            e.vx = -25.0;
            e.amp = r.range(10.0, 28.0);
            e.phase = r.range(0.0, 6.28);
            ents.push(e);
            nu = cf + 11.0 * r.range(0.7, 1.4);
        }
        if sec == 2 && cf >= nm {
            let mut e = Ent::new(Kind::Meteor, x + 200.0, r.range(30.0, 150.0));
            e.vx = -85.0;
            e.vy = r.range(5.0, 25.0);
            ents.push(e);
            nm = cf + 6.0 * r.range(0.6, 1.5);
        }
        if sec == 2 && cf < 400.0 {
            nm = nm.max(410.0);
        }
    }
    ents.push(Ent::new(Kind::Base, WORLD - 60.0, ground[NCOLS - 15]));
    Terrain { ground, ceil, ents }
}

#[derive(Clone, Copy, Default)]
struct Input {
    up: bool,
    down: bool,
    left: bool,
    right: bool,
    fire: bool,
    bomb: bool,
}

struct P {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: f32,
    c: Color,
}

#[derive(PartialEq, Clone, Copy)]
enum State {
    Title,
    Playing,
    Dying,
    Complete,
    GameOver,
    NameEntry,
}

const TABLE_SIZE: usize = 5;
const SCORE_FILE: &str = "scramble_scores.txt";

fn load_scores() -> Vec<(String, u32)> {
    let mut v: Vec<(String, u32)> = std::fs::read_to_string(SCORE_FILE)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| {
            let (n, s) = l.split_once(' ')?;
            Some((n.chars().take(3).collect(), s.trim().parse().ok()?))
        })
        .collect();
    if v.is_empty() {
        v = [("AAA", 10000), ("BBB", 8000), ("CCC", 6000), ("DDD", 4000), ("EEE", 2000)]
            .iter()
            .map(|(n, s)| (n.to_string(), *s))
            .collect();
    }
    v.sort_by(|a, b| b.1.cmp(&a.1));
    v.truncate(TABLE_SIZE);
    v
}

struct Game {
    table: Vec<(String, u32)>,
    entry: String,
    rank: usize,
    t: Terrain,
    state: State,
    timer: f32,
    time: f32,
    scroll: f32,
    speed: f32,
    sx: f32,
    sy: f32,
    lasers: Vec<[f32; 3]>,
    bombs: Vec<[f32; 4]>,
    parts: Vec<P>,
    score: u32,
    hi: u32,
    lives: i32,
    fuel: f32,
    loops: u32,
    cp: usize,
    cooldown: f32,
    invuln: f32,
    rng: Rng,
    stars: Vec<(f32, f32, f32)>,
    shots: u32,
    bombs_dropped: u32,
    kills: u32,
    hud_drawn: bool,
    sfx: Vec<u8>,
    alarm_t: f32,
}

fn overlap(a: &Rect, b: &Rect) -> bool {
    a.x < b.x + b.w && a.x + a.w > b.x && a.y < b.y + b.h && a.y + a.h > b.y
}

impl Game {
    fn new() -> Game {
        let mut rng = Rng(0xDEADBEEF12345);
        let stars = (0..48).map(|_| (rng.range(0.0, W), rng.range(TOP, BOT), rng.range(0.05, 0.3))).collect();
        let table = load_scores();
        Game {
            hi: table[0].1,
            table,
            entry: String::new(),
            rank: 0,
            t: gen(),
            state: State::Title,
            timer: 0.0,
            time: 0.0,
            scroll: 0.0,
            speed: BASE_SPEED,
            sx: 30.0,
            sy: 110.0,
            lasers: vec![],
            bombs: vec![],
            parts: vec![],
            score: 0,
            lives: 3,
            fuel: FUEL_MAX,
            loops: 0,
            cp: 0,
            cooldown: 0.0,
            invuln: 0.0,
            rng,
            stars,
            shots: 0,
            bombs_dropped: 0,
            kills: 0,
            hud_drawn: false,
            sfx: vec![],
            alarm_t: 0.0,
        }
    }

    fn submit_name(&mut self) {
        let mut name = self.entry.clone();
        while name.len() < 3 {
            name.push('_');
        }
        self.table.insert(self.rank, (name, self.score));
        self.table.truncate(TABLE_SIZE);
        let text: String = self.table.iter().map(|e| format!("{} {}\n", e.0, e.1)).collect();
        let _ = std::fs::write(SCORE_FILE, text);
        self.state = State::GameOver;
        self.timer = 5.0;
    }

    fn draw_table(&self, v: &View, y: f32) {
        v.text("HIGH SCORE TABLE", 78.0, y, 10.0, Color::new(1.0, 0.8, 0.1, 1.0));
        for (i, e) in self.table.iter().enumerate() {
            let c = if self.state == State::GameOver && i == self.rank { GREEN } else { WHITE };
            v.text(&format!("{}. {}  {:06}", i + 1, e.0, e.1), 84.0, y + 14.0 + i as f32 * 11.0, 9.0, c);
        }
    }

    fn start_game(&mut self) {
        self.score = 0;
        self.lives = 3;
        self.loops = 0;
        self.cp = 0;
        self.restart_run(0.0);
        self.state = State::Playing;
    }

    fn col(wx: f32) -> usize {
        ((wx / COL).floor().max(0.0) as usize).min(NCOLS - 1)
    }

    fn restart_run(&mut self, scroll: f32) {
        self.t = gen();
        self.scroll = scroll;
        self.t.ents.retain(|e| e.x > scroll - 10.0);
        self.speed = BASE_SPEED * (1.0 + 0.1 * self.loops.min(5) as f32);
        self.fuel = FUEL_MAX;
        self.lasers.clear();
        self.bombs.clear();
        self.sx = 30.0;
        let c = Game::col(scroll + 30.0);
        self.sy = ((self.t.ceil[c].max(TOP) + self.t.ground[c]) / 2.0).clamp(24.0, 190.0);
        self.invuln = 1.5;
    }

    fn boom(&mut self, x: f32, y: f32, n: usize, c: Color) {
        for _ in 0..n {
            let a = self.rng.range(0.0, 6.283);
            let s = self.rng.range(10.0, 60.0);
            let life = self.rng.range(0.3, 0.9);
            self.parts.push(P { x, y, vx: a.cos() * s, vy: a.sin() * s, life, c });
        }
    }

    fn die(&mut self) {
        let (wx, wy) = (self.scroll + self.sx, self.sy);
        self.boom(wx, wy, 40, WHITE);
        self.boom(wx, wy, 20, ORANGE);
        self.lives -= 1;
        self.sfx.push(3);
        self.state = State::Dying;
        self.timer = 1.6;
        self.hi = self.hi.max(self.score);
    }

    fn update(&mut self, dt: f32, inp: Input) {
        self.time += dt;
        for p in &mut self.parts {
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.life -= dt;
        }
        self.parts.retain(|p| p.life > 0.0);
        match self.state {
            State::Title => {
                if inp.fire || inp.bomb {
                    self.start_game();
                }
                return;
            }
            State::Dying => {
                self.timer -= dt;
                if self.timer <= 0.0 {
                    if self.lives <= 0 {
                        let pos = self.table.iter().position(|e| self.score > e.1);
                        match pos {
                            Some(p) if self.score > 0 => {
                                self.rank = p;
                                self.entry.clear();
                                self.state = State::NameEntry;
                            }
                            _ => {
                                self.rank = usize::MAX;
                                self.state = State::GameOver;
                                self.timer = 4.0;
                            }
                        }
                    } else {
                        let s = (self.cp * SEC) as f32 * COL;
                        self.restart_run(s);
                        self.state = State::Playing;
                    }
                }
                return;
            }
            State::NameEntry => return,
            State::GameOver => {
                self.timer -= dt;
                if self.timer <= 0.0 {
                    self.state = State::Title;
                }
                return;
            }
            State::Complete => {
                self.timer -= dt;
                if self.timer <= 0.0 {
                    self.loops += 1;
                    self.cp = 0;
                    self.restart_run(0.0);
                    self.state = State::Playing;
                }
                return;
            }
            State::Playing => {}
        }

        self.invuln = (self.invuln - dt).max(0.0);
        self.scroll = (self.scroll + self.speed * dt).min(WORLD - W);
        let dx = (inp.right as i32 - inp.left as i32) as f32 * 70.0 * dt;
        let mut dy = (inp.down as i32 - inp.up as i32) as f32 * 60.0 * dt;
        if self.fuel <= 0.0 {
            dy = 40.0 * dt;
        }
        self.sx = (self.sx + dx).clamp(8.0, 150.0);
        self.sy = (self.sy + dy).clamp(22.0, 196.0);
        self.fuel = (self.fuel - FUEL_DRAIN * dt).max(0.0);
        self.alarm_t -= dt;
        if self.fuel < 25.0 && self.alarm_t <= 0.0 {
            self.sfx.push(4);
            self.alarm_t = 0.6;
        }

        self.cooldown -= dt;
        if inp.fire && self.cooldown <= 0.0 && self.lasers.len() < 4 {
            let wx = self.scroll + self.sx + 7.0;
            self.lasers.push([wx, self.sy, wx]);
            self.cooldown = 0.12;
            self.shots += 1;
            self.sfx.push(0);
        }
        if inp.bomb && self.bombs.len() < 2 {
            self.bombs.push([self.scroll + self.sx, self.sy + 3.0, self.speed + 35.0, 0.0]);
            self.bombs_dropped += 1;
            self.sfx.push(1);
        }

        for l in &mut self.lasers {
            l[0] += 220.0 * dt;
        }
        let t = &self.t;
        self.lasers.retain(|l| {
            let c = Game::col(l[0]);
            l[0] - l[2] < 90.0 && l[0] < WORLD && t.ground[c] > l[1] && !(t.ceil[c] > TOP && t.ceil[c] > l[1])
        });
        let mut splash = vec![];
        for b in &mut self.bombs {
            b[3] += 140.0 * dt;
            b[0] += b[2] * dt;
            b[1] += b[3] * dt;
            let c = Game::col(b[0]);
            if t.ground[c] <= b[1] {
                splash.push((b[0], b[1]));
                b[1] = 1e9;
            } else if b[1] > 230.0 {
                b[1] = 1e9;
            }
        }
        self.bombs.retain(|b| b[1] < 1e8);
        for (x, y) in splash {
            self.boom(x, y, 8, ORANGE);
        }

        // enemies
        let pwx = self.scroll + self.sx;
        let scroll = self.scroll;
        for e in &mut self.t.ents {
            if e.air() && !e.active && e.x <= scroll + W + 10.0 {
                e.active = true;
            }
            if !e.active && !e.air() {
                e.active = true;
            }
            if !e.active {
                continue;
            }
            match e.kind {
                Kind::Rocket => {
                    let d = e.x - pwx;
                    if !e.launched && e.can_launch && d < e.trig && d > -10.0 && e.x < scroll + W {
                        e.launched = true;
                        e.vy = -30.0;
                    }
                    if e.launched {
                        e.vy = (e.vy - 120.0 * dt).max(-110.0);
                        e.y += e.vy * dt;
                    }
                }
                Kind::Ufo => {
                    e.x += e.vx * dt;
                    e.phase += dt * 3.0;
                    e.y = e.y0 + e.amp * e.phase.sin();
                }
                Kind::Meteor => {
                    e.x += e.vx * dt;
                    e.y += e.vy * dt;
                }
                _ => {}
            }
        }
        self.t.ents.retain(|e| {
            !(e.active && (e.x < scroll - 40.0 || e.y < TOP - 10.0 || (e.kind == Kind::Meteor && e.y > BOT)))
        });

        let mut killed = vec![];
        for (i, e) in self.t.ents.iter().enumerate() {
            if !e.active || e.x < scroll - 20.0 || e.x > scroll + W + 20.0 {
                continue;
            }
            let r = e.rect();
            let mut hit = false;
            for l in &mut self.lasers {
                if overlap(&r, &Rect::new(l[0] - 10.0, l[1] - 1.0, 10.0, 2.0)) {
                    hit = true;
                    l[0] = 1e9;
                }
            }
            for b in &mut self.bombs {
                if overlap(&r, &Rect::new(b[0] - 3.0, b[1] - 3.0, 6.0, 6.0)) {
                    hit = true;
                    b[1] = 1e9;
                }
            }
            if hit {
                killed.push(i);
            }
        }
        self.lasers.retain(|l| l[0] < 1e8);
        self.bombs.retain(|b| b[1] < 1e8);
        let mut done = false;
        for &i in killed.iter().rev() {
            let e = self.t.ents.remove(i);
            let pts = match e.kind {
                Kind::Rocket => if e.launched { 80 } else { 50 },
                Kind::Tank => 150,
                Kind::Mystery => 100,
                Kind::Ufo => 100,
                Kind::Meteor => 80,
                Kind::Base => 800,
            };
            self.score += pts;
            self.kills += 1;
            self.sfx.push(2);
            if e.kind == Kind::Tank {
                self.fuel = (self.fuel + FUEL_TANK).min(FUEL_MAX);
            }
            if e.kind == Kind::Base {
                done = true;
            }
            let cy = if e.air() { e.y } else { e.y - 6.0 };
            let col = if e.kind == Kind::Tank { YELLOW } else { ORANGE };
            self.boom(e.x, cy, if e.kind == Kind::Base { 60 } else { 16 }, col);
        }
        if self.score > self.hi {
            self.hi = self.score;
        }
        if done {
            self.state = State::Complete;
            self.timer = 3.0;
            return;
        }

        let sec = Game::col(pwx) / SEC;
        self.cp = self.cp.max(sec);

        if self.invuln <= 0.0 {
            let me = Rect::new(pwx - 7.0, self.sy - 3.0, 14.0, 6.0);
            let mut dead = self.t.ents.iter().any(|e| e.active && overlap(&me, &e.rect()));
            let c0 = Game::col(pwx - 7.0);
            let c1 = Game::col(pwx + 7.0);
            for c in c0..=c1 {
                if self.t.ground[c] < self.sy + 3.0 || (self.t.ceil[c] > TOP && self.t.ceil[c] > self.sy - 3.0) {
                    dead = true;
                }
            }
            if dead {
                self.die();
            }
        }
    }

    fn draw(&mut self, v: &View) {
        clear_background(BLACK);
        let sc = self.scroll;
        for s in &self.stars {
            let x = (s.0 - sc * s.2).rem_euclid(W);
            v.rect(x, s.1, 1.0, 1.0, Color::new(0.6, 0.6, 0.7, 1.0));
        }
        let c0 = (sc / COL).floor() as usize;
        let cols = [
            Color::new(0.65, 0.35, 0.1, 1.0),
            Color::new(0.2, 0.5, 0.25, 1.0),
            Color::new(0.5, 0.3, 0.65, 1.0),
            Color::new(0.25, 0.45, 0.75, 1.0),
            Color::new(0.6, 0.6, 0.65, 1.0),
            Color::new(0.75, 0.25, 0.25, 1.0),
        ];
        for c in c0..(c0 + 66).min(NCOLS) {
            let x = c as f32 * COL - sc;
            let col = cols[c / SEC];
            let g = self.t.ground[c];
            v.rect(x, g, COL + 0.5, BOT - g, col);
            v.rect(x, g, COL + 0.5, 2.0, Color::new((col.r + 0.3).min(1.0), (col.g + 0.3).min(1.0), (col.b + 0.3).min(1.0), 1.0));
            if self.t.ceil[c] > TOP {
                v.rect(x, TOP, COL + 0.5, self.t.ceil[c] - TOP, col);
                v.rect(x, self.t.ceil[c] - 2.0, COL + 0.5, 2.0, Color::new((col.r + 0.3).min(1.0), (col.g + 0.3).min(1.0), (col.b + 0.3).min(1.0), 1.0));
            }
        }
        for e in &self.t.ents {
            if !e.active {
                continue;
            }
            let x = e.x - sc;
            if x < -30.0 || x > W + 30.0 {
                continue;
            }
            let (w, h) = e.size();
            match e.kind {
                Kind::Rocket => {
                    let y = e.y;
                    v.rect(x - 3.0, y - h + 4.0, 6.0, h - 4.0, Color::new(0.9, 0.15, 0.15, 1.0));
                    v.tri(x - 3.0, y - h + 4.0, x + 3.0, y - h + 4.0, x, y - h, WHITE);
                    v.rect(x - 4.0, y - 4.0, 2.0, 4.0, Color::new(0.9, 0.9, 0.2, 1.0));
                    v.rect(x + 2.0, y - 4.0, 2.0, 4.0, Color::new(0.9, 0.9, 0.2, 1.0));
                    if e.launched {
                        v.rect(x - 1.0, y, 2.0, 5.0, ORANGE);
                    }
                }
                Kind::Tank => {
                    v.rect(x - w / 2.0, e.y - h, w, h, Color::new(0.85, 0.7, 0.1, 1.0));
                    v.rect(x - w / 2.0 + 2.0, e.y - h + 2.0, w - 4.0, 3.0, Color::new(0.5, 0.35, 0.0, 1.0));
                    v.text("F", x - 2.5, e.y - 2.0, 8.0, BLACK);
                }
                Kind::Mystery => {
                    v.rect(x - w / 2.0, e.y - h, w, h, Color::new(0.8, 0.2, 0.8, 1.0));
                    v.text("?", x - 2.5, e.y - 2.0, 9.0, WHITE);
                }
                Kind::Ufo => {
                    v.rect(x - 7.0, e.y - 1.0, 14.0, 3.0, Color::new(0.2, 0.9, 0.9, 1.0));
                    v.rect(x - 3.0, e.y - 4.0, 6.0, 3.0, Color::new(0.9, 0.9, 0.9, 1.0));
                }
                Kind::Meteor => {
                    v.rect(x - 4.0, e.y - 3.0, 8.0, 6.0, Color::new(1.0, 0.5, 0.1, 1.0));
                    v.rect(x + 4.0, e.y - 1.0, 8.0, 2.0, Color::new(1.0, 0.8, 0.3, 1.0));
                }
                Kind::Base => {
                    v.rect(x - 12.0, e.y - 18.0, 24.0, 18.0, Color::new(0.8, 0.8, 0.9, 1.0));
                    v.rect(x - 6.0, e.y - 18.0, 12.0, 6.0, Color::new(0.3, 0.3, 0.8, 1.0));
                    v.text("BASE", x - 10.0, e.y - 3.0, 7.0, BLACK);
                }
            }
        }
        for l in &self.lasers {
            v.rect(l[0] - 10.0 - sc, l[1] - 0.5, 10.0, 1.5, Color::new(1.0, 1.0, 0.4, 1.0));
        }
        for b in &self.bombs {
            v.rect(b[0] - 2.0 - sc, b[1] - 2.0, 4.0, 4.0, Color::new(1.0, 0.6, 0.1, 1.0));
        }
        for p in &self.parts {
            v.rect(p.x - sc, p.y, 2.0, 2.0, p.c);
        }
        if matches!(self.state, State::Playing | State::Complete)
            && (self.invuln <= 0.0 || (self.time * 12.0) as i32 % 2 == 0)
        {
            let (x, y) = (self.sx, self.sy);
            v.tri(x - 7.0, y - 3.0, x - 7.0, y + 3.0, x + 7.0, y + 1.0, Color::new(0.9, 0.9, 1.0, 1.0));
            v.rect(x - 7.0, y - 4.0, 4.0, 2.0, Color::new(0.2, 0.7, 1.0, 1.0));
            v.rect(x - 2.0, y - 2.0, 4.0, 2.0, Color::new(1.0, 0.3, 0.3, 1.0));
        }
        self.draw_hud(v);
        let cx = |s: &str, sz: f32| W / 2.0 - s.len() as f32 * sz * 0.25;
        match self.state {
            State::Title => {
                v.rect(30.0, 40.0, 196.0, 135.0, Color::new(0.0, 0.0, 0.0, 0.85));
                v.text("SCRAMBLE", cx("SCRAMBLE", 24.0), 66.0, 24.0, Color::new(1.0, 0.8, 0.1, 1.0));
                if (self.time / 4.0) as i32 % 2 == 0 {
                    v.text("ARROWS: MOVE", 62.0, 100.0, 9.0, WHITE);
                    v.text("Z / SPACE: LASER", 62.0, 112.0, 9.0, WHITE);
                    v.text("X: BOMB", 62.0, 124.0, 9.0, WHITE);
                } else {
                    self.draw_table(v, 90.0);
                }
                if (self.time * 2.0) as i32 % 2 == 0 {
                    v.text("PRESS FIRE TO START", cx("PRESS FIRE TO START", 10.0), 160.0, 10.0, Color::new(0.4, 1.0, 0.4, 1.0));
                }
            }
            State::GameOver => {
                v.rect(40.0, 40.0, 176.0, 130.0, Color::new(0.0, 0.0, 0.0, 0.85));
                v.text("GAME OVER", cx("GAME OVER", 16.0), 62.0, 16.0, RED);
                self.draw_table(v, 90.0);
            }
            State::NameEntry => {
                v.rect(40.0, 50.0, 176.0, 110.0, Color::new(0.0, 0.0, 0.0, 0.9));
                v.text("NEW HIGH SCORE!", 70.0, 72.0, 12.0, Color::new(1.0, 0.8, 0.1, 1.0));
                v.text(&format!("RANK {}  SCORE {:06}", self.rank + 1, self.score), 66.0, 90.0, 9.0, WHITE);
                v.text("ENTER YOUR INITIALS:", 66.0, 108.0, 9.0, WHITE);
                let mut n = self.entry.clone();
                while n.len() < 3 {
                    n.push('_');
                }
                v.text(&n, 108.0, 130.0, 18.0, GREEN);
                v.text("PRESS ENTER", 90.0, 150.0, 9.0, Color::new(0.4, 1.0, 0.4, 1.0));
            }
            State::Complete => v.text("MISSION COMPLETE", cx("MISSION COMPLETE", 14.0), 110.0, 14.0, GREEN),
            _ => {}
        }
    }

    fn draw_hud(&mut self, v: &View) {
        v.rect(0.0, 0.0, W, TOP, BLACK);
        v.rect(0.0, BOT, W, H - BOT, BLACK);
        v.text("1UP", 12.0, 7.0, 8.0, Color::new(1.0, 0.3, 0.3, 1.0));
        v.text(&format!("{:06}", self.score), 12.0, 14.0, 8.0, WHITE);
        v.text("HIGH SCORE", 100.0, 7.0, 8.0, Color::new(1.0, 0.3, 0.3, 1.0));
        v.text(&format!("{:06}", self.hi), 108.0, 14.0, 8.0, WHITE);
        v.text(&format!("LOOP {}", self.loops + 1), 205.0, 7.0, 8.0, Color::new(0.6, 0.8, 1.0, 1.0));
        let sec = (Game::col(self.scroll + self.sx) / SEC).min(5);
        for i in 0..6 {
            let on = i <= sec;
            let c = if on { Color::new(0.2, 0.9, 0.3, 1.0) } else { Color::new(0.3, 0.3, 0.3, 1.0) };
            v.rect(8.0 + i as f32 * 14.0, 204.0, 12.0, 6.0, c);
        }
        v.text("STAGE", 94.0, 210.0, 7.0, WHITE);
        v.text("FUEL", 8.0, 220.0, 8.0, Color::new(1.0, 0.8, 0.2, 1.0));
        v.rect(34.0, 213.0, 100.0, 7.0, Color::new(0.25, 0.25, 0.25, 1.0));
        let fc = if self.fuel < 25.0 { RED } else { Color::new(1.0, 0.8, 0.2, 1.0) };
        v.rect(34.0, 213.0, self.fuel.clamp(0.0, FUEL_MAX), 7.0, fc);
        for i in 0..self.lives.max(0) {
            v.tri(150.0 + i as f32 * 12.0, 212.0, 150.0 + i as f32 * 12.0, 218.0, 160.0 + i as f32 * 12.0, 215.0, Color::new(0.9, 0.9, 1.0, 1.0));
        }
        self.hud_drawn = true;
    }
}

struct View {
    s: f32,
    ox: f32,
    oy: f32,
}

impl View {
    fn new() -> View {
        let s = (screen_width() / W).min(screen_height() / H);
        View { s, ox: (screen_width() - W * s) / 2.0, oy: (screen_height() - H * s) / 2.0 }
    }
    fn rect(&self, x: f32, y: f32, w: f32, h: f32, c: Color) {
        draw_rectangle(self.ox + x * self.s, self.oy + y * self.s, w * self.s, h * self.s, c);
    }
    fn tri(&self, x1: f32, y1: f32, x2: f32, y2: f32, x3: f32, y3: f32, c: Color) {
        let p = |x: f32, y: f32| vec2(self.ox + x * self.s, self.oy + y * self.s);
        draw_triangle(p(x1, y1), p(x2, y2), p(x3, y3), c);
    }
    fn text(&self, t: &str, x: f32, y: f32, size: f32, c: Color) {
        draw_text(t, self.ox + x * self.s, self.oy + y * self.s, size * self.s, c);
    }
}

fn conf() -> Conf {
    Conf { window_title: "Scramble".to_owned(), window_width: 768, window_height: 672, ..Default::default() }
}

fn keys() -> Input {
    Input {
        up: is_key_down(KeyCode::Up) || is_key_down(KeyCode::W),
        down: is_key_down(KeyCode::Down) || is_key_down(KeyCode::S),
        left: is_key_down(KeyCode::Left) || is_key_down(KeyCode::A),
        right: is_key_down(KeyCode::Right) || is_key_down(KeyCode::D),
        fire: is_key_down(KeyCode::Z) || is_key_down(KeyCode::Space) || is_key_down(KeyCode::Enter),
        bomb: is_key_pressed(KeyCode::X) || is_key_pressed(KeyCode::LeftControl),
    }
}

#[macroquad::main(conf)]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1).cloned());
    let shot = arg("--screenshot");
    let test = arg("--self-test");
    let mut g = Game::new();
    let sounds = if shot.is_none() && test.is_none() { Some(load_sounds().await) } else { None };
    let mut muted = false;
    let mut music: u8 = 0;
    let mut frame: u32 = 0;
    let (mut x0, mut x_right, mut y_up0, mut y_up1, mut scroll0, mut kills_before) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0u32);

    loop {
        let mut dt = get_frame_time().min(0.05);
        let mut inp = keys();
        if g.state == State::NameEntry {
            while let Some(ch) = get_char_pressed() {
                if ch.is_ascii_alphanumeric() && g.entry.len() < 3 {
                    g.entry.push(ch.to_ascii_uppercase());
                }
            }
            if is_key_pressed(KeyCode::Backspace) {
                g.entry.pop();
            }
            if is_key_pressed(KeyCode::Enter) && !g.entry.is_empty() {
                g.submit_name();
            }
            inp = Input::default();
        }
        if shot.is_some() {
            if frame == 0 {
                g.start_game();
                g.invuln = 1e9;
            }
            inp = Input { fire: frame % 10 < 5, bomb: frame % 30 == 0, right: frame > 40 && frame < 80, ..Default::default() };
            dt = 1.0 / 60.0;
        }
        if test.is_some() {
            dt = 1.0 / 60.0;
            if frame == 0 {
                g.start_game();
                g.invuln = 1e9;
                x0 = g.sx;
                scroll0 = g.scroll;
            }
            inp = Input { fire: true, bomb: frame % 30 == 0, ..Default::default() };
            if frame < 60 {
                inp.right = true;
            } else if frame < 120 {
                inp.up = true;
            } else if frame < 200 {
                inp.down = true;
            }
            if frame == 60 {
                x_right = g.sx;
            }
            if frame == 61 {
                y_up0 = g.sy;
            }
            if frame == 120 {
                y_up1 = g.sy;
            }
            if frame == 200 {
                let mut e = Ent::new(Kind::Ufo, g.scroll + g.sx + 70.0, g.sy);
                e.active = true;
                e.vx = 0.0;
                g.t.ents.push(e);
                kills_before = g.kills;
            }
        }
        g.update(dt, inp);
        if let Some(s) = &sounds {
            if is_key_pressed(KeyCode::M) {
                muted = !muted;
                stop_sound(&s.intro);
                stop_sound(&s.bgm);
                music = 0;
            }
            for code in g.sfx.drain(..) {
                if muted {
                    continue;
                }
                let snd = match code {
                    0 => &s.laser,
                    1 => &s.bomb,
                    2 => &s.boom,
                    3 => &s.die,
                    _ => &s.alarm,
                };
                play_sound(snd, PlaySoundParams { looped: false, volume: 1.0 });
            }
            let want = match g.state {
                State::Title => 1,
                State::Playing | State::Complete => 2,
                _ => 0,
            };
            if muted || want != music {
                stop_sound(&s.intro);
                stop_sound(&s.bgm);
                music = 0;
                if !muted && want != 0 {
                    let m = if want == 1 { &s.intro } else { &s.bgm };
                    play_sound(m, PlaySoundParams { looped: true, volume: 0.8 });
                    music = want;
                }
            }
        } else {
            g.sfx.clear();
        }
        let v = View::new();
        g.draw(&v);

        frame += 1;
        if let Some(p) = &shot {
            if frame >= 120 {
                get_screen_data().export_png(p);
                std::process::exit(0);
            }
        }
        if let Some(p) = &test {
            if frame >= 300 {
                let moved = x_right - x0;
                let scrolled = g.scroll - scroll0;
                let climbed = y_up0 - y_up1;
                let hit = g.kills > kills_before;
                let s = format!(
                    "{{\"version\": 1, \"steps\": [\n{{\"step\": \"move\", \"passed\": {}, \"detail\": \"ship moved {:.1} px right and {:.1} px up; world scrolled {:.1} px\"}},\n{{\"step\": \"act\", \"passed\": {}, \"detail\": \"fired {} laser shots and {} bombs; target in line shot down: {}; {} kills\"}},\n{{\"step\": \"hud\", \"passed\": {}, \"detail\": \"score {}, fuel {:.0}, lives {} and stage bar are drawn\"}}\n]}}\n",
                    moved > 10.0 && climbed > 10.0 && scrolled > 10.0,
                    moved,
                    climbed,
                    scrolled,
                    g.shots > 0 && g.bombs_dropped > 0 && hit,
                    g.shots,
                    g.bombs_dropped,
                    hit,
                    g.kills,
                    g.hud_drawn,
                    g.score,
                    g.fuel,
                    g.lives
                );
                let _ = std::fs::write(p, s);
                std::process::exit(0);
            }
        }
        next_frame().await;
    }
}
