use bevy_ecs::prelude::*;
use sim_ecs::components::*;
use sim_ecs::intents::HiringIntent;
use sim_ecs::markers::*;

/// Resolves labor market: matches workers with jobs.
pub fn labor_market_system(
    mut commands: Commands,
    hiring_intents: Query<(Entity, &HiringIntent)>,
    mut cohorts: Query<(&mut PopulationCohort, &PopulationMood), With<PopulationMarker>>,
) {
    for (intent_entity, intent) in hiring_intents.iter() {
        let mut hired = 0u32;

        for (mut cohort, _mood) in cohorts.iter_mut() {
            if cohort.region_id != intent.region_id {
                continue;
            }
            if cohort.profession != intent.profession {
                continue;
            }

            let unemployed = ((1.0 - cohort.employment) * cohort.count as f64) as u32;
            let can_hire = (intent.count - hired).min(unemployed);

            if can_hire > 0 {
                hired += can_hire;
                let new_employment =
                    cohort.employment + (can_hire as f64 / cohort.count as f64);
                cohort.employment = new_employment.min(1.0);
            }

            if hired >= intent.count {
                break;
            }
        }

        commands.entity(intent_entity).despawn();
    }
}
