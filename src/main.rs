use std::{
    io::{stdout, Result, Stdout, Write},
    thread,
    time::Duration,
};

use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self, Event, KeyCode},
    execute,
    style::{Color, Print, ResetColor, SetBackgroundColor, SetForegroundColor},
    terminal::{disable_raw_mode, enable_raw_mode, size, Clear, ClearType},
    ExecutableCommand, QueueableCommand,
};

struct World {
    max_x: u16,
    max_y: u16,
    snake: Snake,
    food: (u16, u16),
    died: bool,
}

enum Direction {
    Up,
    Down,
    Left,
    Right,
}

struct Snake {
    body: Vec<(u16, u16)>,
    speed: u16,
    direction: Direction,
}

fn main() -> Result<()> {
    // init screen
    let mut sc = stdout();
    sc.execute(Hide)?;
    let (max_x, max_y) = size()?;
    enable_raw_mode()?;

    // init game
    let mut world = World {
        max_x: max_x,
        max_y: max_y,
        snake: Snake {
            body: vec![(max_x / 2, max_y / 2)],
            speed: 2,
            direction: Direction::Up,
        },
        food: (10, 10),
        died: false,
    };

    // run the game loop
    while !world.died {
        // handle input
        if event::poll(Duration::from_millis(10))? {
            let evt = event::read()?;
            match evt {
                Event::Key(key_event) => match key_event.code {
                    KeyCode::Char('q') => {
                        break;
                    }
                    KeyCode::Down => world.snake.direction = Direction::Down,
                    KeyCode::Up => world.snake.direction = Direction::Up,
                    KeyCode::Left => world.snake.direction = Direction::Left,
                    KeyCode::Right => world.snake.direction = Direction::Right,
                    _ => {}
                },
                _ => {}
            }
        } else {
            // timeout
        }

        // update tick
        calc_snake_next_pos(&mut world);

        // physics update

        // render the world
        draw(&mut sc, &world)?;
        thread::sleep(Duration::from_millis((200 / world.snake.speed) as u64))
    }

    sc.execute(Show)?;
    disable_raw_mode()?;
    Ok(())
}

fn draw(mut sc: &Stdout, world: &World) -> Result<()> {
    sc.execute(Clear(ClearType::All))?;

    sc.queue(MoveTo(world.snake.body[0].0, world.snake.body[0].1))?;
    sc.queue(Print("S"))?;

    sc.queue(MoveTo(world.food.0, world.food.1))?;
    sc.queue(Print("F"))?;

    sc.flush()?;
    Ok(())
}

fn calc_snake_next_pos(world: &mut World) {
    match world.snake.direction {
        Direction::Down => world.snake.body[0].1 = calc_pos(world.max_y, world.snake.body[0].1, 1),
        Direction::Up => world.snake.body[0].1 = calc_pos(world.max_y, world.snake.body[0].1, -1),
        Direction::Right => world.snake.body[0].0 = calc_pos(world.max_x, world.snake.body[0].0, 1),
        Direction::Left => world.snake.body[0].0 = calc_pos(world.max_x, world.snake.body[0].0, -1),
    }
}

fn calc_pos(max_val: u16, value: u16, speed: i8) -> u16 {
    if value == (max_val - 1) && speed > 0 {
        return 0;
    } else if value == 0 && speed < 0 {
        return max_val - 1;
    } else if speed > 0 {
        return value + 1;
    } else {
        return value - 1;
    }
}
