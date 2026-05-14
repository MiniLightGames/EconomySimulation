use bevy_ecs::prelude::*;
use sim_core::*;
use sim_core::registry::*;
use sim_ecs::components::*;
use sim_ecs::markers::*;

pub fn setup_base_game(world: &mut World) {
    setup_products(world);
    setup_recipes(world);
    setup_world(world);
}

fn setup_products(world: &mut World) {
    let mut registry = world.resource_mut::<ProductRegistry>();

    let products = vec![
        ProductDefinition {
            id: ProductId(1),
            name: "Wheat".into(),
            category: ProductCategory::Food,
            base_price: 5.0,
            base_need: Some(NeedType::Food),
            substitutes: vec![(ProductId(2), 0.8)],
            storage_cost_per_unit: 0.1,
            spoilage_rate: 0.02,
            transport_type: TransportType::Road,
            strategic_importance: 0.8,
            military_use: false,
        },
        ProductDefinition {
            id: ProductId(2),
            name: "Rice".into(),
            category: ProductCategory::Food,
            base_price: 6.0,
            base_need: Some(NeedType::Food),
            substitutes: vec![(ProductId(1), 0.8)],
            storage_cost_per_unit: 0.1,
            spoilage_rate: 0.01,
            transport_type: TransportType::Road,
            strategic_importance: 0.7,
            military_use: false,
        },
        ProductDefinition {
            id: ProductId(3),
            name: "Bread".into(),
            category: ProductCategory::Food,
            base_price: 8.0,
            base_need: Some(NeedType::Food),
            substitutes: vec![],
            storage_cost_per_unit: 0.2,
            spoilage_rate: 0.1,
            transport_type: TransportType::Road,
            strategic_importance: 0.9,
            military_use: false,
        },
        ProductDefinition {
            id: ProductId(4),
            name: "Steel".into(),
            category: ProductCategory::IndustrialGood,
            base_price: 50.0,
            base_need: None,
            substitutes: vec![],
            storage_cost_per_unit: 0.5,
            spoilage_rate: 0.0,
            transport_type: TransportType::Rail,
            strategic_importance: 0.9,
            military_use: true,
        },
        ProductDefinition {
            id: ProductId(5),
            name: "Iron Ore".into(),
            category: ProductCategory::RawMaterial,
            base_price: 20.0,
            base_need: None,
            substitutes: vec![],
            storage_cost_per_unit: 0.3,
            spoilage_rate: 0.0,
            transport_type: TransportType::Rail,
            strategic_importance: 0.8,
            military_use: false,
        },
        ProductDefinition {
            id: ProductId(6),
            name: "Oil".into(),
            category: ProductCategory::Energy,
            base_price: 40.0,
            base_need: None,
            substitutes: vec![],
            storage_cost_per_unit: 0.4,
            spoilage_rate: 0.0,
            transport_type: TransportType::Pipeline,
            strategic_importance: 1.0,
            military_use: true,
        },
        ProductDefinition {
            id: ProductId(7),
            name: "Lumber".into(),
            category: ProductCategory::ConstructionMaterial,
            base_price: 15.0,
            base_need: None,
            substitutes: vec![],
            storage_cost_per_unit: 0.3,
            spoilage_rate: 0.0,
            transport_type: TransportType::Road,
            strategic_importance: 0.5,
            military_use: false,
        },
        ProductDefinition {
            id: ProductId(8),
            name: "Medicine".into(),
            category: ProductCategory::Medicine,
            base_price: 30.0,
            base_need: Some(NeedType::Healthcare),
            substitutes: vec![],
            storage_cost_per_unit: 0.5,
            spoilage_rate: 0.05,
            transport_type: TransportType::Road,
            strategic_importance: 0.7,
            military_use: true,
        },
        ProductDefinition {
            id: ProductId(9),
            name: "Weapons".into(),
            category: ProductCategory::Weapons,
            base_price: 100.0,
            base_need: None,
            substitutes: vec![],
            storage_cost_per_unit: 1.0,
            spoilage_rate: 0.0,
            transport_type: TransportType::Rail,
            strategic_importance: 1.0,
            military_use: true,
        },
        ProductDefinition {
            id: ProductId(10),
            name: "Electronics".into(),
            category: ProductCategory::Electronics,
            base_price: 80.0,
            base_need: Some(NeedType::Social),
            substitutes: vec![],
            storage_cost_per_unit: 0.6,
            spoilage_rate: 0.0,
            transport_type: TransportType::Air,
            strategic_importance: 0.6,
            military_use: false,
        },
        ProductDefinition {
            id: ProductId(11),
            name: "Cement".into(),
            category: ProductCategory::ConstructionMaterial,
            base_price: 12.0,
            base_need: None,
            substitutes: vec![],
            storage_cost_per_unit: 0.2,
            spoilage_rate: 0.0,
            transport_type: TransportType::Road,
            strategic_importance: 0.6,
            military_use: false,
        },
        ProductDefinition {
            id: ProductId(12),
            name: "Fuel".into(),
            category: ProductCategory::Energy,
            base_price: 35.0,
            base_need: None,
            substitutes: vec![(ProductId(6), 0.9)],
            storage_cost_per_unit: 0.3,
            spoilage_rate: 0.0,
            transport_type: TransportType::Pipeline,
            strategic_importance: 0.9,
            military_use: true,
        },
    ];

    for p in products {
        registry.register(p);
    }
}

