/*
 * Copyright (C) 2001-2019 Peter Selinger
 * Copyright (C) 2026 Chasmical
 *
 * Adapted and modified for Rust from the original project Potrace.
 * This file is part of bmp-trace and is licensed under GNU GPLv2.
 * See the file LICENSE for details.
 */

use crate::{types::Point, util};

/// A path is represented as an array of points, which are thought to lie on the corners of pixels
/// (not their centers). The path point `(x,y)` is the lower left corner of the pixel `(x,y)`.
#[derive(Default, Clone)]
pub struct Path {
    points: Vec<Point<usize>>,
    is_negative: bool,
    area: usize,
    curve: Curve,
}

impl Path {
    pub(crate) fn new_internal(points: Vec<Point<usize>>, is_negative: bool, area: usize) -> Self {
        Self { points, is_negative, area, curve: Curve::default() }
    }
    pub(crate) fn set_curve_internal(&mut self, curve: Curve) {
        unsafe { std::ptr::write(&mut self.curve, curve) };
    }

    pub fn points(&self) -> &[Point<usize>] {
        &self.points
    }
    pub fn is_negative(&self) -> bool {
        self.is_negative
    }
    pub fn area(&self) -> usize {
        self.area
    }
    pub fn curve(&self) -> &Curve {
        &self.curve
    }
}

// TODO: Putting all of the data into a Segment struct makes the layout slightly more efficient
// (only need to store one length), but may reduce the performance gains due to memory locality.
// This will need to be benchmarked and compared.
#[derive(Clone, Default)]
pub struct Curve {
    pub(crate) segments: Box<[Segment]>, // int n // see Segment struct
}

impl Curve {
    /// Initializes this curve to the given size.
    pub fn try_new(len: usize) -> Result<Self, ()> {
        let segments = util::alloc_default_slice(len)?;
        Ok(Self { segments })
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Segment {
    pub tag: SegmentTag,                 // int* tag
    pub control_points: [Point<f64>; 3], // dpoint_t[3]* c
    pub vertex: Point<f64>,              // dpoint_t* vertex
    pub alpha: f64,                      // double* alpha
    pub alpha0: f64,                     // double* alpha0
    pub beta: f64,                       // double* beta
}

/// Enum for segment tags.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum SegmentTag {
    #[default]
    Corner,
    CurveTo,
}

// TODO: should this be called PathNode? Since it's not always a tree, could just be a linked list.
#[derive(Default)]
pub struct PathTreeNode {
    pub(crate) path: Path,
    pub(crate) next: *mut PathTreeNode, // functionally, an Option<Box<PathTreeNode>>
    pub(crate) first_child: *mut PathTreeNode,
    pub(crate) next_sibling: *mut PathTreeNode,
}
// TODO: Is there any way to, like, flatten this tree structure? I don't like these raw pointers.

impl PathTreeNode {
    pub(crate) fn new(path: Path) -> Self {
        Self { path, ..Default::default() }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
    pub fn points(&self) -> &[Point<usize>] {
        self.path.points()
    }
    pub fn is_negative(&self) -> bool {
        self.path.is_negative()
    }
    pub fn area(&self) -> usize {
        self.path.area()
    }
    pub fn curve(&self) -> &Curve {
        self.path.curve()
    }

    pub fn next(&self) -> Option<&PathTreeNode> {
        unsafe { self.next.as_ref() }
    }
    pub fn first_child(&self) -> Option<&PathTreeNode> {
        unsafe { self.first_child.as_ref() }
    }
    pub fn next_sibling(&self) -> Option<&PathTreeNode> {
        unsafe { self.next_sibling.as_ref() }
    }
    pub fn children(&self) -> PathSiblingsIter<'_> {
        PathSiblingsIter { sibling: self.first_child() }
    }
    pub fn self_and_siblings(&self) -> PathSiblingsIter<'_> {
        PathSiblingsIter { sibling: Some(self) }
    }
    pub fn iter(&self) -> PathFlatIter<'_> {
        PathFlatIter { next: Some(self) }
    }
}

impl Drop for PathTreeNode {
    fn drop(&mut self) {
        drop(unsafe { std::mem::take(&mut self.next).as_mut().map(|ptr| Box::from_raw(ptr)) });
    }
}

/// Represents an owned [`PathTreeNode`] tree.
#[derive(Default)]
pub struct PathTreeList {
    pub(crate) first: *mut PathTreeNode, // functionally, an Option<Box<PathTreeNode>>
}

impl PathTreeList {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn first(&self) -> Option<&PathTreeNode> {
        unsafe { self.first.as_ref() }
    }
    pub fn iter(&self) -> PathFlatIter<'_> {
        PathFlatIter::new(self.first())
    }
    pub fn roots(&self) -> PathSiblingsIter<'_> {
        PathSiblingsIter::new(self.first())
    }
}

impl Drop for PathTreeList {
    fn drop(&mut self) {
        drop(unsafe { std::mem::take(&mut self.first).as_mut().map(|ptr| Box::from_raw(ptr)) });
    }
}

#[derive(Default, Clone)]
pub struct PathFlatIter<'a> {
    next: Option<&'a PathTreeNode>,
}

impl<'a> PathFlatIter<'a> {
    pub fn new(start: Option<&'a PathTreeNode>) -> Self {
        Self { next: start }
    }
}

impl<'a> Iterator for PathFlatIter<'a> {
    type Item = &'a PathTreeNode;
    fn next(&mut self) -> Option<Self::Item> {
        let next = self.next?;
        self.next = next.next();
        Some(next)
    }
}
impl<'a> From<&'a PathTreeNode> for PathFlatIter<'a> {
    fn from(value: &'a PathTreeNode) -> Self {
        Self::new(Some(value))
    }
}
impl<'a> From<Option<&'a PathTreeNode>> for PathFlatIter<'a> {
    fn from(value: Option<&'a PathTreeNode>) -> Self {
        Self::new(value)
    }
}

#[derive(Default, Clone)]
pub struct PathSiblingsIter<'a> {
    sibling: Option<&'a PathTreeNode>,
}

impl<'a> PathSiblingsIter<'a> {
    pub fn new(start: Option<&'a PathTreeNode>) -> Self {
        Self { sibling: start }
    }
}

impl<'a> Iterator for PathSiblingsIter<'a> {
    type Item = &'a PathTreeNode;
    fn next(&mut self) -> Option<Self::Item> {
        let next = self.sibling?;
        self.sibling = next.next_sibling();
        Some(next)
    }
}
impl<'a> From<&'a PathTreeNode> for PathSiblingsIter<'a> {
    fn from(value: &'a PathTreeNode) -> Self {
        Self::new(Some(value))
    }
}
impl<'a> From<Option<&'a PathTreeNode>> for PathSiblingsIter<'a> {
    fn from(value: Option<&'a PathTreeNode>) -> Self {
        Self::new(value)
    }
}
