/*
 * Copyright (C) 2001-2019 Peter Selinger
 * Copyright (C) 2026 Chasmical
 *
 * Adapted and modified for Rust from the original project Potrace.
 * This file is part of bmp-trace and is licensed under GNU GPLv2.
 * See the file LICENSE for details.
 */

use crate::types::Point;

/// Preparation: compute the sums of point coordinates (later used for rapid summing).
///
pub fn calculate_sums(points: &[Point<usize>]) -> Result<Box<[Sums]>, ()> {
    let mut sums = Vec::new();
    sums.try_reserve_exact(points.len() + 1).or(Err(()))?;

    // TODO: Doesn't this result in two identical zero sums in the beginning?
    // Should this be [Sums; n] instead of [Sums; n+1]?
    let mut acc = Sums::default();
    sums.push(acc);

    let origin = points[0];
    sums.extend(points.iter().map(|&point| {
        acc += point.offset_from(origin).to_f64();
        acc
    }));

    Ok(sums.into_boxed_slice())
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Sums {
    pub x: f64,
    pub y: f64,
    pub x2: f64,
    pub xy: f64,
    pub y2: f64,
}

impl std::ops::Add for Sums {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            x2: self.x2 + rhs.x2,
            xy: self.xy + rhs.xy,
            y2: self.y2 + rhs.y2,
        }
    }
}
impl std::ops::AddAssign<Point<f64>> for Sums {
    fn add_assign(&mut self, rhs: Point<f64>) {
        self.x += rhs.x;
        self.y += rhs.y;
        self.x2 += rhs.x * rhs.x;
        self.xy += rhs.x * rhs.y;
        self.y2 += rhs.y * rhs.y;
    }
}
impl std::ops::Sub for Sums {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
            x2: self.x2 - rhs.x2,
            xy: self.xy - rhs.xy,
            y2: self.y2 - rhs.y2,
        }
    }
}
