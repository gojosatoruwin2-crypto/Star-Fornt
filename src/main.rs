// Звёздный рубеж — порт на Rust (macroquad). Этап 1: ядро игры.
use macroquad::prelude::*;
use macroquad::rand::gen_range;

const VH: f32 = 800.0;
const BTN_R: f32 = 34.0;
const SCORE_BY_KIND: [u64; 10] = [10, 15, 20, 60, 12, 0, 0, 0, 0, 1500];

fn rf(a: f32, b: f32) -> f32 {
    gen_range(a, b)
}
fn chance(p: f32) -> bool {
    rf(0.0, 1.0) < p
}
fn col(r: u8, g: u8, b: u8, a: f32) -> Color {
    Color::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, a)
}
fn dirv(a: f32, s: f32) -> Vec2 {
    vec2(a.cos() * s, a.sin() * s)
}
fn aim(from: Vec2, to: Vec2) -> f32 {
    let d = to - from;
    d.y.atan2(d.x)
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    Menu,
    Play,
    Perk,
    Station,
    Over,
}

#[derive(Clone, Copy, PartialEq)]
enum Perk {
    Guns,
    Rate,
    Drone,
    Repair,
    Bombs,
    Magnet,
    Shield,
    Pierce,
    Wide,
    Dash,
    Reson,
    Missile,
    Chain,
}

const PERKS: [Perk; 13] = [
    Perk::Guns,
    Perk::Rate,
    Perk::Drone,
    Perk::Repair,
    Perk::Bombs,
    Perk::Magnet,
    Perk::Shield,
    Perk::Pierce,
    Perk::Wide,
    Perk::Dash,
    Perk::Reson,
    Perk::Missile,
    Perk::Chain,
];

impl Perk {
    fn name(self) -> &'static str {
        match self {
            Perk::Guns => "Усиленные пушки",
            Perk::Rate => "Скорострельность",
            Perk::Drone => "Дрон-спутник",
            Perk::Repair => "Ремонт",
            Perk::Bombs => "Запас бомб",
            Perk::Magnet => "Магнит",
            Perk::Shield => "Стартовый щит",
            Perk::Pierce => "Пробивные снаряды",
            Perk::Wide => "Широкий залп",
            Perk::Dash => "Форсаж",
            Perk::Reson => "Резонанс",
            Perk::Missile => "Ракеты",
            Perk::Chain => "Цепная молния",
        }
    }
    fn desc(self) -> &'static str {
        match self {
            Perk::Guns => "+25% урона",
            Perk::Rate => "Стреляешь на 15% чаще",
            Perk::Drone => "Помощник летает рядом и стреляет",
            Perk::Repair => "+1 макс. HP и лечение на 2",
            Perk::Bombs => "+2 бомбы",
            Perk::Magnet => "Предметы летят издалека",
            Perk::Shield => "+4 с щита в начале каждой волны",
            Perk::Pierce => "Пуля пробивает ещё одного врага",
            Perk::Wide => "+1 пуля в залпе",
            Perk::Dash => "Рывок заряжается на 30% быстрее",
            Perk::Reson => "Касание пуль даёт вдвое больше энергии",
            Perk::Missile => "Самонаводящиеся ракеты",
            Perk::Chain => "Пули с шансом бьют соседа цели",
        }
    }
}

struct Player {
    pos: Vec2,
    dir: Vec2,
    hp: i32,
    mhp: i32,
    inv: f32,
    shield: f32,
    rapid: f32,
    bombs: i32,
    dmg: f32,
    cd: f32,
    rate: f32,
    wl: i32,
    drones: i32,
    drone_cd: f32,
    mag: i32,
    pierce: i32,
    start_shield: f32,
    dash_cd: f32,
    dash_rate: f32,
    dash_t: f32,
    mis: i32,
    mis_cd: f32,
    chain: i32,
    reson: bool,
}

impl Player {
    fn new(vw: f32) -> Self {
        Player {
            pos: vec2(vw / 2.0, VH - 140.0),
            dir: vec2(0.0, -1.0),
            hp: 4,
            mhp: 4,
            inv: 1.0,
            shield: 0.0,
            rapid: 0.0,
            bombs: 2,
            dmg: 1.0,
            cd: 0.0,
            rate: 0.22,
            wl: 1,
            drones: 0,
            drone_cd: 0.0,
            mag: 0,
            pierce: 0,
            start_shield: 0.0,
            dash_cd: 0.0,
            dash_rate: 3.2,
            dash_t: 0.0,
            mis: 0,
            mis_cd: 0.0,
            chain: 0,
            reson: false,
        }
    }
}

struct Bullet {
    pos: Vec2,
    vel: Vec2,
    dmg: f32,
    pierce: i32,
    missile: bool,
    hit: Vec<u32>,
    dead: bool,
}

struct Enemy {
    id: u32,
    pos: Vec2,
    bx: f32,
    hp: f32,
    mhp: f32,
    kind: u8,
    t: f32,
    cd: f32,
    r: f32,
    fl: f32,
    phase: u32,
}

struct EBullet {
    pos: Vec2,
    vel: Vec2,
    r: f32,
    grazed: bool,
    dead: bool,
}

struct Pickup {
    pos: Vec2,
    kind: u8,
}

struct Debris {
    pos: Vec2,
    vel: Vec2,
    r: f32,
    hp: f32,
    a: f32,
    w: f32,
}

struct Defense {
    dfi: usize,
    hp: i32,
    t: f32,
}

struct Body {
    name: &'static str,
    at: f64,
    hp: i32,
    dur: f32,
    c: [u8; 3],
    kind: u8, // 0 — планета, 1 — газовый гигант, 2 — Солнце
}

const DF: [Body; 8] = [
    Body { name: "Меркурий", at: 8000.0, hp: 8, dur: 30.0, c: [150, 140, 128], kind: 0 },
    Body { name: "Венера", at: 14000.0, hp: 8, dur: 30.0, c: [215, 154, 60], kind: 0 },
    Body { name: "Марс", at: 30000.0, hp: 9, dur: 30.0, c: [196, 73, 42], kind: 0 },
    Body { name: "Юпитер", at: 45000.0, hp: 10, dur: 30.0, c: [196, 138, 88], kind: 1 },
    Body { name: "Сатурн", at: 55000.0, hp: 10, dur: 30.0, c: [209, 173, 99], kind: 1 },
    Body { name: "Уран", at: 70000.0, hp: 10, dur: 30.0, c: [82, 185, 207], kind: 1 },
    Body { name: "Нептун", at: 85000.0, hp: 11, dur: 30.0, c: [47, 85, 214], kind: 1 },
    Body { name: "Солнце", at: 95000.0, hp: 15, dur: 40.0, c: [255, 194, 51], kind: 2 },
];

// Станции: 20k, 40k, 60k, 80k, дальше расстояния растут всё сильнее.
fn st_at(i: usize) -> f64 {
    if i < 4 {
        20000.0 * (i as f64 + 1.0)
    } else {
        80000.0 * 1.45f64.powi(i as i32 - 3)
    }
}

fn fmt_km(v: f64) -> String {
    let s = (v as u64).to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(' ');
        }
        out.push(ch);
    }
    out
}

