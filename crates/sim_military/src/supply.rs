use bevy_ecs::prelude::*;
use sim_ecs::components::*;
use sim_ecs::markers::*;

/// Military supply system: army creates demand for goods.
pub fn military_supply_system(
    wars: Query<&War, With<WarMarker>>,
    mut countries: Query<(&Country, &mut CountryMilitary), With<CountryMarker>>,
) {
    let at_war_countries: std::collections::HashSet<sim_core::CountryId> = wars
        .iter()
        .filter(|w| w.status == sim_core::WarStatus::Active)
        .flat_map(|w| vec![w.attacker, w.defender])
        .collect();

    for (country, mut military) in countries.iter_mut() {
        if !at_war_countries.contains(&country.id) {
            military.supply_ratio = (military.supply_ratio + 0.01).min(1.0);
            continue;
        }

        // During war, supply ratio degrades unless maintained
        military.supply_ratio = (military.supply_ratio - 0.02).max(0.1);

        // Readiness affected by supply
        military.readiness = (military.readiness * military.supply_ratio).max(0.1);

        // Morale affected by war exhaustion
        military.morale = (military.morale - 0.005).max(0.1);
    }
}
