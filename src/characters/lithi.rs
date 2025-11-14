use std::rc::Rc;

use crate::{
    character::{Character, CharacterStats},
    damage::Status,
    utils::Move,
};

pub struct MoveTelekineticBitchslap {
    pub name: String,
}

impl Default for MoveTelekineticBitchslap {
    fn default() -> Self {
        Self {
            name: "Telekinetic Bitchslap".to_string(),
        }
    }
}

impl Move for MoveTelekineticBitchslap {
    fn use_move(
        &self,
        user: &mut dyn crate::character::Character,
        target: &mut dyn crate::character::Character,
    ) -> crate::damage::MoveResult {
        crate::damage::MoveResult::Status(crate::damage::Status::Damage(crate::damage::Damage {
            amount: user.get_curr_stats().attack,
            defensible: true,
            dodgeable: true,
            consume: true,
            message: format!(
                "{} telekinetically bitchslapped {} for {} damage.",
                user.get_name(),
                target.get_name(),
                "{}"
            ),
        }))
    }
}

pub struct CharacterLithi {
    pub name: String,
    pub base_stats: CharacterStats,
    pub curr_stats: CharacterStats,
    pub effects: Vec<Status>,
    pub moves: Vec<Rc<dyn Move>>,
}

impl Default for CharacterLithi {
    fn default() -> Self {
        Self {
            name: "Lithi".to_string(),
            base_stats: CharacterStats {
                health: 4000,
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
            moves: vec![Rc::new(MoveTelekineticBitchslap::default())],
        }
    }
}

impl Character for CharacterLithi {
    crate::get_and_set!(name, String);
    fn consume_effects(&mut self, status: Status) -> Option<Status> {
        None
    }
    fn consume_damage(&mut self, status: Status) -> Option<Status> {
        None
    }
    fn consume_all(&mut self) {}
    crate::get_and_set!(curr_stats, CharacterStats);
    crate::get_and_set!(base_stats, CharacterStats);
    fn apply_effect(&mut self, status: Status) {
        self.effects.push(status);
    }
    fn get_moves(&self) -> Vec<Rc<dyn crate::utils::Move>> {
        self.moves.clone()
    }
}
