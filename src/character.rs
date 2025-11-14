use std::rc::Rc;

use crate::{damage::Status, decl_get_and_set, get_and_set};

pub trait Character {
    decl_get_and_set!(name, String);
    fn consume_effects(&mut self, status: Status) -> Option<Status>;
    fn consume_damage(&mut self, status: Status) -> Option<Status>;
    fn consume_all(&mut self);
    decl_get_and_set!(curr_stats, CharacterStats);
    decl_get_and_set!(base_stats, CharacterStats);
    fn apply_effect(&mut self, status: Status);
    fn get_moves(&self) -> Vec<Rc<dyn crate::utils::Move>>;
}

#[derive(Clone, Copy)]
pub struct CharacterStats {
    pub health: i32,
    pub mana: i32,
    pub attack: i32,
    pub defense: i32,
    pub speed: i32,
}

impl CharacterStats {
    get_and_set!(health, i32);
    get_and_set!(mana, i32);
    get_and_set!(attack, i32);
    get_and_set!(defense, i32);
    get_and_set!(speed, i32);
}

/*impl Add for CharacterStats {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            health: self.health + other.health,
            mana: self.mana + other.mana,
            attack: self.attack + other.attack,
            defense: self.defense + other.defense,
            speed: self.speed + other.speed,
        }
    }
}*/

impl std::ops::AddAssign for CharacterStats {
    fn add_assign(&mut self, other: Self) {
        self.health = self.health + other.health;
        self.mana = self.mana + other.mana;
        self.attack = self.attack + other.attack;
        self.defense = self.defense + other.defense;
        self.speed = self.speed + other.speed;
    }
}
