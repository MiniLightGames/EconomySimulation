use bevy_ecs::prelude::*;
use sim_core::config::SimulationConfig;
use sim_ecs::components::*;
use sim_ecs::markers::*;

/// Evaluates coup risk based on military, elite discontent, and legitimacy.
pub fn coup_risk_system(
    mut countries: Query<
        (&Country, &mut CountryPolitics, &CountryMilitary),
        With<CountryMarker>,
    >,
    config: Res<SimulationConfig>,
) {
    for (country, mut politics, military) in countries.iter_mut() {
        let military_discontent = (1.0 - military.morale) * 0.3;
        let low_legitimacy = (1.0 - politics.legitimacy) * 0.3;
        let crisis_level = (1.0 - politics.stability) * 0.2;
        let corruption_factor = politics.corruption * 0.2;

        let coup_risk = military_discontent + low_legitimacy + crisis_level + corruption_factor;

        if coup_risk > config.coup_risk_threshold {
            log::warn!("Coup attempt in {} (risk: {:.2})", country.name, coup_risk);
            politics.legitimacy = 0.3;
            politics.stability = 0.2;
        }
    }
}
