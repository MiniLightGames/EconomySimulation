use bevy_ecs::prelude::*;
use sim_ecs::components::*;
use sim_ecs::intents::PurchaseIntent;
use sim_ecs::markers::*;

/// Resolves market clearing: matches supply with demand.
pub fn market_clearing_system(
    mut commands: Commands,
    mut markets: Query<&mut Market, With<MarketMarker>>,
    purchase_intents: Query<(Entity, &PurchaseIntent)>,
    mut inventories: Query<&mut Inventory>,
) {
    for mut market in markets.iter_mut() {
        let mut total_demand = 0.0;
        let mut relevant_intents: Vec<(Entity, f64, f64, u32, Entity)> = Vec::new();

        for (intent_entity, intent) in purchase_intents.iter() {
            if intent.product_id == market.product_id
                && Some(intent.region_id) == market.region_id
            {
                total_demand += intent.quantity;
                relevant_intents.push((
                    intent_entity,
                    intent.quantity,
                    intent.max_price,
                    intent.priority,
                    intent.buyer,
                ));
            }
        }

        market.demand = total_demand;
        let available_supply = market.supply;

        if available_supply >= total_demand {
            for (intent_entity, quantity, _price, _priority, _buyer) in &relevant_intents {
                market.volume_traded += quantity;
                commands.entity(*intent_entity).despawn();
            }
            market.surplus = available_supply - total_demand;
            market.shortage = 0.0;
            market.supply -= total_demand;
        } else {
            relevant_intents.sort_by(|a, b| b.3.cmp(&a.3));

            let mut remaining_supply = available_supply;
            for (intent_entity, quantity, _price, _priority, _buyer) in &relevant_intents {
                let allocated = quantity.min(remaining_supply);
                remaining_supply -= allocated;
                market.volume_traded += allocated;
                commands.entity(*intent_entity).despawn();

                if remaining_supply <= 0.0 {
                    break;
                }
            }

            market.shortage = total_demand - available_supply;
            market.surplus = 0.0;
            market.supply = remaining_supply;
        }
    }
}

/// Updates market supply from company inventories and incoming shipments.
pub fn market_supply_update_system(
    mut markets: Query<&mut Market, With<MarketMarker>>,
    companies: Query<(&Company, &Inventory), With<CompanyMarker>>,
    recipe_registry: Res<sim_core::registry::RecipeRegistry>,
) {
    for mut market in markets.iter_mut() {
        let mut total_supply = 0.0;

        for (company, inventory) in companies.iter() {
            if company.lifecycle != sim_core::Lifecycle::Active {
                continue;
            }
            if Some(company.region_id) != market.region_id {
                continue;
            }

            total_supply += inventory.get(market.product_id);
        }

        market.supply = total_supply;
    }
}
