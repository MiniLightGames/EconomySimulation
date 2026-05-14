use bevy_ecs::prelude::*;
use sim_ecs::components::*;
use sim_ecs::markers::*;

/// Applies government subsidies to markets and companies.
pub fn subsidy_system(
    countries: Query<(&Country, &CountryBudget), With<CountryMarker>>,
    mut markets: Query<&mut Market, With<MarketMarker>>,
) {
    for (country, budget) in countries.iter() {
        if budget.subsidy_spending.0 <= 0.0 {
            continue;
        }

        for mut market in markets.iter_mut() {
            if market.country_id != Some(country.id) {
                continue;
            }

            // Subsidies reduce effective price for basic goods
            let subsidy_effect = budget.subsidy_spending.0 / (market.demand.max(1.0) * 100.0);
            market.current_price = (market.current_price * (1.0 - subsidy_effect.min(0.3))).max(0.01);
        }
    }
}
