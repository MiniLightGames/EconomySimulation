use bevy_ecs::prelude::*;
use sim_ecs::components::*;
use sim_ecs::markers::*;

/// Applies active laws as modifiers to the simulation.
pub fn law_application_system(
    laws: Query<&Law, With<LawMarker>>,
    countries: Query<&CountryPolitics, With<CountryMarker>>,
) {
    for law in laws.iter() {
        if !law.is_active {
            continue;
        }

        let effectiveness = countries
            .iter()
            .next()
            .map(|p| {
                p.state_capacity
                    * (1.0 - p.corruption * 0.5)
                    * law.effectiveness
            })
            .unwrap_or(0.5);

        for _modifier in &law.modifiers {
            let _effective_value = _modifier.value * effectiveness;
            // Modifiers are applied through the modifier resolution system
        }
    }
}

/// Calculates law enforcement effectiveness.
pub fn law_enforcement_system(
    mut laws: Query<&mut Law, With<LawMarker>>,
    countries: Query<(&Country, &CountryPolitics, &CountryBudget), With<CountryMarker>>,
) {
    for mut law in laws.iter_mut() {
        if !law.is_active {
            continue;
        }

        for (country, politics, _budget) in countries.iter() {
            if country.id != law.country_id {
                continue;
            }

            law.effectiveness = politics.state_capacity
                * (1.0 - politics.corruption * 0.3)
                * politics.trust.max(0.2);
        }
    }
}