fn consoles(vw: f32) -> [(Vec2, &'static str, [u8; 3]); 4] {
    [
        (vec2(vw * 0.22, 230.0), "Ремонт", [93, 255, 176]),
        (vec2(vw * 0.78, 230.0), "Улучшение", [192, 139, 255]),
        (vec2(vw * 0.5, 440.0), "Подарок", [255, 211, 107]),
        (vec2(vw * 0.5, 700.0), "Выход", [141, 255, 160]),
    ]
}

struct Fx {
    pos: Vec2,
    vel: Vec2,
    life: f32,
    max: f32,
    color: Color,
    size: f32,
}

fn ebl(pos: Vec2, ang: f32, sp: f32) -> EBullet {
    EBullet { pos, vel: dirv(ang, sp), r: 5.0, grazed: false, dead: false }
}

fn burst(fx: &mut Vec<Fx>, pos: Vec2, c: Color, n: usize, sp: f32) {
    if fx.len() > 700 {
        return;
    }
    for _ in 0..n {
        let a = rf(0.0, 6.283);
        let s = rf(sp * 0.3, sp);
        fx.push(Fx { pos, vel: dirv(a, s), life: 0.7, max: 0.7, color: c, size: rf(1.5, 3.5) });
    }
}

struct Ui {
    font: Font,
    k: f32,
}

impl Ui {
    fn fs(&self, size: f32) -> u16 {
        (size * self.k).max(1.0) as u16
    }
    fn text(&self, s: &str, x: f32, y: f32, size: f32, c: Color) {
        draw_text_ex(
            s,
            x,
            y,
            TextParams {
                font: Some(&self.font),
                font_size: self.fs(size),
                font_scale: 1.0 / self.k,
                color: c,
                ..Default::default()
            },
        );
    }
    fn width(&self, s: &str, size: f32) -> f32 {
        measure_text(s, Some(&self.font), self.fs(size), 1.0 / self.k).width
    }
    fn center(&self, s: &str, cx: f32, y: f32, size: f32, c: Color) {
        let w = self.width(s, size);
        self.text(s, cx - w / 2.0, y, size, c);
    }
}

struct Input {
    delta: Vec2,
    bomb: bool,
    dash: bool,
    tap: Option<Vec2>,
}

fn to_virtual(p: Vec2, vw: f32) -> Vec2 {
    vec2(p.x / screen_width() * vw, p.y / screen_height() * VH)
}
fn bomb_btn(vw: f32) -> Vec2 {
    vec2(vw - 48.0, VH - 52.0)
}
fn dash_btn(vw: f32) -> Vec2 {
    vec2(vw - 122.0, VH - 52.0)
}
fn card(vw: f32, i: usize) -> Rect {
    Rect::new(20.0, 190.0 + i as f32 * 135.0, vw - 40.0, 118.0)
}

struct Game {
    state: State,
    vw: f32,
    p: Player,
    bullets: Vec<Bullet>,
    enemies: Vec<Enemy>,
    ebullets: Vec<EBullet>,
    pickups: Vec<Pickup>,
    fx: Vec<Fx>,
    bolts: Vec<(Vec2, Vec2, f32)>,
    stars: Vec<(f32, f32, f32)>,
    wave: i32,
    to_spawn: i32,
    spawn_t: f32,
    boss_pending: bool,
    score: u64,
    best: u64,
    combo: i32,
    kills: u32,
    en: f32,
    od: f32,
    next_id: u32,
    offer: Vec<Perk>,
    banner: String,
    banner_t: f32,
    shake: f32,
    flash: f32,
    t: f32,
    over_delay: f32,
    drag: Option<(u64, Vec2)>,
    alt: f64,
    sti: usize,
    dfi: usize,
    defense: Option<Defense>,
    station: Option<Vec2>,
    debris: Vec<Debris>,
    sp: Vec2,
    used: [bool; 3],
    gift: Vec<Perk>,
    gift_t: f32,
    perk_from_station: bool,
    over_msg: String,
}

impl Game {
    fn new(vw: f32) -> Self {
        let mut stars = Vec::new();
        for _ in 0..80 {
            stars.push((rf(0.0, 600.0), rf(0.0, VH), rf(20.0, 95.0)));
        }
        Game {
            state: State::Menu,
            vw,
            p: Player::new(vw),
            bullets: vec![],
            enemies: vec![],
            ebullets: vec![],
            pickups: vec![],
            fx: vec![],
            bolts: vec![],
            stars,
            wave: 1,
            to_spawn: 0,
            spawn_t: 0.0,
            boss_pending: false,
            score: 0,
            best: 0,
            combo: 0,
            kills: 0,
            en: 0.0,
            od: 0.0,
            next_id: 1,
            offer: vec![],
            banner: String::new(),
            banner_t: 0.0,
            shake: 0.0,
            flash: 0.0,
            t: 0.0,
            over_delay: 0.0,
            drag: None,
            alt: 0.0,
            sti: 0,
            dfi: 0,
            defense: None,
            station: None,
            debris: vec![],
            sp: vec2(vw / 2.0, 620.0),
            used: [false; 3],
            gift: vec![],
            gift_t: 0.0,
            perk_from_station: false,
            over_msg: String::new(),
        }
    }

    fn reset(&mut self) {
        self.p = Player::new(self.vw);
        self.bullets.clear();
        self.enemies.clear();
        self.ebullets.clear();
        self.pickups.clear();
        self.fx.clear();
        self.bolts.clear();
        self.wave = 1;
        self.score = 0;
        self.combo = 0;
        self.kills = 0;
        self.en = 0.0;
        self.od = 0.0;
        self.alt = 0.0;
        self.sti = 0;
        self.dfi = 0;
        self.defense = None;
        self.station = None;
        self.debris.clear();
        self.over_msg.clear();
        self.perk_from_station = false;
        self.state = State::Play;
        self.start_wave();
    }

    fn start_wave(&mut self) {
        let boss = self.wave % 5 == 0;
        self.boss_pending = boss;
        self.to_spawn = if boss { 4 + self.wave / 2 } else { 6 + (self.wave as f32 * 2.5) as i32 };
        self.spawn_t = 0.8;
        self.p.shield = self.p.shield.max(self.p.start_shield);
        self.banner = if boss { format!("Волна {} · БОСС!", self.wave) } else { format!("Волна {}", self.wave) };
        self.banner_t = 2.0;
    }

    fn mult(&self) -> u64 {
        (1 + (self.combo / 5).min(9)) as u64
    }

    fn spawn_enemy(&mut self, kind: u8, x: f32) {
        let scale = 1.0 + 0.12 * (self.wave - 1) as f32;
        let (hp, r) = match kind {
            0 => (2.0 * scale, 14.0),
            1 => (3.0 * scale, 15.0),
            2 => (4.0 * scale, 16.0),
            3 => (14.0 * scale, 24.0),
            4 => (2.0 * scale, 13.0),
            _ => (110.0 + 40.0 * (self.wave / 5) as f32, 52.0),
        };
        let id = self.next_id;
        self.next_id += 1;
        self.enemies.push(Enemy {
            id,
            pos: vec2(x, -40.0),
            bx: x,
            hp,
            mhp: hp,
            kind,
            t: 0.0,
            cd: rf(0.5, 1.5),
            r,
            fl: 0.0,
            phase: 0,
        });
    }

    fn valid_perks(&self) -> Vec<Perk> {
        let p = &self.p;
        PERKS
            .iter()
            .copied()
            .filter(|k| match k {
                Perk::Rate => p.rate > 0.076,
                Perk::Drone => p.drones < 4,
                Perk::Missile => p.mis < 4,
                Perk::Wide => p.wl < 5,
                Perk::Pierce => p.pierce < 5,
                Perk::Chain => p.chain < 4,
                Perk::Magnet => p.mag < 3,
                Perk::Dash => p.dash_rate > 1.2,
                Perk::Shield => p.start_shield < 12.0,
                Perk::Reson => !p.reson,
                _ => true,
            })
            .collect()
    }

    fn offer_perks(&mut self) {
        let mut pool = self.valid_perks();
        self.offer.clear();
        while self.offer.len() < 3 && !pool.is_empty() {
            let i = gen_range(0usize, pool.len());
            self.offer.push(pool.swap_remove(i));
        }
    }

    fn apply_perk(&mut self, k: Perk) {
        let p = &mut self.p;
        match k {
            Perk::Guns => p.dmg *= 1.25,
            Perk::Rate => p.rate = (p.rate * 0.85).max(0.075),
            Perk::Drone => p.drones += 1,
            Perk::Repair => {
                p.mhp += 1;
                p.hp = (p.hp + 2).min(p.mhp);
            }
            Perk::Bombs => p.bombs += 2,
            Perk::Magnet => p.mag += 1,
            Perk::Shield => p.start_shield += 4.0,
            Perk::Pierce => p.pierce += 1,
            Perk::Wide => p.wl += 1,
            Perk::Dash => p.dash_rate *= 0.7,
            Perk::Reson => p.reson = true,
            Perk::Missile => p.mis += 1,
            Perk::Chain => p.chain += 1,
        }
    }

    fn enter_station(&mut self) {
        self.state = State::Station;
        self.sp = vec2(self.vw / 2.0, 640.0);
        self.used = [false; 3];
        self.gift.clear();
        self.gift_t = 0.0;
        self.bullets.clear();
        self.ebullets.clear();
        self.enemies.clear();
        self.debris.clear();
        self.pickups.clear();
        self.banner = "Космическая станция".to_string();
        self.banner_t = 2.0;
    }

    fn near_console(&self) -> Option<usize> {
        for (i, c) in consoles(self.vw).iter().enumerate() {
            if c.0.distance(self.sp) < 62.0 {
                return Some(i);
            }
        }
        None
    }

    fn use_console(&mut self, i: usize) {
        match i {
            0 => {
                if !self.used[0] {
                    self.used[0] = true;
                    self.p.hp = self.p.mhp;
                    self.banner = "Корабль отремонтирован".to_string();
                } else {
                    self.banner = "Уже использовано".to_string();
                }
                self.banner_t = 1.6;
            }
            1 => {
                if !self.used[1] {
                    self.used[1] = true;
                    self.offer_perks();
                    self.perk_from_station = true;
                    self.state = State::Perk;
                } else {
                    self.banner = "Уже использовано".to_string();
                    self.banner_t = 1.6;
                }
            }
            2 => {
                if self.used[2] {
                    self.banner = "Подарок уже получен".to_string();
                    self.banner_t = 1.6;
                    return;
                }
                self.used[2] = true;
                self.gift.clear();
                let n = gen_range(0usize, 3usize);
                for _ in 0..n {
                    let mut pool = self.valid_perks();
                    pool.retain(|k| !self.gift.contains(k));
                    if pool.is_empty() {
                        break;
                    }
                    let k = pool[gen_range(0usize, pool.len())];
                    self.apply_perk(k);
                    self.gift.push(k);
                }
                self.gift_t = 4.0;
                self.flash = 0.4;
            }
            _ => {
                self.state = State::Play;
                self.p.inv = 1.5;
                self.p.pos = vec2(self.vw / 2.0, VH - 140.0);
                self.banner = "Вылет!".to_string();
                self.banner_t = 1.2;
            }
        }
    }

    fn update_station(&mut self, dt: f32, inp: &Input) {
        let vw = self.vw;
        self.gift_t = (self.gift_t - dt).max(0.0);
        self.banner_t = (self.banner_t - dt).max(0.0);
        self.flash = (self.flash - dt).max(0.0);
        self.sp += inp.delta * 1.25;
        self.sp.x = self.sp.x.clamp(34.0, vw - 34.0);
        self.sp.y = self.sp.y.clamp(120.0, VH - 100.0);
        if inp.bomb {
            if let Some(i) = self.near_console() {
                self.use_console(i);
            }
        }
    }

    fn hurt(&mut self) {
        if self.p.inv > 0.0 || self.p.shield > 0.0 || self.state != State::Play {
            return;
        }
        self.p.hp -= 1;
        self.p.inv = 1.3;
        self.combo = 0;
        self.shake = 0.4;
        self.flash = 0.3;
        let pos = self.p.pos;
        burst(&mut self.fx, pos, col(255, 90, 110, 1.0), 20, 220.0);
        if self.p.hp <= 0 {
            self.over_msg.clear();
            self.state = State::Over;
            self.over_delay = 0.9;
            if self.score > self.best {
                self.best = self.score;
            }
            burst(&mut self.fx, pos, col(255, 200, 120, 1.0), 80, 420.0);
        }
    }

    fn drone_pos(&self, i: i32) -> Vec2 {
        let n = self.p.drones.max(1) as f32;
        let a = self.t * 2.0 + i as f32 * 6.283 / n;
        self.p.pos + vec2(a.cos() * 42.0, a.sin() * 16.0 - 6.0)
    }

    fn on_kill(&mut self, e: Enemy) {
        let m = self.mult();
        self.score += SCORE_BY_KIND[e.kind.min(9) as usize] * m;
        self.combo += 1;
        self.kills += 1;
        if self.od <= 0.0 {
            self.en += if e.kind == 9 { 10.0 } else { 1.0 };
            if self.en >= 20.0 {
                self.od = 6.0;
                self.en = 0.0;
                self.banner = "ПЕРЕГРУЗКА!".to_string();
                self.banner_t = 1.5;
            }
        }
        let big = e.kind == 9;
        burst(&mut self.fx, e.pos, col(255, 190, 90, 1.0), if big { 120 } else { 16 }, if big { 480.0 } else { 240.0 });
        self.shake = self.shake.max(if big { 0.9 } else { 0.1 });
        let nd = if big { 8 } else if chance(0.2) { 1 } else { 0 };
        for _ in 0..nd {
            if self.debris.len() < 30 {
                self.debris.push(Debris {
                    pos: e.pos + vec2(rf(-20.0, 20.0), rf(-10.0, 10.0)),
                    vel: vec2(rf(-60.0, 60.0), rf(30.0, 80.0)),
                    r: rf(7.0, 14.0),
                    hp: 3.0,
                    a: rf(0.0, 6.0),
                    w: rf(-3.0, 3.0),
                });
            }
        }
        if big {
            self.banner = "Босс уничтожен!".to_string();
            self.banner_t = 2.0;
            for i in 0..3 {
                let kind = if i == 0 { 0 } else { gen_range(1u8, 5u8) };
                self.pickups.push(Pickup { pos: e.pos + vec2(rf(-40.0, 40.0), rf(-20.0, 20.0)), kind });
            }
        } else if chance(0.10) {
            let r = rf(0.0, 1.0);
            let kind = if r < 0.25 { 0 } else if r < 0.45 { 1 } else if r < 0.65 { 2 } else if r < 0.8 { 3 } else { 4 };
            self.pickups.push(Pickup { pos: e.pos, kind });
        }
    }

    fn update_play(&mut self, dt: f32, inp: &Input) {
        let vw = self.vw;
        self.t += dt;
        let pp0 = self.p.pos;
        let _ = pp0;
        // --- движение игрока ---
        if self.p.dash_t > 0.0 {
            self.p.dash_t -= dt;
            let d = self.p.dir;
            self.p.pos += d * 900.0 * dt;
        } else {
            let mv = inp.delta * 1.25;
            if mv.length() > 0.5 {
                self.p.dir = mv.normalize();
            }
            self.p.pos += mv;
        }
        self.p.pos.x = self.p.pos.x.clamp(18.0, vw - 18.0);
        self.p.pos.y = self.p.pos.y.clamp(90.0, VH - 60.0);

        // --- таймеры ---
        self.p.inv = (self.p.inv - dt).max(0.0);
        self.p.shield = (self.p.shield - dt).max(0.0);
        self.p.rapid = (self.p.rapid - dt).max(0.0);
        self.p.dash_cd = (self.p.dash_cd - dt).max(0.0);
        self.od = (self.od - dt).max(0.0);
        self.shake = (self.shake - dt * 1.5).max(0.0);
        self.flash = (self.flash - dt).max(0.0);
        self.banner_t = (self.banner_t - dt).max(0.0);

        // --- дистанция, защита планет, станции ---
        let boss_alive = self.enemies.iter().any(|e| e.kind == 9);
        if self.defense.is_none() {
            self.alt += 520.0 * dt as f64;
        }
        if self.defense.is_none() && self.station.is_none() && !boss_alive && self.dfi < DF.len() && self.alt >= DF[self.dfi].at {
            self.defense = Some(Defense { dfi: self.dfi, hp: DF[self.dfi].hp, t: 0.0 });
            self.banner = format!("Защити: {}", DF[self.dfi].name);
            self.banner_t = 2.5;
            self.flash = 0.4;
            self.dfi += 1;
        }
        if self.defense.is_none() && self.station.is_none() && !boss_alive && self.alt >= st_at(self.sti) {
            self.station = Some(vec2(rf(vw * 0.3, vw * 0.7), -90.0));
            self.banner = "Космическая станция!".to_string();
            self.banner_t = 2.0;
            while st_at(self.sti) <= self.alt {
                self.sti += 1;
            }
        }
        if let Some(sp) = self.station {
            let np = sp + vec2(0.0, 55.0 * dt);
            if np.distance(self.p.pos) < 66.0 {
                self.station = None;
                self.enter_station();
                return;
            }
            self.station = if np.y > VH + 100.0 { None } else { Some(np) };
        }

        // --- рывок и бомба ---
        if inp.dash && self.p.dash_cd <= 0.0 && self.p.dash_t <= 0.0 {
            self.p.dash_t = 0.2;
            self.p.inv = self.p.inv.max(0.4);
            self.p.dash_cd = self.p.dash_rate;
        }
        if inp.bomb && self.p.bombs > 0 {
            self.p.bombs -= 1;
            self.ebullets.clear();
            for e in self.enemies.iter_mut() {
                e.hp -= if e.kind == 9 { 25.0 } else { 14.0 };
                e.fl = 0.15;
            }
            self.flash = 0.5;
            self.shake = 0.8;
            let pos = self.p.pos;
            burst(&mut self.fx, pos, col(255, 240, 180, 1.0), 60, 520.0);
        }

        // --- стрельба ---
        let rate_mul = if self.p.rapid > 0.0 { 0.6 } else { 1.0 } * if self.od > 0.0 { 0.7 } else { 1.0 };
        self.p.cd -= dt;
        if self.p.cd <= 0.0 {
            self.p.cd = self.p.rate * rate_mul;
            let n = self.p.wl.max(1);
            let pierce = self.p.pierce + if self.od > 0.0 { 2 } else { 0 };
            for i in 0..n {
                let off = i as f32 - (n - 1) as f32 / 2.0;
                self.bullets.push(Bullet {
                    pos: self.p.pos + vec2(off * 11.0, -20.0),
                    vel: vec2(off * 45.0, -780.0),
                    dmg: self.p.dmg * if self.od > 0.0 { 1.5 } else { 1.0 },
                    pierce,
                    missile: false,
                    hit: vec![],
                    dead: false,
                });
            }
        }
        if self.p.drones > 0 {
            self.p.drone_cd -= dt;
            if self.p.drone_cd <= 0.0 {
                self.p.drone_cd = 0.5;
                for i in 0..self.p.drones {
                    let dp = self.drone_pos(i);
                    self.bullets.push(Bullet {
                        pos: dp,
                        vel: vec2(0.0, -700.0),
                        dmg: 0.6 * self.p.dmg,
                        pierce: 0,
                        missile: false,
                        hit: vec![],
                        dead: false,
                    });
                }
            }
        }
        if self.p.mis > 0 {
            self.p.mis_cd -= dt;
            if self.p.mis_cd <= 0.0 {
                self.p.mis_cd = 1.3;
                for i in 0..self.p.mis {
                    let sx = (i as f32 - (self.p.mis - 1) as f32 / 2.0) * 30.0;
                    self.bullets.push(Bullet {
                        pos: self.p.pos + vec2(sx, -10.0),
                        vel: vec2(sx * 4.0, -300.0),
                        dmg: 3.0 * self.p.dmg,
                        pierce: 0,
                        missile: true,
                        hit: vec![],
                        dead: false,
                    });
                }
            }
        }

        // --- пули игрока ---
        for b in self.bullets.iter_mut() {
            if b.missile {
                let mut best: Option<Vec2> = None;
                let mut bd = 1e9f32;
                for e in self.enemies.iter() {
                    let d = e.pos.distance(b.pos);
                    if e.hp > 0.0 && d < bd {
                        bd = d;
                        best = Some(e.pos);
                    }
                }
                if let Some(tp) = best {
                    let want = (tp - b.pos).normalize_or_zero() * 460.0;
                    b.vel = b.vel.lerp(want, (4.0 * dt).min(1.0));
                }
            }
            b.pos += b.vel * dt;
            if b.pos.y < -30.0 || b.pos.y > VH + 30.0 || b.pos.x < -30.0 || b.pos.x > vw + 30.0 {
                b.dead = true;
            }
        }

        // --- спавн врагов ---
        if self.boss_pending {
            self.boss_pending = false;
            self.spawn_enemy(9, vw / 2.0);
        }
        if self.to_spawn > 0 {
            self.spawn_t -= dt;
            if self.spawn_t <= 0.0 {
                self.spawn_t = (1.0 - 0.03 * self.wave as f32).max(0.3);
                self.to_spawn -= 1;
                let max_kind = (1 + self.wave / 2).min(5) as u8;
                let kind = gen_range(0u8, max_kind);
                let x = rf(40.0, vw - 40.0);
                self.spawn_enemy(kind, x);
            }
        }

        // --- ИИ врагов ---
        let pp = self.p.pos;
        let defending = self.defense.is_some();
        let mut new_eb: Vec<EBullet> = Vec::new();
        for e in self.enemies.iter_mut() {
            e.t += dt;
            e.cd -= dt;
            e.fl = (e.fl - dt).max(0.0);
            match e.kind {
                0 => {
                    e.pos.y += 90.0 * dt;
                    e.pos.x = e.bx + (e.t * 1.8).sin() * 40.0;
                }
                1 => {
                    if e.pos.y < 130.0 {
                        e.pos.y += 110.0 * dt;
                    } else {
                        e.pos.x = e.bx + (e.t * 1.2).sin() * 90.0;
                        e.pos.y += 8.0 * dt;
                    }
                    if e.cd <= 0.0 && e.pos.y > 0.0 {
                        e.cd = 1.7;
                        new_eb.push(ebl(e.pos, aim(e.pos, pp), 230.0));
                    }
                }
                2 => {
                    e.pos.y += 70.0 * dt;
                    e.pos.x = e.bx + (e.t * 3.2).sin() * 70.0;
                    if e.cd <= 0.0 && e.pos.y > 0.0 {
                        e.cd = 2.2;
                        let a = aim(e.pos, pp);
                        for k in -1..=1 {
                            new_eb.push(ebl(e.pos, a + k as f32 * 0.25, 220.0));
                        }
                    }
                }
                3 => {
                    if e.pos.y < 150.0 {
                        e.pos.y += 40.0 * dt;
                    }
                    e.pos.x = e.bx + (e.t * 0.6).sin() * 60.0;
                    if e.cd <= 0.0 && e.pos.y > 0.0 {
                        e.cd = 2.8;
                        for k in 0..10 {
                            new_eb.push(ebl(e.pos, k as f32 * 0.6283 + e.t, 170.0));
                        }
                    }
                }
                4 => {
                    if e.t < 0.8 {
                        e.pos.y += 60.0 * dt;
                    } else {
                        let d = (pp - e.pos).normalize_or_zero();
                        e.pos += d * 230.0 * dt;
                    }
                }
                _ => {
                    if e.pos.y < 130.0 {
                        e.pos.y += 50.0 * dt;
                    } else {
                        e.pos.x = vw / 2.0 + (e.t * 0.7).sin() * vw * 0.3;
                    }
                    if e.cd <= 0.0 && e.pos.y > 0.0 {
                        e.cd = 1.1;
                        e.phase = (e.phase + 1) % 3;
                        match e.phase {
                            0 => {
                                let a = aim(e.pos, pp);
                                for k in -3..=3 {
                                    new_eb.push(ebl(e.pos, a + k as f32 * 0.2, 240.0));
                                }
                            }
                            1 => {
                                for k in 0..16 {
                                    new_eb.push(ebl(e.pos, k as f32 * 0.3927 + e.t, 190.0));
                                }
                            }
                            _ => {
                                let a = aim(e.pos, pp);
                                for k in 0..3 {
                                    new_eb.push(ebl(e.pos, a, 260.0 + k as f32 * 50.0));
                                }
                            }
                        }
                    }
                }
            }
        }
        self.ebullets.extend(new_eb);
        if defending {
            let mut impacts = 0;
            for e in self.enemies.iter_mut() {
                if e.kind != 9 && e.pos.y > VH * 0.93 {
                    impacts += 1;
                    e.pos.y = VH + 500.0;
                }
            }
            if impacts > 0 {
                if let Some(d) = self.defense.as_mut() {
                    d.hp -= impacts;
                }
                self.shake = 0.5;
            }
        }
        self.enemies.retain(|e| e.pos.y < VH + 70.0);
        let mut def_done = false;
        let mut def_lost: Option<&'static str> = None;
        if let Some(d) = self.defense.as_mut() {
            d.t += dt;
            if d.hp <= 0 {
                def_lost = Some(DF[d.dfi].name);
            } else if d.t >= DF[d.dfi].dur {
                def_done = true;
            }
        }
        if let Some(n) = def_lost {
            self.over_msg = format!("Потеряно: {}", n);
            self.state = State::Over;
            self.over_delay = 0.9;
            if self.score > self.best {
                self.best = self.score;
            }
            return;
        }
        if def_done {
            self.defense = None;
            self.score += 3000;
            self.p.hp = (self.p.hp + 1).min(self.p.mhp);
            self.banner = "Защита удалась! +3000".to_string();
            self.banner_t = 2.5;
        }

        // --- попадания по врагам ---
        let mut chains: Vec<(Vec2, f32)> = Vec::new();
        for b in self.bullets.iter_mut() {
            if b.dead {
                continue;
            }
            for e in self.enemies.iter_mut() {
                if e.hp <= 0.0 || b.hit.contains(&e.id) {
                    continue;
                }
                if b.pos.distance(e.pos) < e.r + 5.0 {
                    e.hp -= b.dmg;
                    e.fl = 0.08;
                    b.hit.push(e.id);
                    burst(&mut self.fx, b.pos, col(255, 230, 150, 1.0), 3, 120.0);
                    if self.p.chain > 0 && chance(0.18 * self.p.chain as f32) {
                        chains.push((e.pos, b.dmg * 0.6));
                    }
                    b.pierce -= 1;
                    if b.pierce < 0 {
                        b.dead = true;
                        break;
                    }
                }
            }
        }
        self.bullets.retain(|b| !b.dead);
        for (from, d) in chains {
            let mut best: Option<usize> = None;
            let mut bd = 150.0f32;
            for (i, e) in self.enemies.iter().enumerate() {
                let dist = e.pos.distance(from);
                if e.hp > 0.0 && dist > 2.0 && dist < bd {
                    bd = dist;
                    best = Some(i);
                }
            }
            if let Some(i) = best {
                self.enemies[i].hp -= d;
                self.enemies[i].fl = 0.08;
                let to = self.enemies[i].pos;
                self.bolts.push((from, to, 0.18));
            }
        }

        // --- обломки ---
        for d in self.debris.iter_mut() {
            d.pos += d.vel * dt;
            d.a += d.w * dt;
        }
        for b in self.bullets.iter_mut() {
            if b.dead {
                continue;
            }
            for d in self.debris.iter_mut() {
                if d.hp > 0.0 && b.pos.distance(d.pos) < d.r + 5.0 {
                    d.hp -= b.dmg;
                    b.dead = true;
                    burst(&mut self.fx, b.pos, col(170, 190, 230, 1.0), 3, 100.0);
                    break;
                }
            }
        }
        self.bullets.retain(|b| !b.dead);
        let ppd = self.p.pos;
        let mut dhit = false;
        let mut gained = 0u64;
        for d in self.debris.iter_mut() {
            if d.hp <= 0.0 {
                gained += 8;
                burst(&mut self.fx, d.pos, col(170, 190, 230, 1.0), 8, 200.0);
            } else if d.pos.distance(ppd) < d.r + 8.0 {
                dhit = true;
                d.hp = 0.0;
            }
        }
        self.debris.retain(|d| d.hp > 0.0 && d.pos.y < VH + 40.0 && d.pos.x > -40.0 && d.pos.x < vw + 40.0);
        self.score += gained * self.mult();
        if dhit {
            self.hurt();
        }

        // --- смерть врагов ---
        let mut i = 0;
        while i < self.enemies.len() {
            if self.enemies[i].hp <= 0.0 {
                let e = self.enemies.swap_remove(i);
                self.on_kill(e);
            } else {
                i += 1;
            }
        }

        // --- вражеские пули ---
        let pp = self.p.pos;
        let mut hits = 0;
        let mut grazes = 0;
        for b in self.ebullets.iter_mut() {
            b.pos += b.vel * dt;
            if b.pos.y < -40.0 || b.pos.y > VH + 40.0 || b.pos.x < -40.0 || b.pos.x > vw + 40.0 {
                b.dead = true;
                continue;
            }
            let d = b.pos.distance(pp);
            if d < b.r + 6.0 {
                b.dead = true;
                hits += 1;
            } else if !b.grazed && d < b.r + 24.0 {
                b.grazed = true;
                grazes += 1;
            }
        }
        self.ebullets.retain(|b| !b.dead);
        if grazes > 0 && self.od <= 0.0 {
            self.en += grazes as f32 * 0.5 * if self.p.reson { 2.0 } else { 1.0 };
            if self.en >= 20.0 {
                self.od = 6.0;
                self.en = 0.0;
                self.banner = "ПЕРЕГРУЗКА!".to_string();
                self.banner_t = 1.5;
            }
        }
        for _ in 0..hits {
            self.hurt();
        }
        // столкновение с корпусами
        let mut ram = false;
        for e in self.enemies.iter_mut() {
            if e.pos.distance(pp) < e.r + 8.0 {
                ram = true;
                if e.kind != 9 {
                    e.hp -= 6.0;
                }
            }
        }
        if ram {
            self.hurt();
        }

        // --- предметы ---
        let mag_r = 0.0 + self.p.mag as f32 * 90.0;
        let mut picked: Vec<u8> = Vec::new();
        for pk in self.pickups.iter_mut() {
            pk.pos.y += 80.0 * dt;
            let d = pk.pos.distance(pp);
            if mag_r > 0.0 && d < 60.0 + mag_r {
                pk.pos += (pp - pk.pos).normalize_or_zero() * 320.0 * dt;
            }
            if d < 24.0 {
                picked.push(pk.kind);
                pk.pos.y = 9999.0;
            }
        }
        self.pickups.retain(|pk| pk.pos.y < VH + 30.0);
        for k in picked {
            match k {
                0 => self.p.hp = (self.p.hp + 1).min(self.p.mhp),
                1 => self.p.shield = self.p.shield.max(6.0),
                2 => self.p.rapid = 8.0,
                3 => self.p.wl = (self.p.wl + 1).min(7),
                _ => self.p.bombs += 1,
            }
        }

        // --- эффекты ---
        for f in self.fx.iter_mut() {
            f.pos += f.vel * dt;
            f.vel *= 0.97;
            f.life -= dt;
        }
        self.fx.retain(|f| f.life > 0.0);
        for b in self.bolts.iter_mut() {
            b.2 -= dt;
        }
        self.bolts.retain(|b| b.2 > 0.0);

        // --- конец волны ---
        if self.defense.is_some() && self.to_spawn <= 0 && !self.boss_pending {
            self.to_spawn = 4;
            self.spawn_t = 0.5;
        }
        if self.state == State::Play && self.defense.is_none() && self.to_spawn <= 0 && !self.boss_pending && self.enemies.is_empty() {
            self.offer_perks();
            self.state = State::Perk;
        }
    }

    fn draw(&self, ui: &Ui) {
        let vw = self.vw;
        // звёзды
        for s in self.stars.iter() {
            let x = s.0 % vw;
            let a = 0.3 + s.2 / 160.0;
            draw_rectangle(x, s.1, 1.6, 1.6 + s.2 / 60.0, col(190, 210, 255, a));
        }
        draw_circle(vw * 0.2, VH * 0.3, 220.0, col(106, 56, 214, 0.05));
        draw_circle(vw * 0.85, VH * 0.75, 200.0, col(31, 160, 214, 0.05));

        if self.state == State::Menu {
            ui.center("ЗВЁЗДНЫЙ РУБЕЖ", vw / 2.0, 300.0, 38.0, col(255, 211, 107, 1.0));
            ui.center("Rust · этап 2", vw / 2.0, 336.0, 18.0, col(150, 180, 255, 1.0));
            ui.center("Коснись экрана, чтобы начать", vw / 2.0, 440.0, 22.0, WHITE);
            ui.center(&format!("Рекорд: {}", self.best), vw / 2.0, 480.0, 18.0, col(157, 255, 176, 1.0));
            return;
        }

        if self.state == State::Station {
            self.draw_station(ui);
            return;
        }

        // защищаемая планета / Солнце
        if let Some(d) = &self.defense {
            let b = &DF[d.dfi];
            let rr = vw * if b.kind == 2 { 1.5 } else { 1.1 };
            let top = VH * 0.93;
            let cy = top + rr;
            if b.kind == 2 {
                for k in 0..4 {
                    draw_circle(vw / 2.0, cy, rr * (1.35 - k as f32 * 0.08), col(255, 140, 40, 0.06));
                }
            }
            draw_circle(vw / 2.0, cy, rr, col(b.c[0], b.c[1], b.c[2], 1.0));
            let bands = if b.kind == 1 { 6 } else { 3 };
            for k in 0..bands {
                let y = top + 8.0 + k as f32 * 13.0;
                let hw = (rr * rr - (cy - y) * (cy - y)).max(0.0).sqrt();
                let shade = if k % 2 == 0 { col(0, 0, 0, 0.18) } else { col(255, 255, 255, 0.12) };
                draw_rectangle(vw / 2.0 - hw, y, hw * 2.0, 6.0, shade);
            }
            draw_circle_lines(vw / 2.0, cy, rr, 4.0, col(255, 255, 255, 0.25));
            if b.kind == 2 {
                for k in 0..6 {
                    let fx = vw * (k as f32 + 0.5) / 6.0;
                    let h = 26.0 + 22.0 * (self.t * 2.0 + k as f32).sin();
                    draw_circle_lines(fx, top + 6.0, h, 3.0, col(255, 190, 70, 0.6));
                }
            }
        }
        // космическая станция в космосе
        if let Some(sp) = self.station {
            let r = 46.0;
            draw_circle(sp.x, sp.y, r * 2.4, col(85, 204, 255, 0.07));
            draw_rectangle(sp.x - r * 2.4, sp.y - r * 0.4, r * 1.3, r * 0.8, col(30, 70, 170, 1.0));
            draw_rectangle(sp.x + r * 1.1, sp.y - r * 0.4, r * 1.3, r * 0.8, col(30, 70, 170, 1.0));
            draw_rectangle_lines(sp.x - r * 2.4, sp.y - r * 0.4, r * 1.3, r * 0.8, 2.0, col(159, 208, 255, 1.0));
            draw_rectangle_lines(sp.x + r * 1.1, sp.y - r * 0.4, r * 1.3, r * 0.8, 2.0, col(159, 208, 255, 1.0));
            draw_circle(sp.x, sp.y, r, col(60, 75, 120, 1.0));
            draw_circle_lines(sp.x, sp.y, r, 3.0, col(190, 225, 255, 1.0));
            for i in 0..12 {
                let a = self.t * 0.25 + i as f32 * 0.5236;
                draw_rectangle(sp.x + a.cos() * r * 0.8 - 2.5, sp.y + a.sin() * r * 0.8 - 2.5, 5.0, 5.0, col(255, 233, 160, 1.0));
            }
            let blink = ((self.t * 3.0) as i32) % 2 == 0;
            draw_circle(sp.x, sp.y, r * 0.3, if blink { col(255, 93, 154, 1.0) } else { col(63, 224, 160, 1.0) });
            ui.center("Космическая станция", sp.x, sp.y - r - 14.0, 14.0, col(207, 233, 255, 1.0));
        }
        // обломки
        for d in self.debris.iter() {
            let n = 5;
            let mut pts: Vec<Vec2> = Vec::new();
            for k in 0..n {
                let a = d.a + k as f32 * 6.283 / n as f32;
                let rr = d.r * if k % 2 == 0 { 1.0 } else { 0.62 };
                pts.push(d.pos + vec2(a.cos() * rr, a.sin() * rr));
            }
            for k in 1..(n - 1) {
                draw_triangle(pts[0], pts[k], pts[k + 1], col(43, 48, 66, 1.0));
            }
            for k in 0..n {
                let q = pts[(k + 1) % n];
                draw_line(pts[k].x, pts[k].y, q.x, q.y, 2.0, col(143, 180, 255, 1.0));
            }
        }

        // предметы
        for pk in self.pickups.iter() {
            let (c, l) = match pk.kind {
                0 => (col(255, 80, 120, 1.0), "+"),
                1 => (col(90, 220, 255, 1.0), "Щ"),
                2 => (col(255, 220, 90, 1.0), "С"),
                3 => (col(160, 255, 140, 1.0), "П"),
                _ => (col(255, 170, 90, 1.0), "Б"),
            };
            draw_circle(pk.pos.x, pk.pos.y, 16.0, col(255, 255, 255, 0.12));
            draw_circle(pk.pos.x, pk.pos.y, 11.0, c);
            ui.center(l, pk.pos.x, pk.pos.y + 5.0, 14.0, col(10, 15, 35, 1.0));
        }

        // враги
        for e in self.enemies.iter() {
            let hit = e.fl > 0.0;
            let c = |r: u8, g: u8, b: u8| if hit { WHITE } else { col(r, g, b, 1.0) };
            let (x, y, r) = (e.pos.x, e.pos.y, e.r);
            match e.kind {
                0 => {
                    draw_poly(x, y, 3, r, 90.0, c(255, 100, 120));
                    draw_poly_lines(x, y, 3, r, 90.0, 2.0, col(255, 200, 210, 1.0));
                }
                1 => {
                    draw_poly(x, y, 4, r, 0.0, c(255, 160, 80));
                    draw_circle(x, y, 4.0, col(40, 20, 10, 1.0));
                }
                2 => {
                    draw_poly(x, y, 5, r, 90.0, c(190, 120, 255));
                    draw_poly_lines(x, y, 5, r, 90.0, 2.0, col(230, 200, 255, 1.0));
                }
                3 => {
                    draw_poly(x, y, 6, r, 0.0, c(90, 200, 160));
                    draw_poly(x, y, 6, r * 0.55, 30.0, col(20, 60, 50, 1.0));
                    draw_poly_lines(x, y, 6, r, 0.0, 3.0, col(200, 255, 230, 1.0));
                }
                4 => {
                    draw_poly(x, y, 3, r, -90.0, c(255, 80, 60));
                    draw_circle(x, y, 3.0, col(255, 240, 160, 1.0));
                }
                _ => {
                    draw_circle(x, y, r * 1.9, col(255, 90, 140, 0.10));
                    draw_poly(x, y, 8, r, self.t * 20.0, c(150, 60, 190));
                    draw_poly(x, y, 8, r * 0.7, -self.t * 30.0, c(90, 30, 130));
                    draw_poly_lines(x, y, 8, r, self.t * 20.0, 3.0, col(255, 160, 220, 1.0));
                    draw_circle(x, y, r * 0.25, col(255, 220, 120, 1.0));
                }
            }
            if e.kind == 3 || e.kind == 9 {
                let w = r * 2.0;
                draw_rectangle(x - w / 2.0, y - r - 12.0, w, 5.0, col(0, 0, 0, 0.6));
                draw_rectangle(x - w / 2.0, y - r - 12.0, w * (e.hp / e.mhp).clamp(0.0, 1.0), 5.0, col(255, 90, 120, 1.0));
            }
        }

        // пули
        for b in self.ebullets.iter() {
            draw_circle(b.pos.x, b.pos.y, b.r + 3.0, col(255, 70, 110, 0.25));
            draw_circle(b.pos.x, b.pos.y, b.r, col(255, 150, 170, 1.0));
        }
        for b in self.bullets.iter() {
            if b.missile {
                draw_circle(b.pos.x, b.pos.y, 5.0, col(255, 170, 70, 1.0));
                draw_circle(b.pos.x - b.vel.x * 0.02, b.pos.y - b.vel.y * 0.02, 3.0, col(255, 240, 160, 0.7));
            } else {
                draw_line(b.pos.x, b.pos.y, b.pos.x - b.vel.x * 0.02, b.pos.y - b.vel.y * 0.02, 4.0, col(120, 230, 255, 1.0));
            }
        }
        for b in self.bolts.iter() {
            draw_line(b.0.x, b.0.y, b.1.x, b.1.y, 3.0, col(170, 230, 255, (b.2 / 0.18).min(1.0)));
        }

        // дроны и корабль
        if self.state != State::Over {
            for i in 0..self.p.drones {
                let d = self.drone_pos(i);
                draw_circle(d.x, d.y, 6.0, col(130, 255, 200, 1.0));
                draw_circle_lines(d.x, d.y, 8.0, 1.5, col(200, 255, 230, 0.8));
            }
            let c = self.p.pos;
            let blink = self.p.inv > 0.0 && ((self.t * 20.0) as i32) % 2 == 0;
            if self.od > 0.0 {
                draw_circle(c.x, c.y, 34.0, col(255, 160, 40, 0.18));
            }
            if !blink {
                let fl = rf(10.0, 18.0);
                draw_triangle(vec2(c.x - 5.0, c.y + 12.0), vec2(c.x + 5.0, c.y + 12.0), vec2(c.x, c.y + 12.0 + fl), col(255, 160, 60, 0.9));
                draw_triangle(vec2(c.x, c.y - 22.0), vec2(c.x - 19.0, c.y + 14.0), vec2(c.x + 19.0, c.y + 14.0), col(70, 150, 255, 1.0));
                draw_triangle(vec2(c.x, c.y - 22.0), vec2(c.x - 8.0, c.y + 12.0), vec2(c.x + 8.0, c.y + 12.0), col(220, 240, 255, 1.0));
                draw_circle(c.x, c.y - 4.0, 4.0, col(40, 60, 120, 1.0));
            }
            if self.p.shield > 0.0 {
                draw_circle(c.x, c.y, 28.0, col(90, 220, 255, 0.12));
                draw_circle_lines(c.x, c.y, 28.0, 2.0, col(130, 235, 255, 0.8));
            }
        }

        for f in self.fx.iter() {
            let mut c = f.color;
            c.a = (f.life / f.max).clamp(0.0, 1.0);
            draw_circle(f.pos.x, f.pos.y, f.size, c);
        }
        if self.flash > 0.0 {
            draw_rectangle(0.0, 0.0, vw, VH, col(255, 255, 255, self.flash.min(0.6) * 0.6));
        }

        // --- HUD ---
        ui.text(&format!("{}", self.score), 12.0, 28.0, 24.0, WHITE);
        ui.text(&format!("Волна {}", self.wave), 12.0, 50.0, 15.0, col(160, 190, 255, 1.0));
        ui.text(&format!("{} км", fmt_km(self.alt)), 12.0, 66.0, 14.0, col(130, 170, 230, 1.0));
        if let Some(d) = &self.defense {
            let b = &DF[d.dfi];
            ui.center(&format!("Защити: {}  {}/{}", b.name, d.hp.max(0), b.hp), vw / 2.0, 96.0, 16.0, col(255, 211, 107, 1.0));
            draw_rectangle(vw / 2.0 - 90.0, 104.0, 180.0, 6.0, col(0, 0, 0, 0.5));
            draw_rectangle(vw / 2.0 - 90.0, 104.0, 180.0 * (d.t / b.dur).clamp(0.0, 1.0), 6.0, col(120, 230, 160, 1.0));
        }
        if self.combo >= 5 {
            ui.text(&format!("×{}", self.mult()), 12.0, 74.0, 20.0, col(255, 211, 107, 1.0));
        }
        for i in 0..self.p.mhp {
            let c = if i < self.p.hp { col(255, 80, 120, 1.0) } else { col(70, 40, 60, 1.0) };
            draw_circle(vw - 18.0 - i as f32 * 20.0, 22.0, 7.0, c);
        }
        draw_rectangle(vw - 140.0, 40.0, 126.0, 8.0, col(0, 0, 0, 0.5));
        let ef = if self.od > 0.0 { self.od / 6.0 } else { self.en / 20.0 };
        draw_rectangle(vw - 140.0, 40.0, 126.0 * ef.clamp(0.0, 1.0), 8.0, if self.od > 0.0 { col(255, 170, 60, 1.0) } else { col(90, 200, 255, 1.0) });

        // кнопки
        let bb = bomb_btn(vw);
        draw_circle(bb.x, bb.y, BTN_R, col(255, 170, 90, 0.18));
        draw_circle_lines(bb.x, bb.y, BTN_R, 2.0, col(255, 190, 120, 0.9));
        ui.center("БОМБА", bb.x, bb.y - 2.0, 12.0, WHITE);
        ui.center(&format!("{}", self.p.bombs), bb.x, bb.y + 15.0, 16.0, col(255, 211, 107, 1.0));
        let db = dash_btn(vw);
        let ready = self.p.dash_cd <= 0.0;
        draw_circle(db.x, db.y, BTN_R, col(120, 200, 255, if ready { 0.22 } else { 0.07 }));
        draw_circle_lines(db.x, db.y, BTN_R, 2.0, col(140, 215, 255, if ready { 0.95 } else { 0.35 }));
        ui.center("РЫВОК", db.x, db.y + 5.0, 12.0, WHITE);

        if self.banner_t > 0.0 {
            let a = self.banner_t.min(1.0);
            ui.center(&self.banner, vw / 2.0, VH * 0.36, 30.0, col(255, 211, 107, a));
        }

        match self.state {
            State::Perk => {
                draw_rectangle(0.0, 0.0, vw, VH, col(5, 8, 25, 0.82));
                ui.center(&format!("Волна {} пройдена!", self.wave), vw / 2.0, 100.0, 30.0, col(255, 211, 107, 1.0));
                ui.center("Выбери улучшение", vw / 2.0, 140.0, 18.0, col(170, 200, 255, 1.0));
                for (i, k) in self.offer.iter().enumerate() {
                    let r = card(vw, i);
                    draw_rectangle(r.x, r.y, r.w, r.h, col(30, 40, 90, 0.95));
                    draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, col(130, 170, 255, 0.9));
                    ui.text(k.name(), r.x + 18.0, r.y + 48.0, 26.0, WHITE);
                    ui.text(k.desc(), r.x + 18.0, r.y + 82.0, 17.0, col(190, 210, 255, 1.0));
                }
            }
            State::Over => {
                draw_rectangle(0.0, 0.0, vw, VH, col(5, 8, 25, 0.72));
                ui.center("КОРАБЛЬ УНИЧТОЖЕН", vw / 2.0, 300.0, 32.0, col(255, 90, 120, 1.0));
                if !self.over_msg.is_empty() {
                    ui.center(&self.over_msg, vw / 2.0, 330.0, 20.0, col(255, 211, 107, 1.0));
                }
                ui.center(&format!("Очки: {}", self.score), vw / 2.0, 360.0, 24.0, WHITE);
                ui.center(&format!("Волна: {} · Сбито: {}", self.wave, self.kills), vw / 2.0, 395.0, 18.0, col(170, 200, 255, 1.0));
                ui.center(&format!("Рекорд: {}", self.best), vw / 2.0, 425.0, 18.0, col(157, 255, 176, 1.0));
                if self.over_delay <= 0.0 {
                    ui.center("Коснись экрана, чтобы лететь снова", vw / 2.0, 500.0, 20.0, WHITE);
                }
            }
            _ => {}
        }
    }
}

