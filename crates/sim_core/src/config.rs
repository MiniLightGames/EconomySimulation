use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Resource, Debug, Clone, Serialize, Deserialize)]
pub struct SimulationConfig {
    pub max_price_change_normal: f64,
    pub max_price_change_crisis: f64,
    pub price_adjustment_speed: f64,
    pub bankruptcy_threshold_ticks: u32,
    pub base_tax_compliance: f64,
    pub protest_threshold: f64,
    pub coup_risk_threshold: f64,
    pub war_desire_threshold: f64,
    pub opportunity_score_threshold: f64,
    pub migration_pressure_threshold: f64,
    pub inflation_target: f64,
}

impl Default for SimulationConfig {
    fn default() -> Self {
        Self {
            max_price_change_normal: 0.20,
            max_price_change_crisis: 0.75,
            price_adjustment_speed: 0.15,
            bankruptcy_threshold_ticks: 8,
            base_tax_compliance: 0.75,
            protest_threshold: 0.6,
            coup_risk_threshold: 0.8,
            war_desire_threshold: 0.7,
            opportunity_score_threshold: 0.3,
            migration_pressure_threshold: 0.5,
            inflation_target: 0.02,
        }
    }
}
