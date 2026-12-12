//! The BWEM map analysis and its overlay.

use bwapi::{Color, Context, Position, TextSize, TilePosition};
use bwapi_sdk::bwem::{Base, BaseId, Map, NeutralKind, Node};

/// Analyzes the map once at the match start.
pub fn analyze(cx: Context<'_, '_>) -> Map {
    let input = bwapi_sdk::adapter::map_input(cx);
    Map::initialize(&input).expect("the map analysis never fails on a real game")
}

/// The own expansions, found once at the match start.
pub struct Expansions {
    pub natural: Option<BaseId>,
    pub third: Option<BaseId>,
}

/// The natural: the base closest to home by ground that is neither the
/// main nor a starting location. The third: the same, the natural
/// excluded. `None` when no connected base is left.
pub fn expansions(map: &Map, home: TilePosition) -> Expansions {
    let from = Position::new(home.x * 32 + 64, home.y * 32 + 48);
    let mut candidates: Vec<(i32, Base<'_>)> = map
        .areas()
        .flat_map(|area| area.bases())
        .filter(|base| !base.is_starting() && base.location() != home)
        .filter_map(|base| {
            map.choke_point_path(from, base.center())
                .and_then(|path| path.length())
                .map(|distance| (distance, base))
        })
        .collect();
    candidates.sort_by_key(|&(distance, _)| distance);
    let natural = candidates.first().map(|&(_, base)| base);
    let third = candidates
        .iter()
        .find(|&&(_, base)| Some(base.location()) != natural.map(|base| base.location()))
        .map(|&(_, base)| base);
    Expansions { natural: natural.map(|base| base.id()), third: third.map(|base| base.id()) }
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

pub fn draw_bases(cx: Context<'_, '_>, map: &Map, expansions: &Expansions) {
    let game = cx.game();
    for area in map.areas() {
        for base in area.bases() {
            let spot = base.location();
            let (x, y) = (spot.x * 32, spot.y * 32);
            game.draw_box_map(Position::new(x, y), Position::new(x + 4 * 32, y + 3 * 32), Color::BLUE);

            for mineral in base.minerals() {
                game.draw_circle_map(mineral.position(), 30, Color::CYAN);
            }
            for geyser in base.geysers() {
                let top_left = geyser.top_left();
                let size = geyser.size();
                game.draw_box_map(
                    Position::new(top_left.x * 32, top_left.y * 32),
                    Position::new((top_left.x + size.x) * 32, (top_left.y + size.y) * 32),
                    Color::ORANGE,
                );
            }

            let label = if expansions.natural == Some(base.id()) {
                Some("2")
            } else if expansions.third == Some(base.id()) {
                Some("3")
            } else {
                None
            };
            if let Some(label) = label {
                game.set_text_size_with(TextSize::Large);
                game.draw_text_map(base.center(), label);
                game.set_text_size_with(TextSize::Default);
            }
        }
    }
}
