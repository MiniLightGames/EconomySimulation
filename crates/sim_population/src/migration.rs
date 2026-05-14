use bevy_ecs::prelude::*;
use sim_core::config::SimulationConfig;
use sim_ecs::components::*;
use sim_ecs::markers::*;

/// Handles population migration between regions.
pub fn migration_system(
    mut cohorts: Query<
        (&mut PopulationCohort, &PopulationMood),
        With<PopulationMarker>,
    >,
    config: Res<SimulationConfig>,
) {
    let mut migration_data: Vec<(sim_core::RegionId, f64, u64)> = Vec::new();

    for (cohort, mood) in cohorts.iter() {
        let pressure = (mood.anger * 0.5 + mood.fear * 0.3 + (1.0 - mood.satisfaction) * 0.2)
            .clamp(0.0, 1.0);

        if pressure > config.migration_pressure_threshold {
            let migrants = (cohort.count as f64 * (pressure - config.migration_pressure_threshold) * 0.01) as u64;
            migration_data.push((cohort.region_id, pressure, migrants));
        }
    }

    for (mut cohort, _mood) in cohorts.iter_mut() {
        for (region_id, _pressure, migrants) in &migration_data {
            if cohort.region_id == *region_id && cohort.count > *migrants {
                cohort.count -= migrants;
                cohort.migration_pressure = (cohort.migration_pressure + 0.05).min(1.0);
            }
        }
    }
}
