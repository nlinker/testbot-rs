//! Minimal Zerg economy bot: mine minerals and produce Drones and Overlords.

mod log;
mod map_info;
mod workers;

use std::rc::Rc;

use bwapi::{Bot, Context, Flag, UnitSet};

use crate::log::Logger;

pub struct ZzzBot<'game> {
    own_units: UnitSet<'game>,
    minerals: UnitSet<'game>,
    map: bwapi_sdk::bwem::Map,
    expansions: map_info::Expansions,
}

//
impl<'game> Bot<'game> for ZzzBot<'game> {
    fn on_start(cx: Context<'_, 'game>) -> Self {
        let game = cx.game();
        game.set_local_speed(1);
        // Debug: the whole map, on screen and through the API.
        game.enable_flag(Flag::CompleteMapInformation);
        game.send_text("black sheep wall");
        let logger = Rc::new(Logger::open());
        logger.line(
            game.frame_count(),
            &format!(
                "start: build {}, map {}, seed {}",
                env!("BUILD_UNIX_TIME"),
                game.map_name(),
                game.random_seed()
            ),
        );
        let map = map_info::analyze(cx);
        logger.line(
            game.frame_count(),
            &format!(
                "bwem: {} areas, {} choke points, {} bases",
                map.areas().len(),
                map.choke_point_count(),
                map.base_count()
            ),
        );
        let me = game.self_player().expect("the bot plays a match, not a replay");
        let expansions = map_info::expansions(&map, me.start_location());
        Self { own_units: me.units(), minerals: game.minerals(), map, expansions }
    }

    fn on_frame(&mut self, cx: Context<'_, 'game>) {
        map_info::draw_walkable_areas(cx, &self.map);
        map_info::draw_choke_points(cx, &self.map);
        map_info::draw_bases(cx, &self.map, &self.expansions);
        workers::update(cx, self);
    }
}

bwapi::bot!(ZzzBot);
