use bevy_ecs::prelude::*;
use sim_ecs::components::*;
use sim_ecs::markers::*;

/// Updates party support based on population mood and ideology alignment.
pub fn party_support_system(
    cohorts: Query<(&PopulationCohort, &PopulationMood), With<PopulationMarker>>,
    mut parties: Query<&mut PoliticalParty, With<PartyMarker>>,
) {
    for mut party in parties.iter_mut() {
        let mut total_support = 0.0;
        let mut total_pop = 0u64;

        for (cohort, mood) in cohorts.iter() {
            if cohort.region_id.0 == 0 {
                // Skip invalid
                continue;
            }

            let ideology_match =
                1.0 - (party.ideology - mood.political_preference).abs();
            let anger_bonus = mood.anger * 0.3;
            let campaign_effect = party.media_power * 0.2;

            let score = (ideology_match * 0.5 + anger_bonus + campaign_effect
                - party.corruption_level * 0.3)
                .clamp(0.0, 1.0);

            total_support += score * cohort.count as f64;
            total_pop += cohort.count;
        }

        if total_pop > 0 {
            party.support = total_support / total_pop as f64;
        }
    }
}
