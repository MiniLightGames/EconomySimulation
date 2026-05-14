use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};

use sim_core::*;

#[derive(Component, Debug, Clone)]
pub struct PurchaseIntent {
    pub buyer: Entity,
    pub product_id: ProductId,
    pub quantity: f64,
    pub max_price: f64,
    pub priority: u32,
    pub region_id: RegionId,
}

#[derive(Component, Debug, Clone)]
pub struct ProductionOrderIntent {
    pub company: Entity,
    pub recipe_id: RecipeId,
    pub target_output: f64,
}

#[derive(Component, Debug, Clone)]
pub struct HiringIntent {
    pub company: Entity,
    pub profession: crate::components::Profession,
    pub count: u32,
    pub wage_offer: Money,
    pub region_id: RegionId,
}

#[derive(Component, Debug, Clone)]
pub struct ShipmentIntent {
    pub origin: Entity,
    pub destination: Entity,
    pub product_id: ProductId,
    pub quantity: f64,
    pub contract_id: Option<ContractId>,
}

#[derive(Component, Debug, Clone)]
pub struct ModifierIntent {
    pub target: Entity,
    pub field: String,
    pub operation: crate::components::ModifierOp,
    pub value: f64,
    pub source: String,
    pub duration_ticks: Option<u32>,
}

#[derive(Component, Debug, Clone)]
pub struct LoanIntent {
    pub borrower: Entity,
    pub amount: Money,
    pub interest_rate: f64,
    pub duration_ticks: u32,
}

#[derive(Component, Debug, Clone)]
pub struct FiringIntent {
    pub company: Entity,
    pub count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerCommand {
    pub player_id: PlayerId,
    pub command_type: PlayerCommandType,
    pub tick_issued: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PlayerCommandType {
    BuildFacility {
        facility_type: String,
        region_id: RegionId,
    },
    BuyProduct {
        product_id: ProductId,
        quantity: f64,
        region_id: RegionId,
    },
    SellProduct {
        product_id: ProductId,
        quantity: f64,
        region_id: RegionId,
    },
    LobbyLaw {
        law_id: LawId,
        investment: f64,
    },
}
