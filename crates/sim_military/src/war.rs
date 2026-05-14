use bevy_ecs::prelude::*;
use sim_ecs::components::*;
use sim_ecs::markers::*;

/// AI evaluates whether to declare war based on strategic interests.
pub fn war_desire_system(
    countries: Query<
        (&Country, &CountryAiProfile, &CountryMilitary, &CountryEconomy),
        With<CountryMarker>,
    >,
    relations: Query<&DiplomaticRelation>,
    config: Res<sim_core::config::SimulationConfig>,
) {
    let country_list: Vec<_> = countries.iter().collect();

    for relation in relations.iter() {
        if relation.status == sim_core::DiplomaticStatus::AtWar {
            continue;
        }

        let attacker = country_list
            .iter()
            .find(|(c, _, _, _)| c.id == relation.country_a);
        let _defender = country_list
            .iter()
            .find(|(c, _, _, _)| c.id == relation.country_b);

        if let Some((_country, ai, military, economy)) = attacker {
            let war_desire = relation.border_tension * 0.2
                + relation.hostility * 0.2
                + ai.military_aggression * 0.2
                + (1.0 - economy.unemployment).max(0.0) * 0.1
                - military.readiness * 0.1
                - relation.trade_dependency * 0.2;

            if war_desire > config.war_desire_threshold {
                log::warn!(
                    "Country {} desires war (score: {:.2})",
                    _country.name,
                    war_desire
                );
            }
        }
    }
}
