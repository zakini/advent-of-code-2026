use std::ops::Add;

#[derive(Clone, Copy)]
pub struct Vector2d {
    pub x: i64,
    pub y: i64,
}

impl Vector2d {
    pub fn new(x: i64, y: i64) -> Self {
        Self { x, y }
    }

    pub fn perpendicular(&self) -> Self {
        Self::new(self.y, -self.x)
    }
}

impl Add<Vector2d> for Vector2d {
    type Output = Self;

    fn add(self, rhs: Vector2d) -> Self::Output {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

pub struct Box2d {
    origin: Vector2d,
    extent: Vector2d,
}

impl Box2d {
    pub fn new(origin: Vector2d, extent: Vector2d) -> Self {
        Self { origin, extent }
    }

    pub fn contains(&self, other: Vector2d) -> bool {
        self.origin.x <= other.x
            && other.x <= self.extent.x
            && self.origin.y <= other.y
            && other.y <= self.extent.y
    }
}
