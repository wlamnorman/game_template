mod combat;
mod shop;

use rand::{Rng, SeedableRng};
use rand_xoshiro::Xoroshiro128StarStar;

use crate::core::{
    phases::{combat::CombatState, shop::ShopState},
    player::Player,
};

pub(crate) struct RunState {
    #[allow(dead_code)]
    pub(crate) rng: Xoroshiro128StarStar,
    pub(crate) phase: PhaseState,
    #[allow(dead_code)]
    pub(crate) player: Player,
}

pub(crate) enum PhaseState {
    Shop(ShopState),
    #[allow(dead_code)]
    Combat(CombatState),
}

impl RunState {
    pub(crate) fn new(seed: Option<u64>) -> Self {
        let seed = seed.unwrap_or_else(|| rand::rng().random());
        let rng = Xoroshiro128StarStar::seed_from_u64(seed);

        Self {
            rng,
            phase: PhaseState::Shop(ShopState::new()),
            player: Player::new(),
        }
    }
}
