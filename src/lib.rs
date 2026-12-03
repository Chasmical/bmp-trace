/*
 * Copyright (C) 2001-2019 Peter Selinger
 * Copyright (C) 2026 Chasmical
 *
 * Adapted and modified for Rust from the original project Potrace.
 * This file is part of bmp-trace and is licensed under GNU GPLv2.
 * See the file LICENSE for details.
 */

//! A Rust port of [Potrace](https://potrace.sourceforge.net/index.html).
//!
//! # Features
//!
//! - Reading BMP and PBM bitmap files.
//! - Decomposing and tracing bitmaps into vector data.
//! - Writing the vector data as a SVG document.
//!
//! # Examples
//!
//! ```
//! // TODO: need to make the API simpler and easier to use
//! use bmp_trace::{BackendOptions, Bitmap, ImageInfo, trace, TraceParams};
//!
//! let bitmap = Bitmap::from_file("./tests/stanford.pbm", 0.5).unwrap();
//!
//! let paths = trace(&bitmap, TraceParams::default(), None).unwrap();
//!
//! let svg = paths.to_svg_string(
//!     BackendOptions::default(),
//!     ImageInfo::new(bitmap.width() as f64, bitmap.height() as f64),
//! );
//!
//! println!("{}", svg);
//! ```

// TODO: remove these warning suppressions later
#![allow(clippy::result_unit_err)]
#![allow(clippy::len_without_is_empty)]
#![allow(clippy::missing_safety_doc)]
#![cfg_attr(test, feature(bstr))]

pub mod backends;
mod tracing;
mod types;

mod util;

// Tracing API
pub use tracing::{TraceParams, TurnPolicy, trace};
pub use types::Progress;

// Bitmaps and paths
pub use types::{Bitmap, Curve, Path, Point, ReadError, Word};
// Path tree
pub use types::{PathFlatIter, PathNode, PathSiblingsIter, PathTree};

// Backend API
pub use backends::{BackendOptions, Grouping};
pub use types::{Color, ImageInfo, Transform};
