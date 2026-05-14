use bevy_ecs::prelude::*;
use sim_ecs::components::*;
use sim_ecs::markers::*;

/// Collects taxes from companies and updates government revenue.
pub fn tax_collection_system(
    mut countries: Query<
        (&Country, &mut CountryBudget, &CountryPolitics),
        With<CountryMarker>,
    >,
    mut companies: Query<(&Company, &mut CompanyFinance), With<CompanyMarker>>,
) {
    let mut country_tax_income: std::collections::HashMap<sim_core::CountryId, f64> =
        std::collections::HashMap::new();

    let country_data: Vec<(sim_core::CountryId, f64, f64)> = countries
        .iter()
        .map(|(c, _b, p)| (c.id, p.state_capacity, p.corruption))
        .collect();

    for (company, mut finance) in companies.iter_mut() {
        if company.lifecycle != sim_core::Lifecycle::Active {
            continue;
        }

        let (state_capacity, corruption) = country_data
            .iter()
            .find(|(id, _, _)| *id == company.country_id)
            .map(|(_, sc, cor)| (*sc, *cor))
            .unwrap_or((0.5, 0.2));

        let tax_rate = 0.15;
        let compliance = state_capacity * (1.0 - corruption * 0.5);
        let taxable = finance.profit.0.max(0.0);
        let collected = taxable * tax_rate * compliance;

        if collected > 0.0 {
            finance.cash = finance.cash - sim_core::Money(collected);
            *country_tax_income.entry(company.country_id).or_insert(0.0) += collected;
        }
    }

    for (_country, mut budget, _politics) in countries.iter_mut() {
        if let Some(income) = country_tax_income.get(&_country.id) {
            budget.tax_income = sim_core::Money(*income);
        }
    }
}
