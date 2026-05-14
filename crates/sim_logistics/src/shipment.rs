use bevy_ecs::prelude::*;
use sim_ecs::components::*;
use sim_ecs::intents::ShipmentIntent;
use sim_ecs::markers::*;

/// Resolves shipment intents by moving goods along routes.
pub fn shipment_resolution_system(
    mut commands: Commands,
    shipments: Query<(Entity, &ShipmentIntent)>,
    mut inventories: Query<&mut Inventory>,
    edges: Query<&LogisticsEdge, With<LogisticsEdgeMarker>>,
) {
    for (entity, shipment) in shipments.iter() {
        let route = super::routing::find_route(&edges, shipment.origin, shipment.destination);

        match route {
            Some(route) => {
                if let Ok(mut origin_inv) = inventories.get_mut(shipment.origin) {
                    let available = origin_inv.get(shipment.product_id);
                    let shipped = available.min(shipment.quantity);

                    if shipped > 0.0 {
                        origin_inv.remove(shipment.product_id, shipped);

                        if let Ok(mut dest_inv) = inventories.get_mut(shipment.destination) {
                            let delivered =
                                shipped * (1.0 - route.total_risk.min(0.5));
                            dest_inv.add(shipment.product_id, delivered);
                        }
                    }
                }
            }
            None => {
                log::warn!(
                    "No route found for shipment of product {:?}",
                    shipment.product_id
                );
            }
        }

        commands.entity(entity).despawn();
    }
}
