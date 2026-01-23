use std::{
    io::{stdout, Result, Stdout, Write},
    thread,
    time::Duration,
};

use rand;

use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self, Event, KeyCode},
    style::Print,
    terminal::{disable_raw_mode, enable_raw_mode, size, Clear, ClearType},
    ExecutableCommand, QueueableCommand,
};

struct World {
    max_x: u16,
    max_y: u16,
    snake: Snake,
    foods: Vec<(u16, u16, Eaten)>,
    died: bool,
}

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
enum Eaten {
    Yes,
    No,
}

struct Snake {
    body: Vec<(u16, u16, KeyCode)>,
    speed: u16,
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
            body: vec![
                (max_x / 2, max_y / 2, KeyCode::Left),
                (max_x / 2 + 1, max_y / 2, KeyCode::Left),
                (max_x / 2 + 2, max_y / 2, KeyCode::Left),
            ],
            speed: 7,
        },
        foods: vec![(10, 10, Eaten::No), (20, 20, Eaten::No), (40, 5, Eaten::No)],
        died: false,
    };

    let mut last_boost: u16 = 0;
    let mut tick: u16 = 1;

    // run the game loop
    while !world.died {
        if tick > 1000 {
            tick = 1;
        }

        // handle input
        if event::poll(Duration::from_millis(10))? {
            let evt = event::read()?;
            match evt {
                Event::Key(key_event) => {
                    if key_event.code == world.snake.body[0].2 {
                        last_boost = 0;
                        world.snake.speed = 2;
                    } else {
                        last_boost = 50;
                        world.snake.speed = 7;

                        match key_event.code {
                            KeyCode::Char('q') => break,
                            KeyCode::Down => {
                                if world.snake.body[0].2 != KeyCode::Up {
                                    world.snake.body[0].2 = KeyCode::Down;
                                }
                            }
                            KeyCode::Up => {
                                if world.snake.body[0].2 != KeyCode::Down {
                                    world.snake.body[0].2 = KeyCode::Up
                                }
                            }
                            KeyCode::Left => {
                                if world.snake.body[0].2 != KeyCode::Right {
                                    world.snake.body[0].2 = KeyCode::Left
                                }
                            }
                            KeyCode::Right => {
                                if world.snake.body[0].2 != KeyCode::Left {
                                    world.snake.body[0].2 = KeyCode::Right
                                }
                            }
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
        } else {
            if last_boost > 12 {
                world.snake.speed = 7;
            }
        }

        // physics update
        physics(&mut world, tick)?;

        // render the world
        draw(&mut sc, &world)?;
        show_stat(&sc, &world, 100 / world.snake.speed)?;

        thread::sleep(Duration::from_millis(10));

        tick += 1;
        last_boost += 1;
    }

    sc.execute(Show)?;
    disable_raw_mode()?;
    Ok(())
}

fn physics(world: &mut World, tick: u16) -> Result<()> {
    eat(world)?;
    calc_snake_next_pos(world, tick);
    Ok(())
}

fn draw(mut sc: &Stdout, world: &World) -> Result<()> {
    sc.execute(Clear(ClearType::All))?;

    // Draw foods
    for f in &world.foods {
        sc.queue(MoveTo(f.0, f.1))?.queue(Print("*"))?;
    }

    // Draw snake
    sc.queue(MoveTo(world.snake.body[0].0, world.snake.body[0].1))?
        .queue(Print("■"))?;
    for b in &world.snake.body[1..] {
        sc.queue(MoveTo(b.0, b.1))?;
        if b.2 == KeyCode::Up || b.2 == KeyCode::Down {
            sc.queue(Print("█"))?;
        } else {
            sc.queue(Print("■"))?;
        }
    }

    sc.flush()?;
    Ok(())
}

fn calc_snake_next_pos(world: &mut World, tick: u16) {
    if tick % world.snake.speed != 0 {
        return;
    }

    let mut prev_dir: KeyCode = world.snake.body[0].2;

    for i in 0..world.snake.body.len() {
        let b = &mut world.snake.body[i];
        let direction = b.2;

        match direction {
            KeyCode::Up => b.1 = calc_pos(world.max_y, b.1, -1),
            KeyCode::Down => b.1 = calc_pos(world.max_y, b.1, 1),
            KeyCode::Left => b.0 = calc_pos(world.max_x, b.0, -1),
            KeyCode::Right => b.0 = calc_pos(world.max_x, b.0, 1),
            _ => {}
        }

        b.2 = prev_dir;
        prev_dir = direction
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

fn show_stat(mut sc: &Stdout, world: &World, speed: u16) -> Result<()> {
    sc.queue(MoveTo(0, 0))?
        .queue(Print(format!("speed: {}", speed)))?
        .queue(MoveTo(0, 1))?
        .queue(Print(format!("{:?}", world.snake.body)))?
        .flush()?;
    Ok(())
}

fn eat(world: &mut World) -> Result<()> {
    let li = world.snake.body.len() - 1;
    let head = world.snake.body[0];

    for i in (0..world.foods.len()).rev() {
        // check if snake ate the food
        if head.0 == world.foods[i].0 && head.1 == world.foods[i].1 && world.foods[i].2 == Eaten::No
        {
            world.foods[i].2 = Eaten::Yes;
            let fx = rand::random_range(0..world.max_x);
            let fy = rand::random_range(0..world.max_y);
            world.foods.push((fx, fy, Eaten::No));
        }

        // add food to the tail
        let tail = world.snake.body[li];
        let food = &mut world.foods[i];
        if tail.0 == food.0 && tail.1 == food.1 {
            if tail.2 == KeyCode::Up {
                food.1 += 1
            }
            if tail.2 == KeyCode::Down {
                food.1 -= 1
            }
            if tail.2 == KeyCode::Left {
                food.0 += 1
            }
            if tail.2 == KeyCode::Right {
                food.0 -= 1
            }

            world.snake.body.push((food.0, food.1, tail.2));

            world.foods.remove(i);
        }
    }

    Ok(())
}
