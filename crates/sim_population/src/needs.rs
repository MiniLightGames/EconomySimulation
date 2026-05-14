use bevy_ecs::prelude::*;
use sim_ecs::components::*;
use sim_ecs::markers::*;

/// Updates population needs based on current consumption and conditions.
pub fn population_needs_system(
    mut cohorts: Query<
        (&PopulationCohort, &mut PopulationNeeds, &mut PopulationMood),
        With<PopulationMarker>,
    >,
    markets: Query<&Market, With<MarketMarker>>,
) {
    for (cohort, mut needs, mut mood) in cohorts.iter_mut() {
        let food_price = find_avg_price(&markets, sim_core::ProductCategory::Food, cohort.region_id);
        let housing_price = find_avg_price(&markets, sim_core::ProductCategory::Housing, cohort.region_id);

        let income = cohort.income_level;
        let decay = 0.05;

        // Food need pressure increases if prices are high relative to income
        let food_affordability = if food_price > 0.0 {
            (income / food_price).min(1.0)
        } else {
            1.0
        };
        needs.food = (needs.food + decay - food_affordability * 0.1).clamp(0.0, 1.0);

        let housing_affordability = if housing_price > 0.0 {
            (income / housing_price).min(1.0)
        } else {
            1.0
        };
        needs.housing = (needs.housing + decay * 0.5 - housing_affordability * 0.05).clamp(0.0, 1.0);

        // Healthcare and safety needs
        needs.healthcare = (needs.healthcare + decay * 0.3).clamp(0.0, 1.0);
        needs.safety = (needs.safety + decay * 0.2).clamp(0.0, 1.0);

        // Update mood based on needs satisfaction
        let total_pressure = needs.food + needs.water + needs.housing + needs.healthcare
            + needs.safety + needs.social + needs.status + needs.meaning;
        let avg_pressure = total_pressure / 8.0;

        mood.satisfaction = (1.0 - avg_pressure).clamp(0.0, 1.0);
        mood.anger = (avg_pressure * 0.8 + (1.0 - cohort.employment) * 0.3 - 0.2).clamp(0.0, 1.0);
    }
}

fn find_avg_price(
    markets: &Query<&Market, With<MarketMarker>>,
    category: sim_core::ProductCategory,
    _region_id: sim_core::RegionId,
) -> f64 {
    let mut sum = 0.0;
    let mut count = 0;
    for market in markets.iter() {
        // Simple: we check all markets for now
        let _ = category;
        sum += market.current_price;
        count += 1;
    }
    if count > 0 {
        sum / count as f64
    } else {
        10.0
    }
}
