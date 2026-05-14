use bevy_ecs::prelude::*;
use wasm_bindgen::prelude::*;

mod setup;
mod view;

use sim_core::*;
use sim_ecs::components::*;
use sim_ecs::markers::*;

#[wasm_bindgen]
pub struct SimulationEngine {
    world: World,
    schedule: Schedule,
}

#[wasm_bindgen]
impl SimulationEngine {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        let mut world = World::new();

        world.insert_resource(TickCounter::default());
        world.insert_resource(config::SimulationConfig::default());
        world.insert_resource(registry::ProductRegistry::default());
        world.insert_resource(registry::RecipeRegistry::default());
        world.insert_resource(sim_events::EventLog::default());
        world.insert_resource(sim_rules::RuleRegistry::default());
        world.insert_resource(sim_analytics::AnalyticsData::default());

        setup::setup_base_game(&mut world);

        let schedule = Self::build_schedule();

        Self { world, schedule }
    }

    fn build_schedule() -> Schedule {
        let mut schedule = Schedule::default();

        // Phase A: Intention generation
        schedule.add_systems((
            sim_population::population_needs_system,
            sim_economy::household_demand_system,
            sim_economy::company_demand_system,
            sim_economy::production_planning_system,
        ).chain());

        // Phase B: Resolution
        schedule.add_systems((
            sim_economy::production_execution_system,
            sim_economy::market_supply_update_system,
            sim_economy::market_clearing_system,
            sim_economy::price_update_system,
        ).chain().after(sim_economy::production_planning_system));

        // Finance & taxes
        schedule.add_systems((
            sim_finance::banking_system,
            sim_finance::contract_execution_system,
            sim_government::tax_collection_system,
            sim_government::budget_system,
            sim_government::subsidy_system,
        ).chain().after(sim_economy::price_update_system));

        // Politics & social
        schedule.add_systems((
            sim_politics::political_opinion_system,
            sim_politics::party_support_system,
            sim_politics::protest_system,
            sim_politics::election_system,
            sim_politics::coup_risk_system,
        ).chain().after(sim_government::budget_system));

        // Law
        schedule.add_systems((
            sim_law::law_application_system,
            sim_law::law_enforcement_system,
        ).after(sim_politics::coup_risk_system));

        // Military
        schedule.add_systems((
            sim_military::war_desire_system,
            sim_military::mobilization_system,
            sim_military::combat_system,
            sim_military::military_supply_system,
        ).chain().after(sim_law::law_enforcement_system));

        // Logistics
        schedule.add_systems((
            sim_logistics::logistics_capacity_system,
            sim_logistics::shipment_resolution_system,
        ).chain().after(sim_military::military_supply_system));

        // Migration, bankruptcy, company creation
        schedule.add_systems((
            sim_population::migration_system,
            sim_economy::bankruptcy_system,
            sim_economy::company_creation_system,
        ).chain().after(sim_logistics::shipment_resolution_system));

        // Analytics & rules
        schedule.add_systems((
            sim_analytics::analytics_system,
            sim_rules::rule_engine_system,
            sim_finance::player_finance_system,
        ).after(sim_economy::company_creation_system));

        // Labor
        schedule.add_systems(
            sim_population::labor_market_system
                .after(sim_economy::company_demand_system),
        );

        schedule
    }

    #[wasm_bindgen]
    pub fn tick(&mut self) {
        self.schedule.run(&mut self.world);

        let mut tick = self.world.resource_mut::<TickCounter>();
        tick.advance();
    }

    #[wasm_bindgen]
    pub fn get_world_view(&mut self) -> JsValue {
        let world_view = view::build_world_view(&mut self.world);
        serde_wasm_bindgen::to_value(&world_view).unwrap_or(JsValue::NULL)
    }

    #[wasm_bindgen]
    pub fn get_tick(&self) -> u64 {
        self.world.resource::<TickCounter>().current_tick
    }

    #[wasm_bindgen]
    pub fn get_analytics_json(&self) -> String {
        let analytics = self.world.resource::<sim_analytics::AnalyticsData>();
        serde_json::to_string(analytics).unwrap_or_default()
    }

    #[wasm_bindgen]
    pub fn get_events_json(&self) -> String {
        let events = self.world.resource::<sim_events::EventLog>();
        serde_json::to_string(&events.recent(50)).unwrap_or_default()
    }
}

impl Default for SimulationEngine {
    fn default() -> Self {
        Self::new()
    }
}
