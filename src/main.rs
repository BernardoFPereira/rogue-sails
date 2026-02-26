use bracket_lib::prelude::*;
use legion::Schedule;
use legion::*;

const SCREEN_WIDTH: i32 = 120;
const SCREEN_HEIGHT: i32 = 70;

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
        ctx.print_centered_at(SCREEN_WIDTH / 2, SCREEN_HEIGHT / 2, "hello bracket!");
    }
}

fn main() -> BError {
    let gs = State::new();
    let ctx = BTermBuilder::new()
        .with_title("Rogue Sails")
        .with_fps_cap(30.0)
        .with_dimensions(SCREEN_WIDTH, SCREEN_HEIGHT)
        .with_font("terminal8x8.png", 8, 8)
        .with_tile_dimensions(8, 8)
        .with_simple_console(SCREEN_WIDTH, SCREEN_HEIGHT, "terminal8x8.png")
        .build()?;

    main_loop(ctx, gs)
}
