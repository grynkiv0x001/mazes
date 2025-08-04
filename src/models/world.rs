#[derive(Debug)]
pub struct Room {
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
}

impl Room {
    pub fn new(x: u16, y: u16, width: u16, height: u16) -> Self {
        Room { x, y, width, height }
    }

    pub fn intersects(&self, other: &Room, padding: u16) -> bool {
        self.x < other.x + other.width + padding &&
        self.x + self.width + padding > other.x &&
        self.y < other.y + other.height + padding &&
        self.y + self.height + padding > other.y
    }
}
