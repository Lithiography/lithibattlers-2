use crate::{character::Character, damage::MoveResult};

pub trait Move {
    fn use_move(&self, user: &mut dyn Character, target: &mut dyn Character) -> MoveResult;
}
