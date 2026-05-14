use bevy_ecs::prelude::*;
use sim_ecs::components::*;
use sim_ecs::markers::*;

/// Handles military mobilization during wartime.
pub fn mobilization_system(
    wars: Query<&War, With<WarMarker>>,
    mut countries: Query<(&Country, &mut CountryMilitary, &CountryPolitics), With<CountryMarker>>,
    mut cohorts: Query<(&mut PopulationCohort, &PopulationMood), With<PopulationMarker>>,
) {
    let active_wars: Vec<_> = wars
        .iter()
        .filter(|w| w.status == sim_core::WarStatus::Active)
        .collect();

    if active_wars.is_empty() {
        return;
    }

    for (country, mut military, politics) in countries.iter_mut() {
        let at_war = active_wars
            .iter()
            .any(|w| w.attacker == country.id || w.defender == country.id);

        if !at_war {
            continue;
        }

        let mobilization_rate = military.mobilization_capacity
            * politics.legitimacy
            * politics.state_capacity;

        for (mut cohort, _mood) in cohorts.iter_mut() {
            if cohort.profession == sim_ecs::components::Profession::Military {
                continue;
            }

            let eligible = (cohort.count as f64 * mobilization_rate * 0.01) as u64;
            if eligible > 0 && cohort.count > eligible {
                cohort.count -= eligible;
                military.army_size += eligible;
                cohort.employment = (cohort.employment - eligible as f64 / cohort.count as f64).max(0.0);
            }
        }
    }
}
