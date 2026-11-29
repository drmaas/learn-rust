//! Tested raster and tile compositing examples for the Mastery graphics track.
//!
//! The crate is deliberately small. It shows the parts of a CPU renderer that
//! are easy to get wrong: buffer invariants, alpha blending, cropping,
//! scaling, and tile placement.
//!
//! Every public behavior has a test. The Coldfront reference implementation is
//! larger, but the coordinate and alpha rules are the same.

pub mod raster;
pub mod tile;

pub use raster::{Raster, RasterError};
pub use tile::{compose_tiles, TileWindow};
