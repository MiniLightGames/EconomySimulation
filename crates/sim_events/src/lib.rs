use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};
use sim_core::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimEvent {
    pub tick: u64,
    pub event_type: SimEventType,
    pub description: String,
    pub cause: Option<String>,
    pub affected_entities: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SimEventType {
    // Economic
    ShortageStarted { product_id: ProductId, region_id: RegionId },
    ShortageEnded { product_id: ProductId, region_id: RegionId },
    PriceSpike { product_id: ProductId, change_pct: f64 },
    CompanyBankrupt { company_name: String },
    CompanyCreated { company_name: String },
    ContractSigned { contract_id: ContractId },
    ContractBreach { contract_id: ContractId },

    // Political
    ElectionHeld { country_id: CountryId, winner: String },
    LawPassed { law_name: String, country_id: CountryId },
    ProtestStarted { region_id: RegionId, intensity: f64 },
    CoupAttempt { country_id: CountryId, success: bool },

    // Military
    WarDeclared { attacker: CountryId, defender: CountryId },
    WarEnded { attacker: CountryId, defender: CountryId },
    BattleOccurred { region_id: RegionId, casualties: u64 },

    // Diplomatic
    TreatySigned { country_a: CountryId, country_b: CountryId },
    SanctionsImposed { sender: CountryId, target: CountryId },

    // Social
    MigrationWave { from_region: RegionId, count: u64 },

    // Construction
    BuildingCompleted { name: String, region_id: RegionId },
}

#[derive(Resource, Debug, Clone, Default, Serialize, Deserialize)]
pub struct EventLog {
    pub events: Vec<SimEvent>,
}

impl EventLog {
    pub fn push(&mut self, event: SimEvent) {
        self.events.push(event);
    }

    pub fn recent(&self, count: usize) -> &[SimEvent] {
        let start = self.events.len().saturating_sub(count);
        &self.events[start..]
    }

    pub fn events_at_tick(&self, tick: u64) -> Vec<&SimEvent> {
        self.events.iter().filter(|e| e.tick == tick).collect()
    }
}
