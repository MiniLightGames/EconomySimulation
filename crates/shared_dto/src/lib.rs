use serde::{Deserialize, Serialize};

/// View model sent from WASM to frontend.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldView {
    pub tick: u64,
    pub countries: Vec<CountryView>,
    pub markets: Vec<MarketView>,
    pub events: Vec<EventView>,
    pub analytics: AnalyticsView,
    pub player: Option<PlayerView>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CountryView {
    pub id: u32,
    pub name: String,
    pub gdp: f64,
    pub population: u64,
    pub unemployment: f64,
    pub inflation: f64,
    pub stability: f64,
    pub legitimacy: f64,
    pub budget_balance: f64,
    pub debt: f64,
    pub army_size: u64,
    pub government_type: String,
    pub regions: Vec<RegionView>,
    pub parties: Vec<PartyView>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegionView {
    pub id: u32,
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub population: u64,
    pub infrastructure: f64,
    pub urbanization: f64,
    pub companies: Vec<CompanyView>,
    pub cities: Vec<CityView>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CityView {
    pub id: u32,
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub population: u64,
    pub is_capital: bool,
    pub is_port: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompanyView {
    pub name: String,
    pub company_type: String,
    pub cash: f64,
    pub profit: f64,
    pub employees: u32,
    pub lifecycle: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketView {
    pub product_name: String,
    pub product_id: u32,
    pub region_id: Option<u32>,
    pub price: f64,
    pub price_change: f64,
    pub supply: f64,
    pub demand: f64,
    pub shortage: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PartyView {
    pub name: String,
    pub ideology: f64,
    pub support: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventView {
    pub tick: u64,
    pub event_type: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalyticsView {
    pub gdp_history: Vec<f64>,
    pub inflation_history: Vec<f64>,
    pub unemployment_history: Vec<f64>,
    pub trade_history: Vec<f64>,
    pub stability_history: Vec<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerView {
    pub name: String,
    pub role: String,
    pub cash: f64,
    pub total_assets: f64,
    pub total_debt: f64,
    pub reputation: f64,
    pub political_influence: f64,
    pub companies: Vec<CompanyView>,
}
