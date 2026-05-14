use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use sim_core::*;

// ── Country ──

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct Country {
    pub id: CountryId,
    pub name: String,
    pub government_type: GovernmentType,
    pub capital_city: Option<CityId>,
    pub currency_name: String,
}

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct CountryEconomy {
    pub gdp: f64,
    pub gdp_growth: f64,
    pub inflation: f64,
    pub unemployment: f64,
    pub money_supply: f64,
    pub velocity_of_money: f64,
    pub interest_rate: f64,
    pub credit_rating: f64,
}

impl Default for CountryEconomy {
    fn default() -> Self {
        Self {
            gdp: 1_000_000.0,
            gdp_growth: 0.02,
            inflation: 0.03,
            unemployment: 0.05,
            money_supply: 500_000.0,
            velocity_of_money: 2.0,
            interest_rate: 0.05,
            credit_rating: 0.7,
        }
    }
}

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct CountryBudget {
    pub revenue: Money,
    pub expenses: Money,
    pub debt: Money,
    pub reserves: Money,
    pub deficit: Money,
    pub tax_income: Money,
    pub tariff_income: Money,
    pub state_company_income: Money,
    pub healthcare_spending: Money,
    pub education_spending: Money,
    pub military_spending: Money,
    pub infrastructure_spending: Money,
    pub welfare_spending: Money,
    pub debt_service: Money,
    pub bureaucracy_spending: Money,
    pub subsidy_spending: Money,
}

impl Default for CountryBudget {
    fn default() -> Self {
        Self {
            revenue: Money(100_000.0),
            expenses: Money(95_000.0),
            debt: Money(200_000.0),
            reserves: Money(50_000.0),
            deficit: Money(0.0),
            tax_income: Money(70_000.0),
            tariff_income: Money(10_000.0),
            state_company_income: Money(20_000.0),
            healthcare_spending: Money(15_000.0),
            education_spending: Money(10_000.0),
            military_spending: Money(20_000.0),
            infrastructure_spending: Money(15_000.0),
            welfare_spending: Money(10_000.0),
            debt_service: Money(10_000.0),
            bureaucracy_spending: Money(10_000.0),
            subsidy_spending: Money(5_000.0),
        }
    }
}

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct CountryPolitics {
    pub legitimacy: f64,
    pub stability: f64,
    pub corruption: f64,
    pub state_capacity: f64,
    pub trust: f64,
    pub repression: f64,
    pub propaganda_effectiveness: f64,
}

impl Default for CountryPolitics {
    fn default() -> Self {
        Self {
            legitimacy: 0.7,
            stability: 0.7,
            corruption: 0.2,
            state_capacity: 0.6,
            trust: 0.5,
            repression: 0.1,
            propaganda_effectiveness: 0.3,
        }
    }
}

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct CountryMilitary {
    pub army_size: u64,
    pub equipment_score: f64,
    pub readiness: f64,
    pub morale: f64,
    pub technology: f64,
    pub mobilization_capacity: f64,
    pub supply_ratio: f64,
}

impl Default for CountryMilitary {
    fn default() -> Self {
        Self {
            army_size: 10_000,
            equipment_score: 0.5,
            readiness: 0.6,
            morale: 0.7,
            technology: 0.5,
            mobilization_capacity: 0.3,
            supply_ratio: 1.0,
        }
    }
}

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct CountryAiProfile {
    pub economic_ideology: f64,
    pub military_aggression: f64,
    pub trade_openness: f64,
    pub welfare_priority: f64,
    pub corruption_tolerance: f64,
    pub reform_willingness: f64,
    pub risk_tolerance: f64,
}

impl Default for CountryAiProfile {
    fn default() -> Self {
        Self {
            economic_ideology: 0.5,
            military_aggression: 0.3,
            trade_openness: 0.6,
            welfare_priority: 0.5,
            corruption_tolerance: 0.3,
            reform_willingness: 0.5,
            risk_tolerance: 0.4,
        }
    }
}

