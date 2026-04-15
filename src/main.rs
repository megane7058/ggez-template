use ggez::*;

struct State;

impl event::EventHandler for State {
    fn update(&mut self, _ctx: &mut Context) -> GameResult {
        Ok(())
    }

    fn draw(&mut self, _ctx: &mut Context) -> GameResult {
        Ok(())
    }
}

pub fn main() {
    let state = State;

    let conf = conf::Conf::new();

    let (ctx, event_loop) = ContextBuilder::new("game_id", "author")
        .default_conf(conf)
        .build()
        .unwrap();

    event::run(ctx, event_loop, state);
}
