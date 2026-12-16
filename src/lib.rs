//! Minimal Zerg economy bot: mine minerals and produce Drones and Overlords.

mod fixture;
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
    /// Whether the walkability overlay is drawn: thousands of boxes per
    /// frame, off unless the ground itself is under study.
    draw_walkable_areas: bool,
    /// Whether the map overlay PNG is rendered already: once per run.
    overlay_rendered: bool,
}

//
impl<'game> Bot<'game> for ZzzBot<'game> {
    fn on_start(cx: Context<'_, 'game>) -> Self {
        let game = cx.game();
        game.set_local_speed(1);
        // Debug: the whole map through the API.
        game.enable_flag(Flag::CompleteMapInformation);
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
        fixture::dump(cx);
        map_info::dump_choke_points(&map);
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
        Self {
            own_units: me.units(),
            minerals: game.minerals(),
            map,
            expansions,
            draw_walkable_areas: std::env::var_os("ZZZK_DRAW_WALKABLE").is_some(),
            overlay_rendered: false,
        }
    }

    fn on_frame(&mut self, cx: Context<'_, 'game>) {
        // The overlay PNG renders on the first frame, once per run: by then
        // the match has truly started and any live state is settled.
        if !self.overlay_rendered {
            self.overlay_rendered = true;
            map_info::render_png(&self.map, &self.expansions);
            map_info::render_area_png(&self.map);
            map_info::dump_bweb(cx, &self.map);
        }
        if self.draw_walkable_areas {
            map_info::draw_walkable_areas(cx, &self.map);
        }
        map_info::draw_choke_points(cx, &self.map);
        map_info::draw_bases(cx, &self.map, &self.expansions);
        workers::update(cx, self);
    }
}

bwapi::bot!(ZzzBot);
