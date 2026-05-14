export interface WorldView {
  tick: number;
  countries: CountryView[];
  markets: MarketView[];
  events: EventView[];
  analytics: AnalyticsView;
  player: PlayerView | null;
}

export interface CountryView {
  id: number;
  name: string;
  gdp: number;
  population: number;
  unemployment: number;
  inflation: number;
  stability: number;
  legitimacy: number;
  budget_balance: number;
  debt: number;
  army_size: number;
  government_type: string;
  regions: RegionView[];
  parties: PartyView[];
}

export interface RegionView {
  id: number;
  name: string;
  x: number;
  y: number;
  population: number;
  infrastructure: number;
  urbanization: number;
  companies: CompanyView[];
  cities: CityView[];
}

export interface CityView {
  id: number;
  name: string;
  x: number;
  y: number;
  population: number;
  is_capital: boolean;
  is_port: boolean;
}

export interface CompanyView {
  name: string;
  company_type: string;
  cash: number;
  profit: number;
  employees: number;
  lifecycle: string;
}

export interface MarketView {
  product_name: string;
  product_id: number;
  region_id: number | null;
  price: number;
  price_change: number;
  supply: number;
  demand: number;
  shortage: number;
}

export interface PartyView {
  name: string;
  ideology: number;
  support: number;
}

export interface EventView {
  tick: number;
  event_type: string;
  description: string;
}

export interface AnalyticsView {
  gdp_history: number[];
  inflation_history: number[];
  unemployment_history: number[];
  trade_history: number[];
  stability_history: number[];
}

export interface PlayerView {
  name: string;
  role: string;
  cash: number;
  total_assets: number;
  total_debt: number;
  reputation: number;
  political_influence: number;
  companies: CompanyView[];
}

export type MapMode = 'political' | 'economic' | 'trade' | 'logistics' | 'military' | 'build' | 'player';
