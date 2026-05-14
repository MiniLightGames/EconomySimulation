use bevy_ecs::prelude::*;
use sim_core::config::SimulationConfig;
use sim_ecs::components::*;
use sim_ecs::markers::*;

/// Checks company financial health and triggers bankruptcy.
pub fn bankruptcy_system(
    mut companies: Query<
        (&mut Company, &mut CompanyFinance),
        With<CompanyMarker>,
    >,
    config: Res<SimulationConfig>,
) {
    for (mut company, mut finance) in companies.iter_mut() {
        if company.lifecycle != sim_core::Lifecycle::Active {
            continue;
        }

        let cash_flow = finance.revenue.0 - finance.costs.0 - finance.debt.0 * 0.05;
        finance.profit = sim_core::Money(cash_flow);
        finance.cash = finance.cash + sim_core::Money(cash_flow);

        if finance.cash.0 < 0.0 {
            finance.ticks_in_negative += 1;
            finance.bankruptcy_risk =
                (finance.ticks_in_negative as f64 / config.bankruptcy_threshold_ticks as f64)
                    .min(1.0);

            if finance.ticks_in_negative >= config.bankruptcy_threshold_ticks {
                company.lifecycle = sim_core::Lifecycle::Bankrupt;
                log::info!("Company {} went bankrupt", company.name);
            }
        } else {
            finance.ticks_in_negative = 0;
            finance.bankruptcy_risk *= 0.9;
        }

        finance.revenue = sim_core::Money(0.0);
        finance.costs = sim_core::Money(0.0);
    }
}
