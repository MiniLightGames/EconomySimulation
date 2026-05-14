use bevy_ecs::prelude::*;
use sim_ecs::components::*;
use sim_ecs::markers::*;

/// Resolves combat between warring nations.
pub fn combat_system(
    mut wars: Query<&mut War, With<WarMarker>>,
    countries: Query<(&Country, &CountryMilitary), With<CountryMarker>>,
) {
    for mut war in wars.iter_mut() {
        if war.status != sim_core::WarStatus::Active {
            continue;
        }

        let attacker_power = countries
            .iter()
            .find(|(c, _)| c.id == war.attacker)
            .map(|(_, m)| calculate_combat_power(m))
            .unwrap_or(0.0);

        let defender_power = countries
            .iter()
            .find(|(c, _)| c.id == war.defender)
            .map(|(_, m)| calculate_combat_power(m))
            .unwrap_or(0.0);

        let total_power = attacker_power + defender_power;
        if total_power <= 0.0 {
            continue;
        }

        let attacker_losses =
            (defender_power / total_power * 0.02 * war.attacker_war_exhaustion.max(0.1)) as u64;
        let defender_losses =
            (attacker_power / total_power * 0.02 * war.defender_war_exhaustion.max(0.1)) as u64;

        war.total_casualties_attacker += attacker_losses;
        war.total_casualties_defender += defender_losses;

        war.attacker_war_exhaustion += 0.01;
        war.defender_war_exhaustion += 0.01;

        if war.attacker_war_exhaustion > 0.9 || war.defender_war_exhaustion > 0.9 {
            war.status = sim_core::WarStatus::Ceasefire;
            log::info!("War ceasefire due to exhaustion");
        }
    }
}

fn calculate_combat_power(military: &CountryMilitary) -> f64 {
    military.army_size as f64
        * military.equipment_score
        * military.readiness
        * military.morale
        * military.supply_ratio
        * military.technology
}
