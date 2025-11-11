use crate::CharacterStats;

#[derive(Clone)]
pub struct Damage {
    pub amount: i32,
    pub defensible: bool,
    pub dodgeable: bool,
    pub consume: bool,
    pub message: String,
}

#[derive(Clone)]
pub struct StatChange {
    pub stats: CharacterStats,
    pub consume: bool,
    pub message: String,
}

#[derive(Clone)]
pub enum Status {
    Damage(Damage),
    StatChange(StatChange),
}

pub enum MoveResult {
    Success,
    Status(Status),
    Statuses(Vec<Status>),
    Miss,
}
