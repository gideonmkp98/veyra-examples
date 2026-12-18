use veyra::Vec2 as V;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Kiro,
    Vesper,
    Guard,
    Tower,
    Core,
}
use Kind::*;

impl Kind {
    pub fn skills(self) -> [(&'static str, f32); 4] {
        match self {
            Kiro => [
                ("SNEDE", 3.),
                ("SCHILD", 10.),
                ("SPRONG", 6.),
                ("WERVEL", 18.),
            ],
            Vesper => [
                ("VUURBOL", 3.),
                ("HERSTEL", 11.),
                ("FLITS", 7.),
                ("METEOOR", 18.),
            ],
            _ => unreachable!(),
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Kiro => "KIRO",
            Vesper => "VESPER",
            Guard => "WACHT",
            Tower => "TOREN",
            Core => "KERN",
        }
    }
}

pub struct Unit {
    pub kind: Kind,
    pub team: usize,
    pub pos: V,
    pub hp: f32,
    pub max: f32,
    pub range: f32,
    pub cd: [f32; 4],
    pub shield: f32,
    pub respawn: f32,
    pub flash: f32,
    pub moving: bool,
    pub left: bool,
    attack: f32,
    speed: f32,
    damage: f32,
    lane: f32,
}
impl Unit {
    fn new(kind: Kind, team: usize, lane: f32) -> Self {
        let (x, max, range, speed, damage) = match kind {
            Kiro => (160., 640., 95., 176., 48.),
            Vesper => (160., 470., 205., 152., 31.),
            Guard => (110., 155., 56., 86., 15.),
            Tower => (310., 880., 238., 0., 66.),
            Core => (85., 1100., 0., 0., 0.),
        };
        Self {
            kind,
            team,
            pos: V::new(if team == 0 { x } else { 1280. - x }, lane),
            hp: max,
            max,
            range,
            damage,
            speed,
            lane,
            cd: [0.; 4],
            shield: 0.,
            respawn: 0.,
            attack: 0.,
            flash: 0.,
            moving: false,
            left: team == 1,
        }
    }
    pub fn alive(&self) -> bool {
        self.hp > 0.
    }
    fn walk(&mut self, goal: V, dt: f32) {
        let delta = goal - self.pos;
        if delta.length() > 2. {
            self.pos += delta.normalized() * (self.speed * dt).min(delta.length());
            self.moving = true;
            if delta.x.abs() > 1. {
                self.left = delta.x < 0.;
            }
        }
    }
}

pub struct Effect {
    pub from: V,
    pub to: V,
    pub radius: f32,
    pub team: usize,
    pub time: f32,
    damage: f32,
}
impl Effect {
    pub fn pending(&self) -> bool {
        self.damage > 0.
    }
}
pub struct Battle {
    // Heroes, towers and cores occupy permanent pairs. Guards follow them.
    pub units: Vec<Unit>,
    pub time: f32,
    pub kills: [u32; 2],
    pub effects: Vec<Effect>,
    pub goal: Option<V>,
    wave: f32,
    think: [f32; 2],
    bot_goal: [V; 2],
}
pub fn inside(p: V) -> V {
    p.clamp(V::new(45., -215.), V::new(1235., 248.))
}
fn towards(start: V, end: V, range: f32) -> V {
    let d = end - start;
    inside(start + d.normalized() * range.min(d.length()))
}
impl Battle {
    pub fn new(hero: Kind) -> Self {
        let other = if hero == Kiro { Vesper } else { Kiro };
        let units = [hero, other, Tower, Tower, Core, Core]
            .into_iter()
            .enumerate()
            .map(|(i, k)| Unit::new(k, i % 2, if i < 2 { 85. } else { 0. }))
            .collect();
        Self {
            units,
            time: 0.,
            kills: [0; 2],
            effects: vec![],
            goal: None,
            wave: 0.,
            think: [0.; 2],
            bot_goal: [V::ZERO; 2],
        }
    }
    pub fn winner(&self) -> Option<usize> {
        (0..2).find(|&t| !self.units[5 - t].alive())
    }
    fn enemy(&self, i: usize, team: usize) -> bool {
        let u = &self.units[i];
        u.team != team && u.alive() && (u.kind != Core || !self.units[2 + u.team].alive())
    }
    fn nearest(&self, i: usize, range: f32) -> Option<usize> {
        let me = &self.units[i];
        self.units
            .iter()
            .enumerate()
            .filter(|(j, u)| self.enemy(*j, me.team) && me.pos.distance_to(u.pos) <= range)
            .min_by_key(|(_, u)| {
                let priority = match me.kind {
                    Tower => u.kind != Guard,
                    Kiro | Vesper => !matches!(u.kind, Kiro | Vesper),
                    _ => false,
                };
                (priority, (me.pos.distance_to(u.pos) * 10.) as i32)
            })
            .map(|(j, _)| j)
    }
    fn hit(&mut self, i: usize, amount: f32) {
        let u = &mut self.units[i];
        if !u.alive() {
            return;
        }
        u.hp = (u.hp - amount * if u.shield > 0. { 0.25 } else { 1. }).max(0.);
        u.flash = 0.15;
        if i < 2 && !u.alive() {
            self.kills[1 - i] += 1;
            u.respawn = 5. + (self.time / 15.).min(16.);
            if i == 0 {
                self.goal = None;
            }
        }
    }
    fn burst(&mut self, team: usize, center: V, radius: f32, damage: f32) {
        for j in 0..self.units.len() {
            let u = &self.units[j];
            if self.enemy(j, team) && u.pos.distance_to(center) <= radius {
                self.hit(
                    j,
                    if matches!(u.kind, Tower | Core) {
                        damage * 0.55
                    } else {
                        damage
                    },
                );
            }
        }
        self.effects.push(Effect {
            from: center,
            to: center,
            radius,
            team,
            time: 0.28,
            damage: 0.,
        });
    }
    pub fn cast(&mut self, i: usize, key: usize, aim: V) {
        let u = &mut self.units[i];
        if !u.alive() || u.cd[key] > 0. {
            return;
        }
        let p = u.pos;
        u.cd[key] = u.kind.skills()[key].1;
        match (u.kind, key) {
            (Kiro, 0) => self.burst(i, towards(p, aim, 65.), 90., 107.),
            (Kiro, 1) => u.shield = 2.6,
            (Vesper, 1) => {
                u.hp = (u.hp + 135.).min(u.max);
                self.burst(i, p, 62., 0.);
            }
            (Kiro | Vesper, 2) => {
                let dest = towards(p, aim, 172.);
                u.pos = dest;
                if i == 0 {
                    self.goal = None;
                }
                self.effects.push(Effect {
                    from: p,
                    to: dest,
                    radius: 0.,
                    team: i,
                    time: 0.22,
                    damage: 0.,
                });
                if self.units[i].kind == Kiro {
                    self.burst(i, dest, 83., 68.);
                }
            }
            (Kiro, 3) => self.burst(i, p, 162., 198.),
            (Vesper, 0 | 3) => {
                let (range, radius, time, damage) = if key == 0 {
                    (325., 78., 0.21, 92.)
                } else {
                    (375., 139., 0.85, 215.)
                };
                self.effects.push(Effect {
                    from: p,
                    to: towards(p, aim, range),
                    radius,
                    time,
                    damage,
                    team: i,
                });
            }
            _ => unreachable!(),
        }
    }
    fn bot(&mut self, i: usize) {
        let u = &self.units[i];
        let p = u.pos;
        let home = self.units[4 + i].pos;
        let tower = &self.units[3 - i];
        let objective = if tower.alive() {
            tower.pos
        } else {
            self.units[5 - i].pos
        };
        let mut goal = objective;
        let danger = tower.alive()
            && !self.units.iter().any(|a| {
                a.team == i
                    && a.kind == Guard
                    && a.alive()
                    && a.pos.distance_to(tower.pos) < tower.range
            });
        let retreat = u.hp < u.max * 0.28;
        let mage = u.kind == Vesper;
        if let Some(j) = self.nearest(i, 355.) {
            let aim = self.units[j].pos;
            let d = p.distance_to(aim);
            goal = if d < u.range - 4. { p } else { aim };
            if d < if mage { 315. } else { 135. } {
                self.cast(i, 0, aim);
            }
            if j < 2 && d < if mage { 338. } else { 150. } {
                self.cast(i, 3, aim);
            }
            if !mage && !danger && !retreat && d > 100. && d < 175. {
                self.cast(i, 2, aim);
            }
            if (mage && self.units[i].hp < 330.) || (!mage && d < 150.) {
                self.cast(i, 1, aim);
            }
            if retreat || (mage && d < 80. && j < 2) {
                self.cast(i, 2, home);
                goal = home;
            }
        }
        if danger && goal.distance_to(objective) < 265. {
            goal = towards(objective, home, 275.);
        }
        if retreat {
            goal = home;
        }
        self.bot_goal[i] = goal;
    }
    pub fn tick(&mut self, dt: f32, autoplay: bool) {
        if self.winner().is_some() {
            return;
        }
        self.time += dt;
        self.wave -= dt;
        if self.wave <= 0. {
            self.wave += 9.;
            for y in [-54., 0., 54.] {
                for team in 0..2 {
                    let mut guard = Unit::new(Guard, team, y);
                    let power = 1. + (self.time / 90.).min(3.);
                    guard.max *= power.sqrt();
                    guard.hp = guard.max;
                    guard.damage *= power;
                    self.units.push(guard);
                }
            }
        }
        let mut impacts = vec![];
        self.effects.retain_mut(|fx| {
            fx.time -= dt;
            if fx.time <= 0. && fx.pending() {
                impacts.push((fx.team, fx.to, fx.radius, fx.damage));
            }
            fx.time > 0.
        });
        for (t, p, r, d) in impacts {
            self.burst(t, p, r, d);
        }
        for i in 0..self.units.len() {
            let home = self.units[4 + self.units[i].team].pos;
            let u = &mut self.units[i];
            u.moving = false;
            u.flash -= dt;
            u.shield -= dt;
            u.attack -= dt;
            for cd in &mut u.cd {
                *cd = (*cd - dt).max(0.);
            }
            if !u.alive() {
                if i < 2 {
                    u.respawn -= dt;
                    if u.respawn <= 0. {
                        *u = Unit::new(u.kind, i, 85.);
                    }
                }
                continue;
            }
            if i < 2 {
                if u.pos.distance_to(home) < 125. {
                    u.hp = (u.hp + dt * 85.).min(u.max);
                }
                if i == 1 || autoplay {
                    self.think[i] -= dt;
                    if self.think[i] <= 0. {
                        self.think[i] = 0.32;
                        self.bot(i);
                    }
                    self.units[i].walk(self.bot_goal[i], dt);
                } else if let Some(goal) = self.goal {
                    u.walk(goal, dt);
                    if !u.moving {
                        self.goal = None;
                    }
                }
            }
            let u = &self.units[i];
            if u.kind == Core {
                continue;
            }
            if let Some(j) = self.nearest(i, u.range) {
                let to = self.units[j].pos;
                let u = &mut self.units[i];
                if u.attack <= 0. {
                    u.attack = if u.kind == Tower { 1.15 } else { 0.86 };
                    u.left = to.x < u.pos.x;
                    self.effects.push(Effect {
                        from: u.pos,
                        to,
                        radius: 0.,
                        team: u.team,
                        time: 0.14,
                        damage: 0.,
                    });
                    let damage = u.damage;
                    self.hit(j, damage);
                }
            } else if u.kind == Guard {
                let goal = self
                    .nearest(i, 175.)
                    .map(|j| self.units[j].pos)
                    .unwrap_or(V::new(self.units[5 - u.team].pos.x, u.lane));
                self.units[i].walk(goal, dt);
            }
        }
        self.units.retain(|u| u.kind != Guard || u.alive());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bots_can_finish() {
        for (hero, auto) in [(Kiro, true), (Vesper, true), (Kiro, false), (Vesper, false)] {
            let mut b = Battle::new(hero);
            for _ in 0..36000 {
                b.tick(1. / 60., auto);
                if b.winner().is_some() {
                    break;
                }
            }
            assert!(
                b.winner().is_some(),
                "stalemate for {hero:?}, autoplay={auto}"
            );
            if !auto {
                assert_eq!(b.winner(), Some(1));
            }
        }
    }
    #[test]
    fn core_is_locked_until_tower_falls() {
        let mut b = Battle::new(Kiro);
        let p = b.units[5].pos;
        b.burst(0, p, 50., 3000.);
        assert_eq!(b.winner(), None);
        b.hit(3, 9999.);
        b.burst(0, p, 50., 3000.);
        assert_eq!(b.winner(), Some(0));
    }
    #[test]
    fn shield_and_cooldowns() {
        let mut b = Battle::new(Kiro);
        b.cast(0, 1, V::ZERO);
        b.hit(0, 100.);
        assert_eq!(b.units[0].hp, 615.);
        b.tick(0.1, false);
        b.cast(0, 1, V::ZERO);
        assert!(b.units[0].cd[1] < 10.);
    }
    #[test]
    fn mage_blinks_heals_and_hits_after_delay() {
        let mut b = Battle::new(Vesper);
        let start = b.units[0].pos;
        let target = b.units[3].pos;
        b.hit(0, 200.);
        b.cast(0, 1, start);
        assert_eq!(b.units[0].hp, 405.);
        b.cast(0, 2, start + V::RIGHT * 500.);
        assert_eq!(b.units[0].pos, start + V::RIGHT * 172.);
        b.units[0].pos = target - V::RIGHT * 280.;
        b.cast(0, 0, target);
        b.cast(0, 3, target);
        let full = b.units[3].hp;
        b.tick(0.1, false);
        assert_eq!(b.units[3].hp, full);
        for _ in 0..15 {
            b.tick(1. / 60., false);
        }
        let after_fireball = b.units[3].hp;
        assert!(after_fireball < full);
        for _ in 0..36 {
            b.tick(1. / 60., false);
        }
        assert!(b.units[3].hp < after_fireball);
    }
    #[test]
    fn dead_hero_cannot_cast_and_returns_home() {
        let mut b = Battle::new(Kiro);
        b.hit(0, 9999.);
        b.cast(0, 3, V::ZERO);
        assert!(b.effects.is_empty());
        assert_eq!(b.kills, [0, 1]);
        for _ in 0..310 {
            b.tick(1. / 60., false);
        }
        assert!(b.units[0].alive());
        assert_eq!(b.units[0].hp, b.units[0].max);
    }
}
