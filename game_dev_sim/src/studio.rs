use crate::catalog::*;

const START_CASH: i32 = 2500;
const MIN_BUDGET: i32 = MIN_WEEKS * Task::Code.cost();

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Release {
    pub game: GameSpec,
    pub rating: i32,
    pub copies: i32,
    pub profit: i32,
}

impl Release {
    pub fn income(self) -> i32 {
        self.copies * SALE_PRICE
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Pitch,
    Work,
    Report(Release),
}

pub struct Studio {
    pub phase: Phase,
    pub cash: i32,
    pub fans: i32,
    pub week: i32,
    pub game: GameSpec,
    pub history: Vec<Release>,
    upgrades: Vec<Upgrade>,
    effort: [i32; 3],
    job: Option<Task>,
    progress: f32,
}

impl Default for Studio {
    fn default() -> Self {
        Self {
            phase: Phase::Pitch,
            cash: START_CASH,
            fans: 0,
            week: 1,
            game: GAMES[0],
            history: Vec::new(),
            upgrades: Vec::new(),
            effort: [0; 3],
            job: None,
            progress: 0.,
        }
    }
}

impl Studio {
    pub fn trend(&self) -> GameSpec {
        Self::trend_at(self.week)
    }

    pub fn trend_at(week: i32) -> GameSpec {
        GAMES[(week as usize - 1) / 4 % GAMES.len()]
    }

    pub fn finished(&self) -> bool {
        self.history.len() >= RELEASE_LIMIT || self.cash < MIN_BUDGET
    }

    pub fn weeks(&self) -> i32 {
        self.effort.iter().sum()
    }

    pub fn worked(&self, task: Task) -> i32 {
        self.effort[task as usize]
    }

    pub fn job(&self) -> Option<Task> {
        self.job
    }

    pub fn progress(&self) -> f32 {
        self.progress
    }

    pub fn project_cost(&self) -> i32 {
        Task::ALL
            .into_iter()
            .map(|t| self.worked(t) * t.cost())
            .sum()
    }

    pub fn equipment_cost(&self) -> i32 {
        self.upgrades.iter().map(|u| u.price()).sum()
    }

    pub fn owns(&self, item: Upgrade) -> bool {
        self.upgrades.contains(&item)
    }

    // Reserveer de lopende taak en genoeg goedkope weken om te mogen publiceren.
    fn reserve(&self, pending: Option<Task>) -> i32 {
        if self.phase != Phase::Work {
            return MIN_BUDGET;
        }
        let remaining = (MIN_WEEKS - self.weeks() - i32::from(pending.is_some())).max(0);
        remaining * Task::Code.cost() + pending.map_or(0, Task::cost)
    }

    pub fn can_buy(&self, item: Upgrade) -> bool {
        !matches!(self.phase, Phase::Report(_))
            && !self.owns(item)
            && self.cash >= item.price() + self.reserve(self.job)
    }

    pub fn buy(&mut self, item: Upgrade) {
        if self.can_buy(item) {
            self.cash -= item.price();
            self.upgrades.push(item);
        }
    }

    pub fn start(&mut self, game: GameSpec) {
        if self.phase != Phase::Pitch {
            return;
        }
        self.game = game;
        self.effort = [0; 3];
        self.phase = Phase::Work;
    }

    pub fn can_schedule(&self, task: Task) -> bool {
        self.phase == Phase::Work
            && self.job.is_none()
            && self.weeks() < MAX_WEEKS
            && self.worked(task) < task.target(self.game)
            && self.cash >= self.reserve(Some(task))
    }

    pub fn schedule(&mut self, task: Task) {
        if self.can_schedule(task) {
            self.job = Some(task);
        }
    }

    pub fn cancel(&mut self) {
        self.job = None;
        self.progress = 0.;
    }

