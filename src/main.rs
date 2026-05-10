use ggez::{
    Context, ContextBuilder, GameResult,
    conf::Conf,
    event::{self, EventHandler},
};

struct State;

impl EventHandler for State {
    fn update(&mut self, _ctx: &mut Context) -> GameResult {
        Ok(())
    }

    fn draw(&mut self, _ctx: &mut Context) -> GameResult {
        Ok(())
    }
}

pub fn main() {
    let conf = Conf::new();

    let (ctx, event_loop) = ContextBuilder::new("game_id", "author")
        .default_conf(conf)
        .build()
        .unwrap();

    let state = State;

    event::run(ctx, event_loop, state);
}
