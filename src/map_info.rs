//! The BWEM map analysis and its overlay.

use bwapi::{Color, Context, Position, TextSize, TilePosition, UnitType, WalkPosition};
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

/// The natural and the third: the bases closest to home by ground,
/// excluding starting locations and each other.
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

/// Draws the walkable ground: a green dot per walkable mini tile, a grey
/// box per neutral building, and its walk border with an orange dot where
/// a medium unit fits.
pub fn draw_walkable_areas(cx: Context<'_, '_>, map: &Map) {
    let game = cx.game();
    for x in 0..game.map_width() * 4 {
        for y in 0..game.map_height() * 4 {
            let walk = WalkPosition::new(x, y);
            if passable(map, walk) {
                let corner = Position::from(walk);
                game.draw_box_map(
                    Position::new(corner.x + 4, corner.y + 4),
                    Position::new(corner.x + 5, corner.y + 5),
                    Color::GREEN,
                );
            }
        }
    }

    for unit in game.static_neutral_units().iter(cx) {
        let unit_type = unit.initial_type();
        if (unit_type == UnitType::ZERG_EGG || unit_type.is_building()) && !unit_type.is_resource_container() {
            let tile = unit.initial_tile_position();
            let size = unit_type.tile_size();
            let (x, y) = (tile.x * 32, tile.y * 32);
            game.draw_box_map(
                Position::new(x, y),
                Position::new(x + size.x * 32, y + size.y * 32),
                Color::GREY,
            );

            for walk in outer_mini_tile_border(tile, size) {
                if !passable(map, walk) || !wide_enough(map, walk) {
                    continue;
                }
                let corner = Position::from(walk);
                game.draw_box_map(corner, Position::new(corner.x + 8, corner.y + 8), Color::GREY);
                game.draw_box_map(
                    Position::new(corner.x + 4, corner.y + 4),
                    Position::new(corner.x + 5, corner.y + 5),
                    Color::ORANGE,
                );
            }
        }
    }
}

/// A walkable mini tile with no neutral on its tile.
fn passable(map: &Map, walk: WalkPosition) -> bool {
    map.mini_tile(walk).is_some_and(|mini| mini.is_walkable())
        && map.tile(walk.into()).is_some_and(|tile| tile.neutral().is_none())
}

/// Whether a medium unit fits through: one diagonal pair of neighbours
/// is passable in both legs.
fn wide_enough(map: &Map, walk: WalkPosition) -> bool {
    [(1, 1), (1, -1), (-1, 1), (-1, -1)].into_iter().any(|(dx, dy)| {
        passable(map, WalkPosition::new(walk.x + dx, walk.y))
            && passable(map, WalkPosition::new(walk.x + dx, walk.y + dy))
    })
}

/// The ring of walk positions one mini tile outside the tile rectangle.
fn outer_mini_tile_border(top_left: TilePosition, size: TilePosition) -> Vec<WalkPosition> {
    let (left, top) = (top_left.x * 4 - 1, top_left.y * 4 - 1);
    let (right, bottom) = ((top_left.x + size.x) * 4, (top_left.y + size.y) * 4);
    (top..=bottom)
        .flat_map(|y| (left..=right).map(move |x| WalkPosition::new(x, y)))
        .filter(|walk| walk.x == left || walk.x == right || walk.y == top || walk.y == bottom)
        .collect()
}

/// Draws every choke point: an orange line, a red circle when blocked, a
/// teal one when blocked by minerals, the width at the center.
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

/// Draws every base: a blue box, a cyan circle per mineral, an orange
/// box per geyser, a big `2` or `3` on the own natural and third.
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
