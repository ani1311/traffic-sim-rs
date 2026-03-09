use std::{collections::{HashMap, HashSet}, iter::Map};

use osmpbfreader::{Node, NodeId};
use raylib::{color::Color, ffi::Vector2, prelude::RaylibDraw};

mod osm_util;

const WINDOW_WIDTH: f32 = 600.0;
const WINDOW_HEIGHT: f32 = 600.0;

const NODE_RADIUS: f32 = 1.0;

fn main() {
    let (mut rl, thd) = raylib::init()
        .width(WINDOW_WIDTH as i32)
        .height(WINDOW_HEIGHT as i32)
        .title("Snake")
        .build();

    let mut reader = osm_util::get_pbf_reader();
    let nodes = osm_util::get_relevent_nodes(&mut reader);

    for (_node_id, n) in &nodes {
        let screen = Vector2 { x: WINDOW_HEIGHT, y: WINDOW_HEIGHT };
        let pos = osm_util::map_to_screen((n.lat(), n.lon()), screen);
        println!("Drawing nodes: {:#?}", pos);
    }

    while !rl.window_should_close() {
        let mut d = rl.begin_drawing(&thd);
        d.clear_background(Color::WHITE);

        for (_node_id, n) in &nodes {
            let screen = Vector2 { x: WINDOW_HEIGHT, y: WINDOW_HEIGHT };
            let pos = osm_util::map_to_screen((n.lat(), n.lon()), screen);
            d.draw_circle(pos.x as i32, pos.y as i32, NODE_RADIUS, Color::BLUE);
        }
    }
}
