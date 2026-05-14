use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Resource, Debug, Clone, Serialize, Deserialize)]
pub struct TickCounter {
    pub current_tick: u64,
    pub ticks_per_year: u64,
    pub season_start_tick: u64,
    pub season_duration_ticks: u64,
}

impl Default for TickCounter {
    fn default() -> Self {
        Self {
            current_tick: 0,
            ticks_per_year: 52, // weekly ticks
            season_start_tick: 0,
            season_duration_ticks: 52 * 2, // ~2 years per season
        }
    }
}

impl TickCounter {
    pub fn advance(&mut self) {
        self.current_tick += 1;
    }

    pub fn current_year(&self) -> u64 {
        self.current_tick / self.ticks_per_year
    }

    pub fn current_week(&self) -> u64 {
        self.current_tick % self.ticks_per_year
    }

    pub fn season_progress(&self) -> f64 {
        let elapsed = self.current_tick - self.season_start_tick;
        elapsed as f64 / self.season_duration_ticks as f64
    }

    pub fn is_season_end(&self) -> bool {
        let elapsed = self.current_tick - self.season_start_tick;
        elapsed >= self.season_duration_ticks
    }
}
