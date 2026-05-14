use bevy_ecs::prelude::*;
use sim_core::registry::ProductRegistry;
use sim_ecs::components::*;
use sim_ecs::intents::PurchaseIntent;
use sim_ecs::markers::*;

/// Generates household demand based on population needs, income, and prices.
pub fn household_demand_system(
    mut commands: Commands,
    cohorts: Query<(Entity, &PopulationCohort, &PopulationNeeds), With<PopulationMarker>>,
    markets: Query<&Market, With<MarketMarker>>,
    product_registry: Res<ProductRegistry>,
) {
    for (_entity, cohort, needs) in cohorts.iter() {
        let available_budget = cohort.income_level * cohort.count as f64;

        let need_values = [
            (sim_core::registry::NeedType::Food, needs.food),
            (sim_core::registry::NeedType::Water, needs.water),
            (sim_core::registry::NeedType::Housing, needs.housing),
            (sim_core::registry::NeedType::Healthcare, needs.healthcare),
            (sim_core::registry::NeedType::Safety, needs.safety),
            (sim_core::registry::NeedType::Social, needs.social),
            (sim_core::registry::NeedType::Status, needs.status),
            (sim_core::registry::NeedType::Meaning, needs.meaning),
        ];

        let total_pressure: f64 = need_values.iter().map(|(_, v)| v).sum();
        if total_pressure <= 0.0 {
            continue;
        }

        for (need_type, pressure) in &need_values {
            if *pressure <= 0.01 {
                continue;
            }

            let budget_share = available_budget * (pressure / total_pressure);

            for product_def in product_registry.products.values() {
                if product_def.base_need != Some(*need_type) {
                    continue;
                }

                let market_price = markets
                    .iter()
                    .find(|m| {
                        m.product_id == product_def.id
                            && m.region_id == Some(cohort.region_id)
                    })
                    .map(|m| m.current_price)
                    .unwrap_or(product_def.base_price);

                if market_price <= 0.0 {
                    continue;
                }

                let raw_demand = cohort.count as f64 * 0.1 * pressure;
                let income_factor = (budget_share / (raw_demand * market_price)).min(1.0);
                let price_factor = (product_def.base_price / market_price).sqrt().min(2.0);
                let employment_factor = 0.5 + 0.5 * cohort.employment;

                let adjusted_demand =
                    raw_demand * income_factor * price_factor * employment_factor;

                if adjusted_demand > 0.01 {
                    commands.spawn(PurchaseIntent {
                        buyer: _entity,
                        product_id: product_def.id,
                        quantity: adjusted_demand,
                        max_price: market_price * 1.2,
                        priority: match need_type {
                            sim_core::registry::NeedType::Food
                            | sim_core::registry::NeedType::Water => 10,
                            sim_core::registry::NeedType::Housing
                            | sim_core::registry::NeedType::Healthcare => 8,
                            sim_core::registry::NeedType::Safety => 7,
                            _ => 5,
                        },
                        region_id: cohort.region_id,
                    });
                }
            }
        }
    }
}

/// Generates company input demand based on production plans.
pub fn company_demand_system(
    mut commands: Commands,
    companies: Query<(Entity, &Company, &CompanyProduction, &CompanyFinance), With<CompanyMarker>>,
    recipe_registry: Res<sim_core::registry::RecipeRegistry>,
) {
    for (entity, company, production, finance) in companies.iter() {
        if company.lifecycle != sim_core::Lifecycle::Active {
            continue;
        }

        let Some(recipe) = recipe_registry.get(production.recipe_id) else {
            continue;
        };

        let target_output = production.current_output;
        if target_output <= 0.0 {
            continue;
        }

        for (input_product, input_ratio) in &recipe.inputs {
            let required = target_output * input_ratio;
            let max_price = finance.cash.0 / (recipe.inputs.len() as f64 * required).max(1.0);

            commands.spawn(PurchaseIntent {
                buyer: entity,
                product_id: *input_product,
                quantity: required,
                max_price,
                priority: 6,
                region_id: company.region_id,
            });
        }
    }
}
