use bevy_ecs::prelude::*;
use sim_core::config::SimulationConfig;
use sim_ecs::components::*;
use sim_ecs::markers::*;

/// Updates market prices based on supply/demand dynamics.
pub fn price_update_system(
    mut markets: Query<&mut Market, With<MarketMarker>>,
    config: Res<SimulationConfig>,
) {
    for mut market in markets.iter_mut() {
        let supply = market.supply.max(0.01);
        let demand = market.demand.max(0.01);
        let scarcity_factor = demand / supply;

        let target_price = market.current_price * scarcity_factor;

        let price_delta = target_price - market.current_price;
        let adjusted_delta = price_delta * config.price_adjustment_speed;

        let max_change = market.current_price * config.max_price_change_normal;
        let clamped_delta = adjusted_delta.clamp(-max_change, max_change);

        market.previous_price = market.current_price;
        market.current_price = (market.current_price + clamped_delta).max(0.01);
    }
}
