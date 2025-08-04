use std::io::{stdout, Write};
use crossterm::{
    ExecutableCommand,
    cursor,
    style::{Color, PrintStyledContent, Stylize},
    terminal::{self, ClearType},
    event,
};
use crossterm::event::{Event, KeyCode};
use rand::Rng;

mod models;
use models::{ Room };

fn draw_rectangle(x: u16, y: u16, width: u16, height: u16) {
    let mut stdout = stdout();

    for row in 0..height {
        for col in 0..width {
            stdout
                .execute(cursor::MoveTo(x + col, y + row))
                .unwrap();

            // Making walls
            if ((row == 0 || row == height - 1) || (col == 0 || col == width - 1)) {
                stdout
                    .execute(PrintStyledContent("w".with(Color::White)))
                    .unwrap();

                continue;
            }

            // Making floor
            stdout
                .execute(PrintStyledContent("f".with(Color::DarkGrey)))
                .unwrap();
        }
    }

    stdout.flush().unwrap();
}


fn generate_rooms(
    max_rooms: usize,
    map_width: u16,
    map_height: u16,
    min_size: u16,
    max_size: u16,
) -> Vec<Room> {
    let mut rooms: Vec<Room> = Vec::new();
    let mut rng = rand::rng();

    while rooms.len() < max_rooms {
        let width = rng.random_range(min_size..=max_size);
        let height = rng.random_range(min_size..=max_size);
        let x = rng.random_range(0..=map_width - width);
        let y = rng.random_range(0..=map_height - height);

        let new_room = Room::new(x, y, width, height);

        if rooms.iter().all(|other| !new_room.intersects(other, 4)) {
            rooms.push(new_room);
        }
    }

    rooms
}

fn main() {
    let mut stdout = stdout();

    // let rooms: Vec<Room> = vec![
    //     Room::new(2,   1,   10,  4),
    //     Room::new(100, 2,   20,  12),
    //     Room::new(30,  4,   8,   10),
    //     Room::new(24,  28,  13,  8),
    //     Room::new(62,  16,  14,  8),
    //     Room::new(40,  20,  8,   5),
    //     Room::new(80,  28,  14,  5),
    // ];

    // Setup terminal
    terminal::enable_raw_mode().unwrap();
    stdout.execute(terminal::Clear(ClearType::All)).unwrap();

    // Scattered rooms example
    let rooms = generate_rooms(10, 138, 38, 5, 15);

    // Draw rooms
    for (i, room) in rooms.iter().enumerate() {
        draw_rectangle(room.x, room.y, room.width, room.height);
    }

    stdout.execute(cursor::MoveTo(0, 38)).unwrap();

    loop {
        if let Event::Key(key_event) = event::read().unwrap() {
            if key_event.code == KeyCode::Char('q') {
                break;
            }
        }
    }

    // Clean up
    stdout.execute(terminal::Clear(ClearType::All)).unwrap();
    stdout.execute(cursor::MoveTo(0, 0)).unwrap();
    terminal::disable_raw_mode().unwrap();
}
