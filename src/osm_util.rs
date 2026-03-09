use std::{collections::{HashMap, HashSet}, fs::File};

use osmpbfreader::{Node, NodeId, OsmPbfReader, Way};
use raylib::ffi::Vector2;

type MapPos = (f64, f64);

const MAP_MIN: MapPos = (47.6200195, -122.3400191);
const MAP_MAX: MapPos = (47.6299895, -122.3499891);

pub fn get_pbf_reader() -> OsmPbfReader<File> {
    let filename = "data/Seattle.osm.pbf";
    let path = std::path::Path::new(&filename);
    let r = std::fs::File::open(path).unwrap();
     osmpbfreader::OsmPbfReader::new(r)
}

pub fn in_map(lat: f64, long: f64) -> bool {
    // println!("{} {} {:#?} {:#?}", lat, long, MAP_MIN, MAP_MAX);

    lat >= MAP_MIN.0 && lat <= MAP_MAX.0 && long >= MAP_MAX.1 && long <= MAP_MIN.1
}

pub fn get_relevent_nodes(pbf_reader: &mut OsmPbfReader<File>) -> HashMap<NodeId, Node> {
    let mut nodes: HashMap<NodeId,Node> = HashMap::new();
    let mut i = 0;
    pbf_reader.iter_nodes().for_each(|node_res| {
        let n = node_res.expect("Node was None");     
        if in_map(n.lat(), n.lon()) {
            println!("node: {:#?}",  n);
            nodes.insert(n.id , n);
        }
    });

    println!("nodes size: {}", nodes.len());

    nodes
}

fn get_ways_for_nodes(pbf_reader: &mut OsmPbfReader<File>, nodes: HashMap<NodeId, Node>) -> HashSet<Way> {
    let mut ways: HashSet<Way> = HashSet::new();
    pbf_reader.iter_ways().for_each(|way_res| {
        let w = way_res.expect("got iter");
        w.nodes.iter().for_each(|n| {
            if nodes.contains_key(n) {
                ways.insert(w.clone());
            }
        });
    });

    ways
}

pub fn map_to_screen(n: MapPos , screen: Vector2) -> Vector2 {
    Vector2 { 
        x: ((n.0 - MAP_MIN.0) / (MAP_MAX.0 - MAP_MIN.0)) as f32 * screen.x, 
        y: ((n.1 - MAP_MIN.1) / (MAP_MAX.1 - MAP_MIN.1)) as f32 * screen.y, 
    }
}