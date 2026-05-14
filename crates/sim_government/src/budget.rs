use bevy_ecs::prelude::*;
use sim_ecs::components::*;
use sim_ecs::markers::*;

/// Calculates government budget: revenues, expenses, deficit, debt service.
pub fn budget_system(
    mut countries: Query<
        (&Country, &mut CountryBudget, &CountryPolitics, &CountryMilitary),
        With<CountryMarker>,
    >,
) {
    for (_country, mut budget, politics, military) in countries.iter_mut() {
        // Calculate total revenue
        budget.revenue = sim_core::Money(
            budget.tax_income.0 + budget.tariff_income.0 + budget.state_company_income.0,
        );

        // Calculate total expenses
        budget.expenses = sim_core::Money(
            budget.healthcare_spending.0
                + budget.education_spending.0
                + budget.military_spending.0
                + budget.infrastructure_spending.0
                + budget.welfare_spending.0
                + budget.debt_service.0
                + budget.bureaucracy_spending.0
                + budget.subsidy_spending.0,
        );

        // Calculate deficit
        let balance = budget.revenue.0 - budget.expenses.0;
        budget.deficit = sim_core::Money((-balance).max(0.0));

        if balance < 0.0 {
            // Increase debt
            budget.debt = budget.debt + sim_core::Money(-balance);
        } else {
            // Build reserves
            budget.reserves = budget.reserves + sim_core::Money(balance);
        }

        // Debt service: 5% of outstanding debt per tick
        budget.debt_service = sim_core::Money(budget.debt.0 * 0.001);

        // Military spending scales with army size
        budget.military_spending =
            sim_core::Money(military.army_size as f64 * 2.0 * military.readiness);

        // Bureaucracy scales with state capacity and corruption
        budget.bureaucracy_spending =
            sim_core::Money(10_000.0 * politics.state_capacity * (1.0 + politics.corruption));
    }
}
