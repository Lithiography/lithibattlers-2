use std::rc::Rc;

use log::info;

use crate::character::CharacterStats;
use crate::damage::{Damage, MoveResult};
use crate::utils::Move;
use crate::{Character, Status, get_and_set};

#[derive(Clone, Default)]
pub struct MovePunch {}

impl Move for MovePunch {
    fn use_move(&self, user: &mut dyn Character, target: &mut dyn Character) -> MoveResult {
        MoveResult::Status(Status::Damage(Damage {
            amount: (user.get_curr_stats().attack as f32 * 0.7) as i32,
            defensible: true,
            dodgeable: true,
            consume: true,
            message: format!(
                "{} punched {} for {} damage.",
                user.get_name(),
                target.get_name(),
                "{}"
            ),
        }))
    }
}

pub struct CharacterBaud {
    pub name: String,
    pub base_stats: CharacterStats,
    pub curr_stats: CharacterStats,
    pub effects: Vec<Status>,
    pub moves: Vec<Rc<dyn Move>>,
}

impl Default for CharacterBaud {
    fn default() -> Self {
        Self {
            name: "Baud".to_string(),
            base_stats: CharacterStats {
                health: 4123,
                mana: 50,
                attack: 70,
                defense: 30,
                speed: 100,
            },
            curr_stats: CharacterStats {
                health: 4123,
                mana: 50,
                attack: 70,
                defense: 30,
                speed: 100,
            },
            effects: Vec::new(),
            moves: vec![Rc::new(MovePunch::default())],
        }
    }
}

impl Character for CharacterBaud {
    get_and_set!(name, String);
    get_and_set!(curr_stats, CharacterStats);
    get_and_set!(base_stats, CharacterStats);

    fn consume_effects(&mut self, status: Status) -> Option<Status> {
        match &status {
            Status::Damage(_damage) => Some(status),
            Status::StatChange(stat_change) => {
                self.curr_stats += stat_change.stats;
                info!(
                    "{}",
                    stat_change
                        .message
                        .replace("{}", &stat_change.stats.health.to_string())
                );
                if stat_change.consume {
                    None
                } else {
                    Some(status)
                }
            }
        }
    }

    fn consume_damage(&mut self, status: Status) -> Option<Status> {
        match &status {
            Status::Damage(damage) => {
                self.base_stats.health -= damage.amount - self.curr_stats.defense;
                info!(
                    "{}",
                    damage
                        .message
                        .replace("{}", &(damage.amount - self.curr_stats.defense).to_string())
                );
                if damage.consume { None } else { Some(status) }
            }
            Status::StatChange(_stat_change) => Some(status),
        }
    }

    fn consume_all(&mut self) {
        let mut out_effects: Vec<Status> = Vec::new();
        for status in self.effects.clone().iter() {
            if let Some(status) = self.consume_effects(status.clone()) {
                out_effects.push(status)
            }
        }

        for status in self.effects.clone().iter() {
            if let Some(status) = self.consume_damage(status.clone()) {
                out_effects.push(status)
            }
        }
        self.effects = out_effects;
    }

    fn apply_effect(&mut self, status: Status) {
        self.effects.push(status);
    }

    fn get_moves(&self) -> Vec<Rc<dyn crate::utils::Move>> {
        self.moves.clone()
    }
}
