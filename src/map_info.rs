//! The BWEM map analysis and its overlay.

use bwapi::{Color, Context, Position};
use bwapi_sdk::bwem::{Map, NeutralKind, Node};

/// Analyzes the map once at the match start.
pub fn analyze(cx: Context<'_, '_>) -> Map {
    let input = bwapi_sdk::adapter::map_input(cx);
    Map::initialize(&input).expect("the map analysis never fails on a real game")
}

pub fn draw_choke_points(cx: Context<'_, '_>, map: &Map) {
    let game = cx.game();
    for area in map.areas() {
        for choke in area.choke_points() {
            game.draw_line_map(
                choke.node(Node::End1).into(),
                choke.node(Node::End2).into(),
                Color::ORANGE,
            );

            let center: Position = choke.center().into();
            if choke.is_blocked() {
                game.draw_circle_map(center, 10, Color::RED);
            }
            if choke
                .blocking_neutral()
                .is_some_and(|neutral| neutral.kind() == NeutralKind::Mineral)
            {
                game.draw_circle_map_with(center, 8, Color::TEAL, true);
            }

            let width = choke.width().to_string();
            let text_length = width.len() as i32 * 5;
            game.draw_text_map(Position::new(center.x - text_length / 2, center.y - 6), &width);
        }
    }
}