impl Game {
    fn draw_station(&self, ui: &Ui) {
        let vw = self.vw;
        draw_rectangle(10.0, 70.0, vw - 20.0, VH - 150.0, col(110, 125, 170, 1.0));
        draw_rectangle(18.0, 78.0, vw - 36.0, VH - 166.0, col(24, 34, 70, 1.0));
        let mut x = 18.0;
        while x < vw - 18.0 {
            draw_line(x, 78.0, x, VH - 88.0, 1.0, col(140, 180, 255, 0.12));
            x += 48.0;
        }
        let mut y = 78.0;
        while y < VH - 88.0 {
            draw_line(18.0, y, vw - 18.0, y, 1.0, col(140, 180, 255, 0.12));
            y += 48.0;
        }
        draw_rectangle_lines(10.0, 70.0, vw - 20.0, VH - 150.0, 3.0, col(159, 198, 255, 0.9));
        let near = self.near_console();
        for (i, c) in consoles(vw).iter().enumerate() {
            let on = near == Some(i);
            let done = i < 3 && self.used[i];
            let a = if done { 0.35 } else { 1.0 };
            let cc = col(c.2[0], c.2[1], c.2[2], a);
            draw_circle(c.0.x, c.0.y, if on { 62.0 } else { 46.0 }, col(c.2[0], c.2[1], c.2[2], if on { 0.22 } else { 0.1 }));
            draw_rectangle(c.0.x - 30.0, c.0.y - 24.0, 60.0, 46.0, col(40, 55, 110, 1.0));
            draw_rectangle_lines(c.0.x - 30.0, c.0.y - 24.0, 60.0, 46.0, if on { 3.0 } else { 2.0 }, if on { col(255, 211, 107, 1.0) } else { cc });
            let (x, y) = (c.0.x, c.0.y - 2.0 + (self.t * 2.2 + i as f32).sin() * 2.0);
            match i {
                0 => {
                    draw_rectangle(x - 3.0, y - 11.0, 6.0, 22.0, cc);
                    draw_rectangle(x - 11.0, y - 3.0, 22.0, 6.0, cc);
                }
                1 => draw_triangle(vec2(x, y - 12.0), vec2(x - 12.0, y + 10.0), vec2(x + 12.0, y + 10.0), cc),
                2 => {
                    draw_rectangle(x - 12.0, y - 6.0, 24.0, 16.0, cc);
                    draw_rectangle(x - 2.0, y - 12.0, 4.0, 22.0, col(255, 80, 120, a));
                    draw_rectangle(x - 12.0, y - 2.0, 24.0, 4.0, col(255, 80, 120, a));
                }
                _ => draw_triangle(vec2(x - 12.0, y - 6.0), vec2(x + 12.0, y - 6.0), vec2(x, y + 11.0), cc),
            }
            let w = ui.width(c.1, 13.0) + 18.0;
            draw_rectangle(c.0.x - w / 2.0, c.0.y + 30.0, w, 20.0, col(8, 12, 32, 0.9));
            ui.center(c.1, c.0.x, c.0.y + 45.0, 13.0, if on { col(255, 211, 107, 1.0) } else { col(215, 228, 255, 1.0) });
        }
        // космонавт
        let s = self.sp;
        draw_circle(s.x, s.y + 14.0, 12.0, col(0, 0, 0, 0.3));
        draw_rectangle(s.x - 7.0, s.y - 4.0, 14.0, 14.0, col(255, 211, 107, 1.0));
        draw_circle(s.x, s.y - 11.0, 9.0, col(242, 246, 255, 1.0));
        draw_circle(s.x + 2.0, s.y - 11.0, 5.0, col(27, 42, 85, 1.0));
        // шапка
        draw_rectangle(8.0, 8.0, vw - 16.0, 50.0, col(8, 12, 34, 0.8));
        ui.text("Космическая станция", 18.0, 30.0, 18.0, WHITE);
        ui.text(&format!("{} км", fmt_km(self.alt)), 18.0, 50.0, 14.0, col(130, 170, 230, 1.0));
        for i in 0..self.p.mhp {
            let c = if i < self.p.hp { col(255, 80, 120, 1.0) } else { col(70, 40, 60, 1.0) };
            draw_circle(vw - 18.0 - i as f32 * 20.0, 22.0, 7.0, c);
        }
        // кнопка действия
        let bb = bomb_btn(vw);
        draw_circle(bb.x, bb.y, BTN_R, col(255, 211, 107, if near.is_some() { 0.3 } else { 0.08 }));
        draw_circle_lines(bb.x, bb.y, BTN_R, 2.0, col(255, 211, 107, if near.is_some() { 1.0 } else { 0.3 }));
        ui.center("ДЕЙСТВИЕ", bb.x, bb.y + 4.0, 11.0, WHITE);
        let hint = match near {
            Some(i) => format!("Нажми ДЕЙСТВИЕ: {}", consoles(vw)[i].1),
            None => "Двигай космонавта к постам".to_string(),
        };
        let hw = ui.width(&hint, 14.0) + 26.0;
        draw_rectangle(vw / 2.0 - hw / 2.0 - 40.0, VH - 76.0, hw, 26.0, col(8, 12, 34, 0.85));
        ui.center(&hint, vw / 2.0 - 40.0, VH - 58.0, 14.0, if near.is_some() { col(255, 211, 107, 1.0) } else { col(169, 184, 232, 1.0) });
        if self.gift_t > 0.0 {
            let al = self.gift_t.min(1.0);
            let lines: Vec<String> = if self.gift.is_empty() { vec!["В этот раз без улучшений".to_string()] } else { self.gift.iter().map(|k| k.name().to_string()).collect() };
            let ch = 60.0 + lines.len() as f32 * 28.0;
            let cw = (vw - 40.0).min(310.0);
            let cy = VH * 0.5 - ch / 2.0;
            draw_rectangle(vw / 2.0 - cw / 2.0, cy, cw, ch, col(14, 18, 48, 0.95 * al));
            draw_rectangle_lines(vw / 2.0 - cw / 2.0, cy, cw, ch, 2.0, col(255, 211, 107, al));
            ui.center("Подарок станции", vw / 2.0, cy + 28.0, 19.0, col(255, 211, 107, al));
            for (k, l) in lines.iter().enumerate() {
                ui.center(l, vw / 2.0, cy + 60.0 + k as f32 * 28.0, 16.0, col(255, 255, 255, al));
            }
        }
        if self.banner_t > 0.0 {
            ui.center(&self.banner, vw / 2.0, VH * 0.2, 26.0, col(255, 211, 107, self.banner_t.min(1.0)));
        }
        if self.flash > 0.0 {
            draw_rectangle(0.0, 0.0, vw, VH, col(255, 255, 255, self.flash.min(0.6) * 0.5));
        }
    }
}

