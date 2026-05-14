use bevy_ecs::prelude::*;
use sim_core::TickCounter;
use sim_ecs::components::*;
use sim_ecs::markers::*;

/// Runs elections periodically and updates government.
pub fn election_system(
    tick: Res<TickCounter>,
    parties: Query<&PoliticalParty, With<PartyMarker>>,
    mut countries: Query<(&mut Country, &mut CountryPolitics), With<CountryMarker>>,
) {
    // Elections happen every 208 ticks (~4 years with weekly ticks)
    if tick.current_tick % 208 != 0 || tick.current_tick == 0 {
        return;
    }

    for (mut country, mut politics) in countries.iter_mut() {
        if country.government_type != sim_core::GovernmentType::Democracy {
            continue;
        }

        let mut best_party: Option<&PoliticalParty> = None;
        let mut best_support = 0.0;

        for party in parties.iter() {
            if party.country_id != country.id {
                continue;
            }
            if party.support > best_support {
                best_support = party.support;
                best_party = Some(party);
            }
        }

        if let Some(winner) = best_party {
            log::info!(
                "Elections in {}: {} wins with {:.1}% support",
                country.name,
                winner.name,
                winner.support * 100.0
            );

            politics.legitimacy = (politics.legitimacy + 0.1).min(1.0);
            politics.stability = (politics.stability + 0.05).min(1.0);

            let _ = &mut country;
        }
    }
}
