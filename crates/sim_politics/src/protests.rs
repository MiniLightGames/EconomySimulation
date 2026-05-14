use bevy_ecs::prelude::*;
use sim_core::config::SimulationConfig;
use sim_ecs::components::*;
use sim_ecs::markers::*;

/// Evaluates protest risk and triggers protests when threshold is exceeded.
pub fn protest_system(
    cohorts: Query<(&PopulationCohort, &PopulationMood), With<PopulationMarker>>,
    mut countries: Query<(&Country, &mut CountryPolitics), With<CountryMarker>>,
    config: Res<SimulationConfig>,
) {
    let mut country_protest_pressure: std::collections::HashMap<sim_core::CountryId, f64> =
        std::collections::HashMap::new();

    for (cohort, mood) in cohorts.iter() {
        let pressure = mood.anger
            * cohort.count as f64
            * (1.0 - mood.fear * 0.5)
            / 100_000.0;

        *country_protest_pressure
            .entry(sim_core::CountryId(0))
            .or_insert(0.0) += pressure;
    }

    for (country, mut politics) in countries.iter_mut() {
        let pressure = country_protest_pressure
            .get(&country.id)
            .copied()
            .unwrap_or(0.0);

        if pressure > config.protest_threshold {
            politics.stability -= 0.02;
            politics.legitimacy -= 0.01;
            log::info!(
                "Protests in {} (pressure: {:.2})",
                country.name,
                pressure
            );
        }

        politics.stability = politics.stability.clamp(0.0, 1.0);
        politics.legitimacy = politics.legitimacy.clamp(0.0, 1.0);
    }
}