fn gather(g: &mut Game, vw: f32, dt: f32) -> Input {
    let mut inp = Input { delta: Vec2::ZERO, bomb: false, dash: false, tap: None };
    let ts = touches();
    if !ts.is_empty() {
        for t in ts.iter() {
            let p = to_virtual(t.position, vw);
            match t.phase {
                TouchPhase::Started => {
                    inp.tap = Some(p);
                    if p.distance(bomb_btn(vw)) < BTN_R + 12.0 {
                        inp.bomb = true;
                    } else if p.distance(dash_btn(vw)) < BTN_R + 12.0 {
                        inp.dash = true;
                    } else if g.drag.is_none() {
                        g.drag = Some((t.id, p));
                    }
                }
                TouchPhase::Moved | TouchPhase::Stationary => {
                    if let Some((id, last)) = g.drag {
                        if id == t.id {
                            inp.delta += p - last;
                            g.drag = Some((id, p));
                        }
                    }
                }
                TouchPhase::Ended | TouchPhase::Cancelled => {
                    if let Some((id, _)) = g.drag {
                        if id == t.id {
                            g.drag = None;
                        }
                    }
                }
            }
        }
    } else {
        if let Some((id, _)) = g.drag {
            if id != u64::MAX {
                g.drag = None;
            }
        }
        let (mx, my) = mouse_position();
        let mp = to_virtual(vec2(mx, my), vw);
        if is_mouse_button_pressed(MouseButton::Left) {
            inp.tap = Some(mp);
            if mp.distance(bomb_btn(vw)) < BTN_R + 12.0 {
                inp.bomb = true;
            } else if mp.distance(dash_btn(vw)) < BTN_R + 12.0 {
                inp.dash = true;
            } else {
                g.drag = Some((u64::MAX, mp));
            }
        } else if is_mouse_button_down(MouseButton::Left) {
            if let Some((id, last)) = g.drag {
                if id == u64::MAX {
                    inp.delta += mp - last;
                    g.drag = Some((id, mp));
                }
            }
        } else if let Some((id, _)) = g.drag {
            if id == u64::MAX {
                g.drag = None;
            }
        }
    }
    // клавиатура (для ПК)
    let mut kd = Vec2::ZERO;
    if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) {
        kd.x -= 1.0;
    }
    if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) {
        kd.x += 1.0;
    }
    if is_key_down(KeyCode::Up) || is_key_down(KeyCode::W) {
        kd.y -= 1.0;
    }
    if is_key_down(KeyCode::Down) || is_key_down(KeyCode::S) {
        kd.y += 1.0;
    }
    inp.delta += kd * 360.0 * dt;
    if is_key_pressed(KeyCode::Space) {
        inp.bomb = true;
    }
    if is_key_pressed(KeyCode::LeftShift) {
        inp.dash = true;
    }
    if g.state != State::Perk && (is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter)) {
        inp.tap = Some(vec2(vw / 2.0, VH / 2.0));
    }
    for (i, key) in [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3].iter().enumerate() {
        if g.state == State::Perk && is_key_pressed(*key) {
            let r = card(vw, i);
            inp.tap = Some(vec2(r.x + r.w / 2.0, r.y + r.h / 2.0));
        }
    }
    inp
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Звёздный рубеж".to_owned(),
        window_width: 450,
        window_height: 800,
        high_dpi: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let font = load_ttf_font_from_bytes(include_bytes!("../font.ttf")).expect("font");
    macroquad::rand::srand(macroquad::miniquad::date::now() as u64);
    let mut ui = Ui { font, k: 1.0 };
    let mut g = Game::new(450.0);

    loop {
        let dt = get_frame_time().min(0.05);
        let vw = VH * screen_width() / screen_height();
        ui.k = (screen_height() * screen_dpi_scale() / VH).max(0.5);
        g.vw = vw;
        g.over_delay = (g.over_delay - dt).max(0.0);

        for s in g.stars.iter_mut() {
            s.1 += s.2 * dt;
            if s.1 > VH {
                s.1 = 0.0;
                s.0 = rf(0.0, vw);
            }
        }

        let inp = gather(&mut g, vw, dt);
        match g.state {
            State::Menu => {
                if inp.tap.is_some() {
                    g.reset();
                }
            }
            State::Over => {
                if inp.tap.is_some() && g.over_delay <= 0.0 {
                    g.reset();
                }
                for f in g.fx.iter_mut() {
                    f.pos += f.vel * dt;
                    f.vel *= 0.97;
                    f.life -= dt;
                }
                g.fx.retain(|f| f.life > 0.0);
            }
            State::Perk => {
                if let Some(t) = inp.tap {
                    for i in 0..g.offer.len() {
                        if card(vw, i).contains(t) {
                            let k = g.offer[i];
                            g.apply_perk(k);
                            if g.perk_from_station {
                                g.perk_from_station = false;
                                g.state = State::Station;
                            } else {
                                g.wave += 1;
                                g.state = State::Play;
                                g.start_wave();
                            }
                            break;
                        }
                    }
                }
            }
            State::Play => g.update_play(dt, &inp),
            State::Station => g.update_station(dt, &inp),
        }
        g.t += if g.state == State::Play { 0.0 } else { dt };

        let mut cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, vw, VH));
        if g.shake > 0.0 {
            cam.target += vec2(rf(-1.0, 1.0), rf(-1.0, 1.0)) * g.shake * 12.0;
        }
        set_camera(&cam);
        clear_background(col(3, 5, 18, 1.0));
        g.draw(&ui);
        next_frame().await;
    }
}
