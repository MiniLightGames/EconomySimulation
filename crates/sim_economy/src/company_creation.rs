use bevy_ecs::prelude::*;
use sim_ecs::components::*;
use sim_ecs::markers::*;

/// Spawns new companies when market opportunities exist.
pub fn company_creation_system(
    mut commands: Commands,
    markets: Query<&Market, With<MarketMarker>>,
    companies: Query<&Company, With<CompanyMarker>>,
    recipe_registry: Res<sim_core::registry::RecipeRegistry>,
) {
    for market in markets.iter() {
        if market.shortage <= 0.0 || market.demand <= 0.0 {
            continue;
        }

        let shortage_ratio = market.shortage / market.demand;
        if shortage_ratio < 0.15 {
            continue;
        }

        let existing_producers: usize = companies
            .iter()
            .filter(|c| {
                c.lifecycle == sim_core::Lifecycle::Active
                    && Some(c.region_id) == market.region_id
                    && c.sector == sim_core::ProductCategory::Food
            })
            .count();

        if existing_producers > 5 {
            continue;
        }

        let recipes = recipe_registry.recipes_for_product(market.product_id);
        if recipes.is_empty() {
            continue;
        }

        let recipe = recipes[0];
        let region_id = match market.region_id {
            Some(id) => id,
            None => continue,
        };
        let country_id = match market.country_id {
            Some(id) => id,
            None => continue,
        };

        commands.spawn((
            Company {
                owner: None,
                name: format!("New Company ({})", market.product_id.0),
                company_type: sim_core::CompanyType::SmallBusiness,
                country_id,
                region_id,
                sector: sim_core::ProductCategory::Food,
                lifecycle: sim_core::Lifecycle::Active,
            },
            CompanyFinance::default(),
            CompanyProduction {
                recipe_id: recipe.id,
                capacity: market.shortage * 0.3,
                current_output: 0.0,
                efficiency: 0.8,
                employees: 5,
                wage_per_worker: sim_core::Money(80.0),
            },
            Inventory::default(),
            CompanyMarker,
        ));
    }
}
