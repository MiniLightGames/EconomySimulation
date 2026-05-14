use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};
use sim_ecs::components::*;
use sim_ecs::markers::*;

#[derive(Resource, Debug, Clone, Default, Serialize, Deserialize)]
pub struct AnalyticsData {
    pub tick_history: Vec<TickSnapshot>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TickSnapshot {
    pub tick: u64,
    pub total_gdp: f64,
    pub avg_unemployment: f64,
    pub avg_inflation: f64,
    pub total_trade_volume: f64,
    pub active_wars: u32,
    pub avg_stability: f64,
    pub total_population: u64,
    pub price_indices: Vec<(u32, f64)>,
}

/// Collects analytics data each tick.
pub fn analytics_system(
    tick: Res<sim_core::TickCounter>,
    mut analytics: ResMut<AnalyticsData>,
    countries: Query<(&Country, &CountryEconomy, &CountryPolitics), With<CountryMarker>>,
    markets: Query<&Market, With<MarketMarker>>,
    cohorts: Query<&PopulationCohort, With<PopulationMarker>>,
    wars: Query<&War, With<WarMarker>>,
) {
    let total_gdp: f64 = countries.iter().map(|(_, e, _)| e.gdp).sum();
    let avg_unemployment: f64 = {
        let vals: Vec<f64> = countries.iter().map(|(_, e, _)| e.unemployment).collect();
        if vals.is_empty() { 0.0 } else { vals.iter().sum::<f64>() / vals.len() as f64 }
    };
    let avg_inflation: f64 = {
        let vals: Vec<f64> = countries.iter().map(|(_, e, _)| e.inflation).collect();
        if vals.is_empty() { 0.0 } else { vals.iter().sum::<f64>() / vals.len() as f64 }
    };
    let total_trade: f64 = markets.iter().map(|m| m.volume_traded).sum();
    let active_wars = wars
        .iter()
        .filter(|w| w.status == sim_core::WarStatus::Active)
        .count() as u32;
    let avg_stability: f64 = {
        let vals: Vec<f64> = countries.iter().map(|(_, _, p)| p.stability).collect();
        if vals.is_empty() { 0.0 } else { vals.iter().sum::<f64>() / vals.len() as f64 }
    };
    let total_pop: u64 = cohorts.iter().map(|c| c.count).sum();

    let price_indices: Vec<(u32, f64)> = markets
        .iter()
        .map(|m| (m.product_id.0, m.current_price))
        .collect();

    analytics.tick_history.push(TickSnapshot {
        tick: tick.current_tick,
        total_gdp,
        avg_unemployment,
        avg_inflation,
        total_trade_volume: total_trade,
        active_wars,
        avg_stability,
        total_population: total_pop,
        price_indices,
    });

    // Keep only last 520 ticks (~10 years)
    if analytics.tick_history.len() > 520 {
        analytics.tick_history.remove(0);
    }
}
