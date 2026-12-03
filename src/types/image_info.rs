/*
 * Copyright (C) 2001-2019 Peter Selinger
 * Copyright (C) 2026 Chasmical
 *
 * Adapted and modified for Rust from the original project Potrace.
 * This file is part of bmp-trace and is licensed under GNU GPLv2.
 * See the file LICENSE for details.
 */

use crate::{
    Bitmap,
    types::{Point, Transform},
};

#[derive(Debug, Clone)]
pub struct ImageInfo {
    pub margin_left: f64,
    pub margin_right: f64,
    pub margin_top: f64,
    pub margin_bottom: f64,
    pub transform: Transform,
}

impl ImageInfo {
    pub fn new(width: f64, height: f64) -> Self {
        assert!(width.is_finite() && height.is_finite());

        Self {
            margin_left: 0.0,
            margin_right: 0.0,
            margin_top: 0.0,
            margin_bottom: 0.0,
            transform: Transform::new(width, height),
        }
    }
    /// Returns a copy of this `ImageInfo`, but with specified margins (parameters in CSS order).
    pub fn with_margins(self, top: f64, right: f64, bottom: f64, left: f64) -> Self {
        Self {
            margin_top: top,
            margin_right: right,
            margin_bottom: bottom,
            margin_left: left,
            ..self
        }
    }

    pub fn bbox_width(&self) -> f64 {
        self.transform.bb[0]
    }
    pub fn bbox_height(&self) -> f64 {
        self.transform.bb[1]
    }

    pub fn page_width(&self) -> f64 {
        self.transform.bb[0] + self.margin_left + self.margin_right
    }
    pub fn page_height(&self) -> f64 {
        self.transform.bb[1] + self.margin_top + self.margin_bottom
    }
    pub fn origin_top_left(&self) -> Point<f64> {
        Point {
            x: self.transform.orig[0] + self.margin_left,
            y: self.page_height() - self.transform.orig[1] - self.margin_bottom,
        }
    }
    pub fn origin_bottom_left(&self) -> Point<f64> {
        Point {
            x: self.transform.orig[0] + self.margin_left,
            y: self.transform.orig[1] + self.margin_bottom,
        }
    }

    pub(crate) fn page_transform(&self) -> Transform {
        Transform {
            bb: [self.page_width(), self.page_height()],
            orig: self.origin_bottom_left().into(),
            ..self.transform
        }
    }
}

impl From<&Bitmap> for ImageInfo {
    fn from(value: &Bitmap) -> Self {
        Self::new(value.width() as f64, value.height() as f64)
    }
}