    pub fn advance(&mut self, seconds: f32) {
        let Some(task) = self.job else { return };
        let duration = if self.owns(Upgrade::TurboPc) { 9. } else { 14. };
        let bonus = match task {
            Task::Code if self.owns(Upgrade::Aero) => 1.25,
            Task::Graphics if self.owns(Upgrade::Prism) => 2.,
            _ => 1.,
        };
        self.progress += seconds * bonus / duration;
        if self.progress >= 1. {
            self.effort[task as usize] += 1;
            self.cash -= task.cost();
            self.week += 1;
            self.cancel();
        }
    }

    pub fn can_publish(&self) -> bool {
        self.phase == Phase::Work && self.job.is_none() && self.weeks() >= MIN_WEEKS
    }

    fn sales_report(&self) -> Release {
        let game = self.game;
        let rating = 2
            + 4 * self.worked(Task::Code) / game.code
            + 4 * self.worked(Task::Graphics) / game.graphics;
        let trend = if self.trend() == game { 100 } else { 0 };
        let modem = if self.owns(Upgrade::Modem) { 50 } else { 0 };
        let copies = rating * rating * game.base_sales / 100
            + trend
            + self.worked(Task::Promotion) * rating * 7
            + self.fans / 3
            + modem;
        Release {
            game,
            rating,
            copies,
            profit: copies * SALE_PRICE - self.project_cost(),
        }
    }

    pub fn publish(&mut self) {
        if !self.can_publish() {
            return;
        }
        let report = self.sales_report();
        self.cash += report.income();
        self.fans += report.copies * report.rating / 40;
        self.history.push(report);
        self.phase = Phase::Report(report);
    }

    pub fn next_project(&mut self) {
        if !matches!(self.phase, Phase::Report(_)) {
            return;
        }
        if self.finished() {
            *self = Self::default();
        } else {
            self.phase = Phase::Pitch;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Task::*;
    fn work(s: &mut Studio, tasks: &[Task]) {
        for &task in tasks {
            s.schedule(task);
            s.advance(14.);
        }
    }
    #[test]
    fn three_hits_and_restart() {
        let mut s = Studio::default();
        for _ in 0..RELEASE_LIMIT {
            s.start(GAMES[1]);
            work(&mut s, &[Code, Code, Code, Graphics, Promotion, Promotion]);
            s.publish();
            assert!(matches!(s.phase, Phase::Report(Release { rating: 10, .. })));
            if !s.finished() {
                s.next_project();
            }
        }
        assert!(s.cash >= GOAL && s.finished());
        s.next_project();
        assert_eq!(s.cash, START_CASH);
        assert!(s.history.is_empty());
    }
    #[test]
    fn reserve_allows_release() {
        let mut s = Studio {
            cash: 540,
            ..Studio::default()
        };
        s.start(GAMES[2]);
        s.schedule(Promotion);
        s.publish();
        assert!(s.job().is_none());
        assert_eq!(s.phase, Phase::Work);
        work(&mut s, &[Code, Code, Graphics]);
        s.publish();
        assert!(matches!(s.phase, Phase::Report(_)));
    }
    #[test]
    fn release_records_net_profit_once() {
        let mut s = Studio::default();
        s.buy(Upgrade::Modem);
        s.start(GAMES[1]);
        work(&mut s, &[Code, Code, Code, Graphics]);
        s.publish();
        s.publish();
        assert_eq!(
            s.history,
            [Release {
                game: GAMES[1],
                rating: 10,
                copies: 450,
                profit: 2880
            }]
        );
        assert_eq!((s.cash, s.fans, s.week), (4730, 112, 5));
    }
    #[test]
    fn pending_job_blocks_overwrite_and_release() {
        let mut s = Studio::default();
        s.start(GAMES[0]);
        work(&mut s, &[Code, Code, Code]);
        s.schedule(Graphics);
        s.schedule(Promotion);
        s.publish();
        assert_eq!(s.job(), Some(Graphics));
        assert_eq!(s.phase, Phase::Work);
        s.cancel();
        s.publish();
        assert_eq!(s.history.len(), 1);
    }
}
