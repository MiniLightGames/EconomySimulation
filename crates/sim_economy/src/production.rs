use bevy_ecs::prelude::*;
use sim_ecs::components::*;
use sim_ecs::markers::*;

/// Plans production for each company based on demand, inventory, and capacity.
pub fn production_planning_system(
    mut companies: Query<
        (&Company, &mut CompanyProduction, &CompanyFinance, &Inventory),
        With<CompanyMarker>,
    >,
    markets: Query<&Market, With<MarketMarker>>,
    recipe_registry: Res<sim_core::registry::RecipeRegistry>,
) {
    for (company, mut production, finance, inventory) in companies.iter_mut() {
        if company.lifecycle != sim_core::Lifecycle::Active {
            production.current_output = 0.0;
            continue;
        }

        let Some(recipe) = recipe_registry.get(production.recipe_id) else {
            continue;
        };

        let market_demand: f64 = markets
            .iter()
            .filter(|m| {
                recipe
                    .outputs
                    .iter()
                    .any(|(pid, _)| *pid == m.product_id)
                    && m.region_id == Some(company.region_id)
            })
            .map(|m| m.demand)
            .sum();

        let forecast = market_demand * 0.3;

        let current_inventory: f64 = recipe
            .outputs
            .iter()
            .map(|(pid, _)| inventory.get(*pid))
            .sum();

        let desired_inventory = forecast * 4.0;
        let production_gap = (desired_inventory - current_inventory).max(0.0);

        let input_constraint = recipe
            .inputs
            .iter()
            .map(|(pid, ratio)| {
                if *ratio > 0.0 {
                    inventory.get(*pid) / ratio
                } else {
                    f64::MAX
                }
            })
            .fold(f64::MAX, f64::min);

        let labor_constraint = if recipe.labor_required > 0.0 {
            production.employees as f64 / recipe.labor_required
        } else {
            f64::MAX
        };

        let capital_constraint = if finance.cash.0 > 0.0 {
            production.capacity
        } else {
            0.0
        };

        let planned_output = production_gap
            .min(production.capacity)
            .min(input_constraint)
            .min(labor_constraint)
            .min(capital_constraint)
            .max(0.0);

        production.current_output = planned_output * production.efficiency;
    }
}

/// Executes production: consumes inputs, creates outputs.
pub fn production_execution_system(
    mut companies: Query<
        (&Company, &CompanyProduction, &mut Inventory, &mut CompanyFinance),
        With<CompanyMarker>,
    >,
    recipe_registry: Res<sim_core::registry::RecipeRegistry>,
) {
    for (company, production, mut inventory, mut finance) in companies.iter_mut() {
        if company.lifecycle != sim_core::Lifecycle::Active || production.current_output <= 0.0 {
            continue;
        }

        let Some(recipe) = recipe_registry.get(production.recipe_id) else {
            continue;
        };

        let mut actual_output = production.current_output;
        for (input_product, input_ratio) in &recipe.inputs {
            let required = actual_output * input_ratio;
            let available = inventory.get(*input_product);
            if available < required && *input_ratio > 0.0 {
                actual_output = actual_output.min(available / input_ratio);
            }
        }

        if actual_output <= 0.0 {
            return;
        }

        for (input_product, input_ratio) in &recipe.inputs {
            let consumed = actual_output * input_ratio;
            inventory.remove(*input_product, consumed);
        }

        for (output_product, output_ratio) in &recipe.outputs {
            let produced = actual_output * output_ratio;
            inventory.add(*output_product, produced);
        }

        let labor_cost = production.employees as f64 * production.wage_per_worker.0;
        finance.costs = finance.costs + sim_core::Money(labor_cost);
    }
}