fn setup_recipes(world: &mut World) {
    let mut registry = world.resource_mut::<RecipeRegistry>();

    registry.register(RecipeDefinition {
        id: RecipeId(1),
        name: "Bread Bakery".into(),
        inputs: vec![(ProductId(1), 2.0)],
        outputs: vec![(ProductId(3), 1.0)],
        labor_required: 3.0,
        energy_required: 1.0,
        production_time_ticks: 1,
        facility_type: "Bakery".into(),
    });

    registry.register(RecipeDefinition {
        id: RecipeId(2),
        name: "Steel Mill".into(),
        inputs: vec![(ProductId(5), 3.0), (ProductId(6), 1.0)],
        outputs: vec![(ProductId(4), 1.0)],
        labor_required: 10.0,
        energy_required: 5.0,
        production_time_ticks: 1,
        facility_type: "Steel Mill".into(),
    });

    registry.register(RecipeDefinition {
        id: RecipeId(3),
        name: "Weapons Factory".into(),
        inputs: vec![(ProductId(4), 2.0), (ProductId(10), 1.0)],
        outputs: vec![(ProductId(9), 1.0)],
        labor_required: 15.0,
        energy_required: 3.0,
        production_time_ticks: 2,
        facility_type: "Weapons Factory".into(),
    });

    registry.register(RecipeDefinition {
        id: RecipeId(4),
        name: "Oil Refinery".into(),
        inputs: vec![(ProductId(6), 3.0)],
        outputs: vec![(ProductId(12), 2.0)],
        labor_required: 8.0,
        energy_required: 2.0,
        production_time_ticks: 1,
        facility_type: "Refinery".into(),
    });

    registry.register(RecipeDefinition {
        id: RecipeId(5),
        name: "Wheat Farm".into(),
        inputs: vec![],
        outputs: vec![(ProductId(1), 5.0)],
        labor_required: 5.0,
        energy_required: 0.5,
        production_time_ticks: 1,
        facility_type: "Farm".into(),
    });
}

