use bevy_ecs::prelude::*;
use sim_ecs::components::*;
use sim_ecs::markers::*;

/// Bank lending system: processes loan intents and manages bank reserves.
pub fn banking_system(
    mut companies: Query<(&Company, &mut CompanyFinance), With<CompanyMarker>>,
) {
    for (company, mut finance) in companies.iter_mut() {
        if company.lifecycle != sim_core::Lifecycle::Active {
            continue;
        }

        // Debt service: pay interest on outstanding debt
        if finance.debt.0 > 0.0 {
            let interest_payment = finance.debt.0 * 0.001; // 0.1% per tick (~5% annual)
            finance.cash = finance.cash - sim_core::Money(interest_payment);
            finance.costs = finance.costs + sim_core::Money(interest_payment);
        }
    }
}

/// Contract execution system: fulfills active contracts.
pub fn contract_execution_system(
    mut contracts: Query<&mut Contract, With<ContractMarker>>,
) {
    for mut contract in contracts.iter_mut() {
        if contract.status != sim_core::ContractStatus::Active {
            continue;
        }

        if contract.remaining_ticks > 0 {
            contract.remaining_ticks -= 1;
        }

        if contract.remaining_ticks == 0 {
            contract.status = sim_core::ContractStatus::Fulfilled;
        }
    }
}

/// Player portfolio management system.
pub fn player_finance_system(
    mut players: Query<&mut PlayerAgent, With<PlayerMarker>>,
    companies: Query<(&Company, &CompanyFinance), With<CompanyMarker>>,
) {
    for mut player in players.iter_mut() {
        let mut total_assets = player.cash.0;

        for (company, finance) in companies.iter() {
            if company.owner == Some(player.id) {
                total_assets += finance.market_value.0;
            }
        }

        player.total_assets = sim_core::Money(total_assets);
    }
}
