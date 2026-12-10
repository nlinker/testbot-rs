//! Minimal Zerg economy bot: mine minerals and produce Drones and Overlords.

mod map_info;
mod workers;

use bwapi::{Bot, Context, UnitSet};

pub struct ZzzBot<'game> {
    own_units: UnitSet<'game>,
    minerals: UnitSet<'game>,
}

impl<'game> Bot<'game> for ZzzBot<'game> {
    fn on_start(cx: Context<'_, 'game>) -> Self {
        let game = cx.game();
        game.set_local_speed(1);
        let me = game.self_player().expect("the bot plays a match, not a replay");
        Self { own_units: me.units(), minerals: game.minerals() }
    }

    fn on_frame(&mut self, cx: Context<'_, 'game>) {
        workers::update(cx, self);
    }
}

bwapi::bot!(ZzzBot);