fn setup_world(world: &mut World) {
    // Country: Northland
    let country_a = CountryId(1);
    world.spawn((
        Country {
            id: country_a,
            name: "Northland".into(),
            government_type: GovernmentType::Democracy,
            capital_city: Some(CityId(1)),
            currency_name: "Crown".into(),
        },
        CountryEconomy::default(),
        CountryBudget::default(),
        CountryPolitics::default(),
        CountryMilitary::default(),
        CountryAiProfile {
            economic_ideology: 0.6,
            military_aggression: 0.2,
            trade_openness: 0.7,
            welfare_priority: 0.6,
            corruption_tolerance: 0.2,
            reform_willingness: 0.6,
            risk_tolerance: 0.3,
        },
        CountryMarker,
    ));

    // Country: Southland
    let country_b = CountryId(2);
    world.spawn((
        Country {
            id: country_b,
            name: "Southland".into(),
            government_type: GovernmentType::Authoritarian,
            capital_city: Some(CityId(3)),
            currency_name: "Dinar".into(),
        },
        CountryEconomy {
            gdp: 800_000.0,
            unemployment: 0.08,
            inflation: 0.05,
            ..Default::default()
        },
        CountryBudget::default(),
        CountryPolitics {
            legitimacy: 0.5,
            stability: 0.6,
            corruption: 0.4,
            state_capacity: 0.5,
            trust: 0.3,
            repression: 0.4,
            propaganda_effectiveness: 0.5,
        },
        CountryMilitary {
            army_size: 25_000,
            equipment_score: 0.6,
            readiness: 0.7,
            morale: 0.6,
            technology: 0.4,
            mobilization_capacity: 0.4,
            supply_ratio: 0.9,
        },
        CountryAiProfile {
            economic_ideology: 0.3,
            military_aggression: 0.6,
            trade_openness: 0.4,
            welfare_priority: 0.3,
            corruption_tolerance: 0.5,
            reform_willingness: 0.3,
            risk_tolerance: 0.6,
        },
        CountryMarker,
    ));

    // Country: Eastland
    let country_c = CountryId(3);
    world.spawn((
        Country {
            id: country_c,
            name: "Eastland".into(),
            government_type: GovernmentType::Democracy,
            capital_city: Some(CityId(5)),
            currency_name: "Mark".into(),
        },
        CountryEconomy {
            gdp: 1_200_000.0,
            unemployment: 0.04,
            inflation: 0.02,
            ..Default::default()
        },
        CountryBudget::default(),
        CountryPolitics {
            legitimacy: 0.8,
            stability: 0.8,
            corruption: 0.15,
            state_capacity: 0.7,
            trust: 0.7,
            repression: 0.05,
            propaganda_effectiveness: 0.2,
        },
        CountryMilitary::default(),
        CountryAiProfile::default(),
        CountryMarker,
    ));

    // Regions
    let regions = vec![
        (RegionId(1), "Northern Plains", country_a, 100.0, 200.0, TerrainType::Plains),
        (RegionId(2), "Northern Coast", country_a, 50.0, 150.0, TerrainType::Coastal),
        (RegionId(3), "Southern Desert", country_b, 200.0, 400.0, TerrainType::Desert),
        (RegionId(4), "Southern Mountains", country_b, 250.0, 350.0, TerrainType::Mountains),
        (RegionId(5), "Eastern Forest", country_c, 350.0, 200.0, TerrainType::Forest),
        (RegionId(6), "Eastern Valley", country_c, 400.0, 250.0, TerrainType::Plains),
    ];

    for (id, name, country_id, x, y, terrain) in &regions {
        world.spawn((
            Region {
                id: *id,
                name: name.to_string(),
                country_id: *country_id,
                position: Position { x: *x, y: *y },
                area: 10000.0,
                terrain: *terrain,
                climate: ClimateType::Temperate,
            },
            RegionResources::default(),
            RegionMarker,
        ));
    }

    // Cities
    let cities = vec![
        (CityId(1), "Nordheim", RegionId(1), country_a, 120.0, 210.0, true, false, 250_000),
        (CityId(2), "Port Norra", RegionId(2), country_a, 60.0, 140.0, false, true, 150_000),
        (CityId(3), "Al-Sahra", RegionId(3), country_b, 210.0, 410.0, true, false, 300_000),
        (CityId(4), "Jabaliya", RegionId(4), country_b, 260.0, 340.0, false, false, 100_000),
        (CityId(5), "Waldstadt", RegionId(5), country_c, 360.0, 190.0, true, false, 400_000),
        (CityId(6), "Talburg", RegionId(6), country_c, 410.0, 260.0, false, true, 200_000),
    ];

    for (id, name, region_id, country_id, x, y, is_capital, is_port, pop) in &cities {
        world.spawn((
            City {
                id: *id,
                name: name.to_string(),
                region_id: *region_id,
                country_id: *country_id,
                position: Position { x: *x, y: *y },
                is_capital: *is_capital,
                is_port: *is_port,
            },
            CityStats {
                population: *pop as u64,
                ..Default::default()
            },
            CityMarker,
        ));
    }

    // Population cohorts
    for (id, _name, country_id, _x, _y, _terrain) in &regions {
        world.spawn((
            PopulationCohort {
                region_id: *id,
                city_id: None,
                count: 100_000,
                income_level: 500.0,
                wealth: 5000.0,
                profession: Profession::Worker,
                education: 0.5,
                culture_id: country_id.0,
                religion_id: 1,
                employment: 0.85,
                migration_pressure: 0.0,
            },
            PopulationNeeds::default(),
            PopulationMood::default(),
            PopulationMarker,
        ));

        world.spawn((
            PopulationCohort {
                region_id: *id,
                city_id: None,
                count: 50_000,
                income_level: 200.0,
                wealth: 1000.0,
                profession: Profession::Farmer,
                education: 0.3,
                culture_id: country_id.0,
                religion_id: 1,
                employment: 0.9,
                migration_pressure: 0.0,
            },
            PopulationNeeds::default(),
            PopulationMood::default(),
            PopulationMarker,
        ));
    }

    // Markets
    let product_ids = [
        ProductId(1), ProductId(2), ProductId(3), ProductId(4),
        ProductId(5), ProductId(6), ProductId(7), ProductId(8),
    ];

    for (id, _name, _country_id, _x, _y, _terrain) in &regions {
        for pid in &product_ids {
            world.spawn((
                Market {
                    product_id: *pid,
                    scope: MarketScope::Regional,
                    region_id: Some(*id),
                    country_id: Some(*_country_id),
                    current_price: 10.0,
                    previous_price: 10.0,
                    supply: 500.0,
                    demand: 400.0,
                    ..Default::default()
                },
                MarketMarker,
            ));
        }
    }

    // Companies
    for (region_id, _name, country_id, _x, _y, _terrain) in &regions {
        world.spawn((
            Company {
                owner: None,
                name: format!("Farm ({})", _name),
                company_type: CompanyType::SmallBusiness,
                country_id: *country_id,
                region_id: *region_id,
                sector: ProductCategory::Food,
                lifecycle: Lifecycle::Active,
            },
            CompanyFinance {
                cash: Money(20_000.0),
                ..Default::default()
            },
            CompanyProduction {
                recipe_id: RecipeId(5),
                capacity: 200.0,
                current_output: 100.0,
                efficiency: 0.9,
                employees: 20,
                wage_per_worker: Money(80.0),
            },
            Inventory {
                items: [(ProductId(1), 100.0)].into_iter().collect(),
            },
            CompanyMarker,
        ));

        world.spawn((
            Company {
                owner: None,
                name: format!("Bakery ({})", _name),
                company_type: CompanyType::SmallBusiness,
                country_id: *country_id,
                region_id: *region_id,
                sector: ProductCategory::Food,
                lifecycle: Lifecycle::Active,
            },
            CompanyFinance {
                cash: Money(15_000.0),
                ..Default::default()
            },
            CompanyProduction {
                recipe_id: RecipeId(1),
                capacity: 100.0,
                current_output: 50.0,
                efficiency: 0.85,
                employees: 10,
                wage_per_worker: Money(100.0),
            },
            Inventory {
                items: [(ProductId(1), 200.0), (ProductId(3), 50.0)].into_iter().collect(),
            },
            CompanyMarker,
        ));
    }

    // Political parties
    for country_id in [country_a, country_b, country_c] {
        world.spawn((
            PoliticalParty {
                id: PartyId(country_id.0 * 10 + 1),
                name: format!("Progressive Party ({})", country_id.0),
                country_id,
                ideology: 0.7,
                support: 0.35,
                funding: Money(50_000.0),
                organization: 0.6,
                corruption_level: 0.1,
                media_power: 0.5,
            },
            PartyMarker,
        ));

        world.spawn((
            PoliticalParty {
                id: PartyId(country_id.0 * 10 + 2),
                name: format!("Conservative Party ({})", country_id.0),
                country_id,
                ideology: 0.3,
                support: 0.4,
                funding: Money(70_000.0),
                organization: 0.7,
                corruption_level: 0.2,
                media_power: 0.6,
            },
            PartyMarker,
        ));
    }

    // Diplomatic relations
    world.spawn(DiplomaticRelation {
        country_a,
        country_b,
        trust: 0.3,
        hostility: 0.3,
        trade_dependency: 0.2,
        ideology_distance: 0.4,
        border_tension: 0.3,
        status: DiplomaticStatus::Neutral,
        ..Default::default()
    });

    world.spawn(DiplomaticRelation {
        country_a,
        country_b: country_c,
        trust: 0.7,
        hostility: 0.05,
        trade_dependency: 0.5,
        ideology_distance: 0.1,
        status: DiplomaticStatus::Friendly,
        ..Default::default()
    });

    world.spawn(DiplomaticRelation {
        country_a: country_b,
        country_b: country_c,
        trust: 0.2,
        hostility: 0.4,
        trade_dependency: 0.1,
        ideology_distance: 0.5,
        border_tension: 0.4,
        status: DiplomaticStatus::Hostile,
        ..Default::default()
    });

    // Player agent
    world.spawn((
        PlayerAgent {
            id: PlayerId(1),
            name: "Player 1".into(),
            role: PlayerRole::Entrepreneur,
            country_id: country_a,
            cash: Money(100_000.0),
            total_assets: Money(100_000.0),
            total_debt: Money(0.0),
            reputation: 0.5,
            political_influence: 0.1,
        },
        PlayerMarker,
    ));
}
