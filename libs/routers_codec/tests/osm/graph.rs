use geo::{Intersects, Rect, coord};
use rustc_hash::FxHashMap;

use routers_codec::osm::OsmNetwork;
use routers_fixtures::{DISTRICT_OF_COLUMBIA, fixture_path};

#[test]
fn within_world_matches_whole_file() {
    let path = fixture_path(DISTRICT_OF_COLUMBIA);
    let whole = OsmNetwork::from_pbf(&path).expect("parse");
    let world = Rect::new(coord! { x: -180., y: -90. }, coord! { x: 180., y: 90. });
    let within = OsmNetwork::from_pbf_within(&path, world).expect("parse");

    assert_eq!(within.hash.len(), whole.hash.len());
    assert_eq!(within.graph.edge_count(), whole.graph.edge_count());
    assert_eq!(within.meta.len(), whole.meta.len());
}

#[test]
fn within_keeps_whole_roads_touching_bounds() {
    let path = fixture_path(DISTRICT_OF_COLUMBIA);
    let whole = OsmNetwork::from_pbf(&path).expect("parse");
    let bounds = Rect::new(
        coord! { x: -77.04, y: 38.89 },
        coord! { x: -77.02, y: 38.91 },
    );
    let within = OsmNetwork::from_pbf_within(&path, bounds).expect("parse");

    assert!(!within.hash.is_empty() && within.hash.len() < whole.hash.len());

    // Every road kept has a node inside, and is kept whole: all of its edges.
    let mut touches: FxHashMap<_, bool> = FxHashMap::default();
    for (a, b, &(_, id)) in within.graph.all_edges() {
        let inside = [a, b]
            .iter()
            .any(|n| bounds.intersects(&within.hash[n].position));
        *touches.entry(id.index()).or_default() |= inside;
    }
    assert!(touches.values().all(|&t| t));
    let road_edges = |net: &OsmNetwork| {
        net.graph
            .all_edges()
            .filter(|(_, _, (_, id))| touches.contains_key(&id.index()))
            .count()
    };
    assert_eq!(road_edges(&within), road_edges(&whole));
}
