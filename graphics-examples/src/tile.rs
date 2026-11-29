//! Tile-grid placement and compositing.

use crate::raster::{Raster, RasterError, CHANNELS};

/// A rectangular range of tiles in a slippy-map pyramid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TileWindow {
    pub zoom: u32,
    pub origin_x: u32,
    pub origin_y: u32,
    pub span_x: u32,
    pub span_y: u32,
}

impl TileWindow {
    /// Number of tiles in the window.
    #[must_use]
    pub fn len(&self) -> usize {
        self.span_x as usize * self.span_y as usize
    }

    /// Whether the window contains no tiles.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.span_x == 0 || self.span_y == 0
    }

    /// Absolute tile coordinates in row-major order.
    #[must_use]
    pub fn coords(&self) -> Vec<(u32, u32)> {
        let mut coords = Vec::with_capacity(self.len());
        for row in 0..self.span_y {
            for column in 0..self.span_x {
                coords.push((self.origin_x + column, self.origin_y + row));
            }
        }
        coords
    }
}

/// Compose a tile window into one raster.
///
/// Missing tiles leave the clear color visible. Every present tile must be
/// exactly `tile_size` square. The output size is
/// `span_x * tile_size` by `span_y * tile_size`.
pub fn compose_tiles(
    window: &TileWindow,
    tile_size: u32,
    tiles: &[Option<Raster>],
    clear: [u8; 4],
) -> Result<Raster, RasterError> {
    if tile_size == 0 || window.is_empty() {
        return Err(RasterError::InvalidDimensions);
    }
    let expected = window.len();
    if tiles.len() != expected {
        return Err(RasterError::InvalidTileCount {
            expected,
            actual: tiles.len(),
        });
    }

    let width = window
        .span_x
        .checked_mul(tile_size)
        .ok_or(RasterError::InvalidDimensions)?;
    let height = window
        .span_y
        .checked_mul(tile_size)
        .ok_or(RasterError::InvalidDimensions)?;
    let mut output = Raster::filled(width, height, clear)?;

    for (index, tile) in tiles.iter().enumerate() {
        let Some(tile) = tile else {
            continue;
        };
        if tile.width() != tile_size || tile.height() != tile_size {
            return Err(RasterError::InvalidTile { index });
        }
        let column = index % window.span_x as usize;
        let row = index / window.span_x as usize;
        let origin_x = column as u32 * tile_size;
        let origin_y = row as u32 * tile_size;
        for y in 0..tile_size {
            let source_start = y as usize * tile_size as usize * CHANNELS;
            let destination_start =
                ((origin_y + y) as usize * width as usize + origin_x as usize) * CHANNELS;
            let count = tile_size as usize * CHANNELS;
            output.pixels_mut()[destination_start..destination_start + count]
                .copy_from_slice(&tile.pixels()[source_start..source_start + count]);
        }
    }

    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid(color: [u8; 4]) -> Raster {
        Raster::filled(2, 2, color).unwrap()
    }

    #[test]
    fn coords_are_row_major() {
        let window = TileWindow {
            zoom: 5,
            origin_x: 10,
            origin_y: 20,
            span_x: 2,
            span_y: 2,
        };
        assert_eq!(
            window.coords(),
            vec![(10, 20), (11, 20), (10, 21), (11, 21)]
        );
    }

    #[test]
    fn composes_four_tiles_in_order() {
        let window = TileWindow {
            zoom: 1,
            origin_x: 0,
            origin_y: 0,
            span_x: 2,
            span_y: 2,
        };
        let tiles = vec![
            Some(solid([1, 0, 0, 255])),
            Some(solid([0, 1, 0, 255])),
            Some(solid([0, 0, 1, 255])),
            Some(solid([1, 1, 1, 255])),
        ];
        let output = compose_tiles(&window, 2, &tiles, [0, 0, 0, 255]).unwrap();
        assert_eq!((output.width(), output.height()), (4, 4));
        assert_eq!(output.pixel(0, 0), Some([1, 0, 0, 255]));
        assert_eq!(output.pixel(3, 0), Some([0, 1, 0, 255]));
        assert_eq!(output.pixel(0, 3), Some([0, 0, 1, 255]));
        assert_eq!(output.pixel(3, 3), Some([1, 1, 1, 255]));
    }

    #[test]
    fn missing_tile_keeps_clear_color() {
        let window = TileWindow {
            zoom: 1,
            origin_x: 0,
            origin_y: 0,
            span_x: 2,
            span_y: 1,
        };
        let tiles = vec![Some(solid([9, 9, 9, 255])), None];
        let output = compose_tiles(&window, 2, &tiles, [7, 7, 7, 255]).unwrap();
        assert_eq!(output.pixel(0, 0), Some([9, 9, 9, 255]));
        assert_eq!(output.pixel(3, 0), Some([7, 7, 7, 255]));
    }

    #[test]
    fn rejects_wrong_tile_size() {
        let window = TileWindow {
            zoom: 1,
            origin_x: 0,
            origin_y: 0,
            span_x: 1,
            span_y: 1,
        };
        let tiles = vec![Some(Raster::filled(3, 3, [0, 0, 0, 255]).unwrap())];
        assert_eq!(
            compose_tiles(&window, 2, &tiles, [0, 0, 0, 255]).unwrap_err(),
            RasterError::InvalidTile { index: 0 }
        );
    }

    #[test]
    fn rejects_wrong_tile_count() {
        let window = TileWindow {
            zoom: 1,
            origin_x: 0,
            origin_y: 0,
            span_x: 2,
            span_y: 2,
        };
        assert_eq!(
            compose_tiles(&window, 2, &[], [0, 0, 0, 255]).unwrap_err(),
            RasterError::InvalidTileCount {
                expected: 4,
                actual: 0
            }
        );
    }
}
