use bevy_ecs::prelude::*;
use sim_ecs::components::*;
use sim_ecs::markers::*;
use shared_dto::*;

pub fn build_world_view(world: &mut World) -> WorldView {
    let tick_val = world.resource::<sim_core::TickCounter>().current_tick;

    let analytics_snapshot = {
        let analytics = world.resource::<sim_analytics::AnalyticsData>();
        AnalyticsView {
            gdp_history: analytics.tick_history.iter().map(|s| s.total_gdp).collect(),
            inflation_history: analytics.tick_history.iter().map(|s| s.avg_inflation).collect(),
            unemployment_history: analytics.tick_history.iter().map(|s| s.avg_unemployment).collect(),
            trade_history: analytics.tick_history.iter().map(|s| s.total_trade_volume).collect(),
            stability_history: analytics.tick_history.iter().map(|s| s.avg_stability).collect(),
        }
    };

    let event_views: Vec<EventView> = {
        let events = world.resource::<sim_events::EventLog>();
        events
            .recent(20)
            .iter()
            .map(|e| EventView {
                tick: e.tick,
                event_type: format!("{:?}", e.event_type),
                description: e.description.clone(),
            })
            .collect()
    };

    let product_names: std::collections::HashMap<u32, String> = {
        let registry = world.resource::<sim_core::registry::ProductRegistry>();
        registry.products.iter().map(|(id, def)| (id.0, def.name.clone())).collect()
    };

    let mut countries = Vec::new();
    let mut country_query = world.query_filtered::<(
        &Country,
        &CountryEconomy,
        &CountryBudget,
        &CountryPolitics,
        &CountryMilitary,
    ), With<CountryMarker>>();

    let country_data: Vec<_> = country_query
        .iter(world)
        .map(|(c, e, b, p, m)| {
            (
                c.id,
                c.name.clone(),
                e.gdp,
                e.unemployment,
                e.inflation,
                p.stability,
                p.legitimacy,
                b.revenue.0 - b.expenses.0,
                b.debt.0,
                m.army_size,
                format!("{:?}", c.government_type),
            )
        })
        .collect();

    for (
        country_id,
        name,
        gdp,
        unemployment,
        inflation,
        stability,
        legitimacy,
        budget_balance,
        debt,
        army_size,
        gov_type,
    ) in &country_data
    {
        let mut regions = Vec::new();

        let region_data: Vec<_> = {
            let mut rq = world.query_filtered::<(&Region, &RegionResources), With<RegionMarker>>();
            rq.iter(world)
                .filter(|(r, _)| r.country_id == *country_id)
                .map(|(r, res)| {
                    (
                        r.id,
                        r.name.clone(),
                        r.position.x,
                        r.position.y,
                        res.infrastructure_level,
                        res.urbanization,
                    )
                })
                .collect()
        };

        for (region_id, rname, rx, ry, infra, urban) in &region_data {
            let region_companies: Vec<CompanyView> = {
                let mut cq = world.query_filtered::<(&Company, &CompanyFinance, &CompanyProduction), With<CompanyMarker>>();
                cq.iter(world)
                    .filter(|(c, _, _)| c.region_id == *region_id)
                    .map(|(c, f, p)| CompanyView {
                        name: c.name.clone(),
                        company_type: format!("{:?}", c.company_type),
                        cash: f.cash.0,
                        profit: f.profit.0,
                        employees: p.employees,
                        lifecycle: format!("{:?}", c.lifecycle),
                    })
                    .collect()
            };

            let region_cities: Vec<CityView> = {
                let mut cq = world.query_filtered::<(&City, &CityStats), With<CityMarker>>();
                cq.iter(world)
                    .filter(|(c, _)| c.region_id == *region_id)
                    .map(|(c, s)| CityView {
                        id: c.id.0,
                        name: c.name.clone(),
                        x: c.position.x,
                        y: c.position.y,
                        population: s.population,
                        is_capital: c.is_capital,
                        is_port: c.is_port,
                    })
                    .collect()
            };

            let pop: u64 = {
                let mut pq = world.query_filtered::<&PopulationCohort, With<PopulationMarker>>();
                pq.iter(world)
                    .filter(|c| c.region_id == *region_id)
                    .map(|c| c.count)
                    .sum()
            };

            regions.push(RegionView {
                id: region_id.0,
                name: rname.clone(),
                x: *rx,
                y: *ry,
                population: pop,
                infrastructure: *infra,
                urbanization: *urban,
                companies: region_companies,
                cities: region_cities,
            });
        }

        let parties: Vec<PartyView> = {
            let mut pq = world.query_filtered::<&PoliticalParty, With<PartyMarker>>();
            pq.iter(world)
                .filter(|p| p.country_id == *country_id)
                .map(|p| PartyView {
                    name: p.name.clone(),
                    ideology: p.ideology,
                    support: p.support,
                })
                .collect()
        };

        let total_pop: u64 = regions.iter().map(|r| r.population).sum();

        countries.push(CountryView {
            id: country_id.0,
            name: name.clone(),
            gdp: *gdp,
            population: total_pop,
            unemployment: *unemployment,
            inflation: *inflation,
            stability: *stability,
            legitimacy: *legitimacy,
            budget_balance: *budget_balance,
            debt: *debt,
            army_size: *army_size,
            government_type: gov_type.clone(),
            regions,
            parties,
        });
    }

    let markets: Vec<MarketView> = {
        let mut mq = world.query_filtered::<&Market, With<MarketMarker>>();
        mq.iter(world)
            .map(|m| {
                let product_name = product_names
                    .get(&m.product_id.0)
                    .cloned()
                    .unwrap_or_else(|| format!("Product {}", m.product_id.0));
                MarketView {
                    product_name,
                    product_id: m.product_id.0,
                    region_id: m.region_id.map(|r| r.0),
                    price: m.current_price,
                    price_change: if m.previous_price > 0.0 {
                        (m.current_price - m.previous_price) / m.previous_price
                    } else {
                        0.0
                    },
                    supply: m.supply,
                    demand: m.demand,
                    shortage: m.shortage,
                }
            })
            .collect()
    };

    let player_view: Option<PlayerView> = {
        let mut pq = world.query_filtered::<&PlayerAgent, With<PlayerMarker>>();
        pq.iter(world).next().map(|p| PlayerView {
            name: p.name.clone(),
            role: format!("{:?}", p.role),
            cash: p.cash.0,
            total_assets: p.total_assets.0,
            total_debt: p.total_debt.0,
            reputation: p.reputation,
            political_influence: p.political_influence,
            companies: Vec::new(),
        })
    };

    WorldView {
        tick: tick_val,
        countries,
        markets,
        events: event_views,
        analytics: analytics_snapshot,
        player: player_view,
    }
}
