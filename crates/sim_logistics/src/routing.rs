use bevy_ecs::prelude::*;
use sim_ecs::components::*;
use sim_ecs::markers::*;
use std::collections::HashMap;

/// Finds the cheapest route between two logistics nodes using weighted graph search.
pub fn find_route(
    edges: &Query<&LogisticsEdge, With<LogisticsEdgeMarker>>,
    origin: Entity,
    destination: Entity,
) -> Option<Route> {
    let mut graph: HashMap<Entity, Vec<(Entity, f64, Entity)>> = HashMap::new();

    for edge in edges.iter() {
        if edge.is_blocked {
            continue;
        }

        let cost = edge.cost_per_unit
            + edge.risk * 10.0
            + edge.travel_time_ticks as f64 * 2.0
            + edge.war_risk * 20.0;

        graph
            .entry(edge.from)
            .or_default()
            .push((edge.to, cost, edge.to));
    }

    // Dijkstra's algorithm
    let mut dist: HashMap<Entity, f64> = HashMap::new();
    let mut prev: HashMap<Entity, Entity> = HashMap::new();
    let mut visited: std::collections::HashSet<Entity> = std::collections::HashSet::new();
    let mut queue: Vec<(Entity, f64)> = vec![(origin, 0.0)];

    dist.insert(origin, 0.0);

    while let Some((current, current_dist)) = queue.pop() {
        if visited.contains(&current) {
            continue;
        }
        visited.insert(current);

        if current == destination {
            let mut path = vec![destination];
            let mut node = destination;
            while let Some(&p) = prev.get(&node) {
                path.push(p);
                node = p;
            }
            path.reverse();

            return Some(Route {
                path,
                total_cost: current_dist,
                total_time_ticks: (current_dist / 5.0) as u32,
                total_risk: current_dist * 0.01,
            });
        }

        if let Some(neighbors) = graph.get(&current) {
            for (next, cost, _edge) in neighbors {
                let new_dist = current_dist + cost;
                if new_dist < *dist.get(next).unwrap_or(&f64::MAX) {
                    dist.insert(*next, new_dist);
                    prev.insert(*next, current);
                    queue.push((*next, new_dist));
                }
            }
        }

        queue.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    }

    None
}

#[derive(Debug, Clone)]
pub struct Route {
    pub path: Vec<Entity>,
    pub total_cost: f64,
    pub total_time_ticks: u32,
    pub total_risk: f64,
}
