//! Minimal Zerg economy bot: mine minerals and produce Drones and Overlords.

mod fixture;
mod log;
mod map_info;
pub mod paths;
mod workers;

use std::rc::Rc;

use bwapi::{Bot, Context, Flag, UnitSet};

use crate::log::Logger;

pub struct TestBot<'game> {
    own_units: UnitSet<'game>,
    minerals: UnitSet<'game>,
    map: bwapi_sdk::bwem::Map,
    expansions: map_info::Expansions,
    /// Thousands of boxes per frame, off unless the ground itself is under study.
    draw_walkable_areas: bool,
    /// Whether the overlay PNGs are rendered: DRAW_MAP_OVERLAYS in the
    /// environment, off by default.
    render_pngs: bool,
    /// Whether the map overlay PNG is rendered already: once per run.
    overlay_rendered: bool,
    /// Whether the bot has already left: single player runs have no
    /// opponent, so the match never ends on its own.
    left: bool,
}

//
impl<'game> Bot<'game> for TestBot<'game> {
    fn on_start(cx: Context<'_, 'game>) -> Self {
        println!(
            "t={} testbot on_start begin",
            std::time::UNIX_EPOCH.elapsed().unwrap_or_default().as_millis()
        );
        let game = cx.game();
        // The game speed comes from bwapi.ini (speed_override).
        // game.set_local_speed(0);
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
        println!(
            "t={} testbot bwem done",
            std::time::UNIX_EPOCH.elapsed().unwrap_or_default().as_millis()
        );
        fixture::dump(cx);
        println!(
            "t={} testbot fixture done",
            std::time::UNIX_EPOCH.elapsed().unwrap_or_default().as_millis()
        );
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
            draw_walkable_areas: false,
            render_pngs: std::env::var_os("DRAW_MAP_OVERLAYS").is_some_and(|value| value != "0"),
            overlay_rendered: false,
            left: false,
        }
    }

    fn on_frame(&mut self, cx: Context<'_, 'game>) {
        // Cutoff: with no opponent the match would never end on its own.
        // Once left, stop all per-frame work; the match end follows.
        if self.left {
            return;
        }
        if cx.game().frame_count() >= 20_000 {
            self.left = true;
            cx.game().leave_game();
            return;
        }
        // The overlay PNG renders on the first frame, once per run: by then
        // the match has truly started and any live state is settled. Only
        // with DRAW_MAP_OVERLAYS in the environment: a render costs seconds per
        // map, and the fixture dumps do not need it.
        if !self.overlay_rendered {
            self.overlay_rendered = true;
            println!(
                "t={} testbot first frame",
                std::time::UNIX_EPOCH.elapsed().unwrap_or_default().as_millis()
            );
            if self.render_pngs {
                map_info::render_png(&self.map, &self.expansions);
                map_info::render_area_png(&self.map);
            }
            map_info::dump_bweb(cx, &self.map);
        }
        if self.draw_walkable_areas {
            map_info::draw_walkable_areas(cx, &self.map);
        }
        map_info::draw_choke_points(cx, &self.map);
        map_info::draw_bases(cx, &self.map, &self.expansions);
        workers::update(cx, self);
    }

    fn on_end(self, cx: Context<'_, 'game>, is_winner: bool) {
        println!(
            "match end at frame {}, winner {is_winner}, cutoff reached {}",
            cx.game().frame_count(),
            self.left
        );
    }
}

bwapi::bot!(TestBot);