// ── Region ──

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct Region {
    pub id: RegionId,
    pub name: String,
    pub country_id: CountryId,
    pub position: Position,
    pub area: f64,
    pub terrain: TerrainType,
    pub climate: ClimateType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TerrainType {
    Plains,
    Mountains,
    Forest,
    Desert,
    Coastal,
    Island,
    Tundra,
    Jungle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ClimateType {
    Temperate,
    Tropical,
    Arid,
    Continental,
    Polar,
    Mediterranean,
}

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct RegionResources {
    pub natural_resources: HashMap<ProductId, f64>,
    pub arable_land: f64,
    pub infrastructure_level: f64,
    pub urbanization: f64,
}

impl Default for RegionResources {
    fn default() -> Self {
        Self {
            natural_resources: HashMap::new(),
            arable_land: 0.5,
            infrastructure_level: 0.5,
            urbanization: 0.3,
        }
    }
}

// ── City ──

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct City {
    pub id: CityId,
    pub name: String,
    pub region_id: RegionId,
    pub country_id: CountryId,
    pub position: Position,
    pub is_capital: bool,
    pub is_port: bool,
}

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct CityStats {
    pub population: u64,
    pub housing_capacity: u64,
    pub infrastructure_quality: f64,
    pub crime_rate: f64,
    pub healthcare_quality: f64,
    pub education_quality: f64,
}

impl Default for CityStats {
    fn default() -> Self {
        Self {
            population: 100_000,
            housing_capacity: 120_000,
            infrastructure_quality: 0.5,
            crime_rate: 0.1,
            healthcare_quality: 0.5,
            education_quality: 0.5,
        }
    }
}

// ── Population ──

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct PopulationCohort {
    pub region_id: RegionId,
    pub city_id: Option<CityId>,
    pub count: u64,
    pub income_level: f64,
    pub wealth: f64,
    pub profession: Profession,
    pub education: f64,
    pub culture_id: u32,
    pub religion_id: u32,
    pub employment: f64,
    pub migration_pressure: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Profession {
    Farmer,
    Worker,
    Skilled,
    Professional,
    Manager,
    Military,
    Government,
    Unemployed,
}

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct PopulationNeeds {
    pub food: f64,
    pub water: f64,
    pub housing: f64,
    pub healthcare: f64,
    pub safety: f64,
    pub social: f64,
    pub status: f64,
    pub meaning: f64,
}

impl Default for PopulationNeeds {
    fn default() -> Self {
        Self {
            food: 0.5,
            water: 0.3,
            housing: 0.4,
            healthcare: 0.4,
            safety: 0.3,
            social: 0.3,
            status: 0.2,
            meaning: 0.2,
        }
    }
}

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct PopulationMood {
    pub satisfaction: f64,
    pub anger: f64,
    pub fear: f64,
    pub trust_in_state: f64,
    pub political_preference: f64,
}

impl Default for PopulationMood {
    fn default() -> Self {
        Self {
            satisfaction: 0.5,
            anger: 0.2,
            fear: 0.1,
            trust_in_state: 0.5,
            political_preference: 0.0,
        }
    }
}

// ── Company ──

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct Company {
    pub owner: Option<PlayerId>,
    pub name: String,
    pub company_type: CompanyType,
    pub country_id: CountryId,
    pub region_id: RegionId,
    pub sector: ProductCategory,
    pub lifecycle: Lifecycle,
}

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct CompanyFinance {
    pub cash: Money,
    pub debt: Money,
    pub revenue: Money,
    pub costs: Money,
    pub profit: Money,
    pub market_value: Money,
    pub bankruptcy_risk: f64,
    pub ticks_in_negative: u32,
}

impl Default for CompanyFinance {
    fn default() -> Self {
        Self {
            cash: Money(10_000.0),
            debt: Money(0.0),
            revenue: Money(0.0),
            costs: Money(0.0),
            profit: Money(0.0),
            market_value: Money(10_000.0),
            bankruptcy_risk: 0.0,
            ticks_in_negative: 0,
        }
    }
}

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct CompanyProduction {
    pub recipe_id: RecipeId,
    pub capacity: f64,
    pub current_output: f64,
    pub efficiency: f64,
    pub employees: u32,
    pub wage_per_worker: Money,
}

impl Default for CompanyProduction {
    fn default() -> Self {
        Self {
            recipe_id: RecipeId(0),
            capacity: 100.0,
            current_output: 0.0,
            efficiency: 1.0,
            employees: 10,
            wage_per_worker: Money(100.0),
        }
    }
}

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct Inventory {
    pub items: HashMap<ProductId, f64>,
}

impl Default for Inventory {
    fn default() -> Self {
        Self {
            items: HashMap::new(),
        }
    }
}

impl Inventory {
    pub fn add(&mut self, product: ProductId, amount: f64) {
        *self.items.entry(product).or_insert(0.0) += amount;
    }

    pub fn remove(&mut self, product: ProductId, amount: f64) -> f64 {
        let current = self.items.entry(product).or_insert(0.0);
        let taken = amount.min(*current);
        *current -= taken;
        taken
    }

    pub fn get(&self, product: ProductId) -> f64 {
        self.items.get(&product).copied().unwrap_or(0.0)
    }
}

// ── Market ──

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct Market {
    pub product_id: ProductId,
    pub scope: MarketScope,
    pub region_id: Option<RegionId>,
    pub country_id: Option<CountryId>,
    pub current_price: f64,
    pub previous_price: f64,
    pub supply: f64,
    pub demand: f64,
    pub volume_traded: f64,
    pub shortage: f64,
    pub surplus: f64,
    pub black_market_share: f64,
}

impl Default for Market {
    fn default() -> Self {
        Self {
            product_id: ProductId(0),
            scope: MarketScope::Regional,
            region_id: None,
            country_id: None,
            current_price: 10.0,
            previous_price: 10.0,
            supply: 100.0,
            demand: 100.0,
            volume_traded: 0.0,
            shortage: 0.0,
            surplus: 0.0,
            black_market_share: 0.0,
        }
    }
}

// ── Contract ──

#[derive(Component, Debug, Clone)]
pub struct Contract {
    pub id: ContractId,
    pub contract_type: ContractType,
    pub buyer: Entity,
    pub seller: Entity,
    pub product_id: ProductId,
    pub volume_per_tick: f64,
    pub price_per_unit: f64,
    pub duration_ticks: u32,
    pub remaining_ticks: u32,
    pub status: ContractStatus,
    pub fulfillment_score: f64,
    pub penalty_rate: f64,
    pub jurisdiction: CountryId,
}

// ── Logistics ──

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct LogisticsNode {
    pub name: String,
    pub node_type: LogisticsNodeType,
    pub region_id: RegionId,
    pub position: Position,
    pub capacity: f64,
    pub current_load: f64,
}


#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LogisticsNodeType {
    City,
    Port,
    Warehouse,
    Station,
    Airport,
    Factory,
}

#[derive(Component, Debug, Clone)]
pub struct LogisticsEdge {
    pub from: Entity,
    pub to: Entity,
    pub transport_type: TransportType,
    pub capacity: f64,
    pub cost_per_unit: f64,
    pub travel_time_ticks: u32,
    pub risk: f64,
    pub condition: f64,
    pub is_blocked: bool,
    pub war_risk: f64,
    pub current_load: f64,
}

// ── Political Party ──

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct PoliticalParty {
    pub id: PartyId,
    pub name: String,
    pub country_id: CountryId,
    pub ideology: f64,
    pub support: f64,
    pub funding: Money,
    pub organization: f64,
    pub corruption_level: f64,
    pub media_power: f64,
}

// ── Law ──

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct Law {
    pub id: LawId,
    pub name: String,
    pub country_id: CountryId,
    pub is_active: bool,
    pub enforcement_cost: Money,
    pub effectiveness: f64,
    pub modifiers: Vec<LawModifier>,
    pub support_effects: HashMap<String, f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LawModifier {
    pub target: String,
    pub field: String,
    pub operation: ModifierOp,
    pub value: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ModifierOp {
    Add,
    Multiply,
    Set,
    Min,
    Max,
}

// ── Player Agent ──

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct PlayerAgent {
    pub id: PlayerId,
    pub name: String,
    pub role: PlayerRole,
    pub country_id: CountryId,
    pub cash: Money,
    pub total_assets: Money,
    pub total_debt: Money,
    pub reputation: f64,
    pub political_influence: f64,
}

// ── Diplomacy ──

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct DiplomaticRelation {
    pub country_a: CountryId,
    pub country_b: CountryId,
    pub trust: f64,
    pub hostility: f64,
    pub trade_dependency: f64,
    pub ideology_distance: f64,
    pub religious_tension: f64,
    pub border_tension: f64,
    pub historical_grievance: f64,
    pub alliance_value: f64,
    pub sanction_pressure: f64,
    pub war_risk: f64,
    pub status: DiplomaticStatus,
}

impl Default for DiplomaticRelation {
    fn default() -> Self {
        Self {
            country_a: CountryId(0),
            country_b: CountryId(0),
            trust: 0.5,
            hostility: 0.0,
            trade_dependency: 0.0,
            ideology_distance: 0.5,
            religious_tension: 0.0,
            border_tension: 0.0,
            historical_grievance: 0.0,
            alliance_value: 0.0,
            sanction_pressure: 0.0,
            war_risk: 0.0,
            status: DiplomaticStatus::Neutral,
        }
    }
}

// ── War ──

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct War {
    pub attacker: CountryId,
    pub defender: CountryId,
    pub status: WarStatus,
    pub start_tick: u64,
    pub attacker_war_exhaustion: f64,
    pub defender_war_exhaustion: f64,
    pub front_regions: Vec<RegionId>,
    pub total_casualties_attacker: u64,
    pub total_casualties_defender: u64,
}

// ── Build Project ──

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct BuildProject {
    pub name: String,
    pub owner: Option<PlayerId>,
    pub region_id: RegionId,
    pub project_type: String,
    pub progress: f64,
    pub total_cost: Money,
    pub spent: Money,
    pub required_materials: HashMap<ProductId, f64>,
    pub delivered_materials: HashMap<ProductId, f64>,
    pub labor_required: u32,
    pub labor_available: u32,
    pub status: BuildProjectStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BuildProjectStatus {
    Planned,
    Active,
    Paused,
    Completed,
    Cancelled,
}

// ── Interest Group ──

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct InterestGroup {
    pub name: String,
    pub country_id: CountryId,
    pub members: u64,
    pub wealth: f64,
    pub organization: f64,
    pub political_power: f64,
    pub anger: f64,
    pub loyalty: f64,
    pub preferred_ideology: f64,
}

// ── Religion ──

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct Religion {
    pub id: u32,
    pub name: String,
    pub followers_fraction: f64,
    pub institution_strength: f64,
    pub influence: f64,
    pub consumption_modifiers: HashMap<ProductId, f64>,
}
