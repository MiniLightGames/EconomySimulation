use bevy_ecs::prelude::*;
use sim_ecs::components::*;
use sim_ecs::markers::*;

/// Updates logistics edge capacities based on infrastructure health and conditions.
pub fn logistics_capacity_system(
    mut edges: Query<&mut LogisticsEdge, With<LogisticsEdgeMarker>>,
) {
    for mut edge in edges.iter_mut() {
        let security_factor = (1.0 - edge.war_risk).max(0.1);
        let health_factor = edge.condition.max(0.1);

        let effective_capacity = edge.capacity * health_factor * security_factor;

        if edge.current_load > effective_capacity {
            edge.cost_per_unit *= 1.1;
            edge.risk = (edge.risk + 0.02).min(1.0);
        } else {
            edge.cost_per_unit = (edge.cost_per_unit * 0.99).max(1.0);
        }

        edge.current_load = 0.0;
    }
}
