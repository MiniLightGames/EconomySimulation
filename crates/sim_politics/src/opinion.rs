use bevy_ecs::prelude::*;
use sim_ecs::components::*;
use sim_ecs::markers::*;

/// Updates political opinion of population cohorts based on economic conditions.
pub fn political_opinion_system(
    mut cohorts: Query<
        (&PopulationCohort, &PopulationNeeds, &mut PopulationMood),
        With<PopulationMarker>,
    >,
) {
    for (cohort, needs, mut mood) in cohorts.iter_mut() {
        let satisfaction_score = 1.0
            - (needs.food + needs.water + needs.housing + needs.healthcare) / 4.0;

        let economic_score =
            cohort.employment * 0.4 + (cohort.income_level / 1000.0).min(1.0) * 0.6;

        let security_score = 1.0 - needs.safety;

        let support_government = satisfaction_score * 0.3
            + economic_score * 0.3
            + security_score * 0.2
            + mood.trust_in_state * 0.2;

        mood.satisfaction = support_government.clamp(0.0, 1.0);
        mood.anger = ((1.0 - support_government) * 0.7 + mood.fear * 0.3).clamp(0.0, 1.0);
    }
}
