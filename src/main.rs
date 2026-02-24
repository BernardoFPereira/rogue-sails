use bracket_lib::prelude::*;
use legion::Schedule;
use legion::*;

const SCREEN_WIDHT: i32 = 120;
const SCREEN_HEIGHT: i32 = 90;

struct State {
    world: World,
    resources: Resources,
    schedule: Schedule,
}

impl State {
    fn new() -> Self {
        let mut world = World::default();
        let mut resources = Resources::default();
        let mut schedule = Schedule::builder().build();

        return State {
            world,
            resources,
            schedule,
        };
    }
}

impl GameState for State {
    fn tick(&mut self, ctx: &mut BTerm) {
        ctx.cls();
        ctx.print_centered_at(SCREEN_WIDHT / 2, SCREEN_HEIGHT / 2, "hello legion!");
    }
}

fn main() -> BError {
    let ctx = BTermBuilder::new()
        .with_dimensions(SCREEN_WIDHT, SCREEN_HEIGHT)
        .with_title("Rogue Sails")
        .with_fps_cap(30.0)
        .build()?;

    main_loop(ctx, State::new())
}
