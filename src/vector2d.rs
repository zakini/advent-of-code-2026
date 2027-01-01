use std::{
    fmt::Display,
    ops::{Add, Div, Mul, Sub},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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

impl Display for Vector2d {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

impl Add<Vector2d> for Vector2d {
    type Output = Self;

    fn add(self, rhs: Vector2d) -> Self::Output {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl Sub<Vector2d> for Vector2d {
    type Output = Self;

    fn sub(self, rhs: Vector2d) -> Self::Output {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl Mul<i64> for Vector2d {
    type Output = Self;

    fn mul(self, rhs: i64) -> Self::Output {
        Self::new(self.x * rhs, self.y * rhs)
    }
}

impl Div<i64> for Vector2d {
    type Output = Self;

    fn div(self, rhs: i64) -> Self::Output {
        Self::new(self.x / rhs, self.y / rhs)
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
