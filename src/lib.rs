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
//! use bmp_trace::{backends::BackendOptions, tracing::{Params, trace}, types::{Bitmap, ImageInfo}};
//! use std::io::Cursor;
//!
//! let bitmap_bytes = std::fs::read("./tests/stanford.pbm").unwrap();
//! let bitmap = Bitmap::read_from(Cursor::new(bitmap_bytes), 0.5).unwrap();
//!
//! let params = Params::default();
//! let paths = trace(&bitmap, params, None).unwrap();
//!
//! let options = BackendOptions::default();
//! let img_info = ImageInfo::new(bitmap.width() as f64, bitmap.height() as f64);
//! let svg = paths.to_svg_string(options, img_info);
//!
//! println!("{}", svg);
//! ```

// TODO: remove these warning suppressions later
#![allow(clippy::result_unit_err)]
#![allow(clippy::len_without_is_empty)]
#![allow(clippy::missing_safety_doc)]
#![cfg_attr(test, feature(bstr))]

pub mod backends;
pub mod tracing;
pub mod types;

mod util;

// TODO: public API list:
//
// Bitmap
// Path
// Curve
// Point
// PathTreeList
// PathTreeNode
// PathFlatIter
// PathSiblingsIter
//
// Params
// Color
// Progress
// trace
//
// BackendOptions // make separate options for each backend? Makes sense, right?
// ImageInfo
// SvgWriter // rename to SvgBackend? Make a Backend trait?
//
// Bmp{Reader,Writer} // also need to add more helper methods for loading bitmaps from stuff
//
