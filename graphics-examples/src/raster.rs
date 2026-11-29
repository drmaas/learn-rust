//! RGBA raster buffer with blending, cropping, and scaling.

use std::fmt;

use image::{imageops, RgbaImage};

/// Number of bytes per RGBA8 pixel.
pub const CHANNELS: usize = 4;

/// Errors from raster construction and operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RasterError {
    /// Width or height was zero.
    InvalidDimensions,
    /// The pixel buffer did not match `width * height * 4`.
    BufferLength { expected: usize, actual: usize },
    /// A crop rectangle was outside the source or had zero size.
    InvalidCrop {
        x: u32,
        y: u32,
        width: u32,
        height: u32,
    },
    /// A tile buffer had the wrong size.
    InvalidTile { index: usize },
    /// The tile slice did not match the window dimensions.
    InvalidTileCount { expected: usize, actual: usize },
}

impl fmt::Display for RasterError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidDimensions => write!(formatter, "width and height must be nonzero"),
            Self::BufferLength { expected, actual } => {
                write!(formatter, "expected {expected} bytes, got {actual}")
            }
            Self::InvalidCrop {
                x,
                y,
                width,
                height,
            } => write!(
                formatter,
                "crop ({x}, {y}, {width}x{height}) is outside the raster"
            ),
            Self::InvalidTile { index } => write!(formatter, "tile {index} has the wrong size"),
            Self::InvalidTileCount { expected, actual } => {
                write!(formatter, "expected {expected} tiles, got {actual}")
            }
        }
    }
}

impl std::error::Error for RasterError {}

/// An owned RGBA8 image in row-major order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Raster {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

impl Raster {
    /// Width in pixels.
    #[must_use]
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Height in pixels.
    #[must_use]
    pub fn height(&self) -> u32 {
        self.height
    }

    /// Read-only RGBA8 bytes in row-major order.
    #[must_use]
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    pub(crate) fn pixels_mut(&mut self) -> &mut [u8] {
        &mut self.pixels
    }

    /// Create a raster and validate the buffer length.
    pub fn new(width: u32, height: u32, pixels: Vec<u8>) -> Result<Self, RasterError> {
        if width == 0 || height == 0 {
            return Err(RasterError::InvalidDimensions);
        }
        let expected = expected_len(width, height)?;
        if pixels.len() != expected {
            return Err(RasterError::BufferLength {
                expected,
                actual: pixels.len(),
            });
        }
        Ok(Self {
            width,
            height,
            pixels,
        })
    }

    /// Create a raster filled with one color.
    pub fn filled(width: u32, height: u32, color: [u8; 4]) -> Result<Self, RasterError> {
        if width == 0 || height == 0 {
            return Err(RasterError::InvalidDimensions);
        }
        let len = expected_len(width, height)?;
        let mut pixels = vec![0; len];
        for pixel in pixels.as_chunks_mut::<CHANNELS>().0 {
            pixel.copy_from_slice(&color);
        }
        Ok(Self {
            width,
            height,
            pixels,
        })
    }

    /// Byte index of a pixel, or `None` when the coordinate is outside.
    #[must_use]
    pub fn index(&self, x: u32, y: u32) -> Option<usize> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let row = (y as usize).checked_mul(self.width as usize)?;
        let column = row.checked_add(x as usize)?;
        column.checked_mul(CHANNELS)
    }

    /// Read a pixel, or `None` when the coordinate is outside.
    #[must_use]
    pub fn pixel(&self, x: u32, y: u32) -> Option<[u8; 4]> {
        let index = self.index(x, y)?;
        let bytes = self.pixels.get(index..index + CHANNELS)?;
        bytes.try_into().ok()
    }

    /// Write a pixel. Returns `false` when the coordinate is outside.
    pub fn set_pixel(&mut self, x: u32, y: u32, color: [u8; 4]) -> bool {
        let Some(index) = self.index(x, y) else {
            return false;
        };
        let Some(pixel) = self.pixels.get_mut(index..index + CHANNELS) else {
            return false;
        };
        pixel.copy_from_slice(&color);
        true
    }

    /// Blend a straight-alpha source pixel over the destination.
    ///
    /// Returns `false` when the coordinate is outside.
    pub fn blend_pixel(&mut self, x: u32, y: u32, source: [u8; 4]) -> bool {
        let Some(destination) = self.pixel(x, y) else {
            return false;
        };
        let blended = blend_straight(source, destination);
        self.set_pixel(x, y, blended)
    }

    /// Crop a rectangle from the raster.
    pub fn crop(&self, x: u32, y: u32, width: u32, height: u32) -> Result<Self, RasterError> {
        if width == 0 || height == 0 {
            return Err(RasterError::InvalidCrop {
                x,
                y,
                width,
                height,
            });
        }
        let right = x.checked_add(width).ok_or(RasterError::InvalidCrop {
            x,
            y,
            width,
            height,
        })?;
        let bottom = y.checked_add(height).ok_or(RasterError::InvalidCrop {
            x,
            y,
            width,
            height,
        })?;
        if right > self.width || bottom > self.height {
            return Err(RasterError::InvalidCrop {
                x,
                y,
                width,
                height,
            });
        }

        let mut pixels = Vec::with_capacity(expected_len(width, height)?);
        for row in y..bottom {
            let start = self.index(x, row).ok_or(RasterError::InvalidCrop {
                x,
                y,
                width,
                height,
            })?;
            let end = start + width as usize * CHANNELS;
            pixels.extend_from_slice(&self.pixels[start..end]);
        }
        Self::new(width, height, pixels)
    }

    /// Nearest-neighbor scale. Good for integer upscales and pixel art.
    pub fn scale_nearest(&self, width: u32, height: u32) -> Result<Self, RasterError> {
        if width == 0 || height == 0 {
            return Err(RasterError::InvalidDimensions);
        }
        let mut pixels = Vec::with_capacity(expected_len(width, height)?);
        for y in 0..height {
            let source_y = (y as u64 * self.height as u64 / height as u64) as u32;
            for x in 0..width {
                let source_x = (x as u64 * self.width as u64 / width as u64) as u32;
                let pixel = self.pixel(source_x, source_y).unwrap_or([0, 0, 0, 0]);
                pixels.extend_from_slice(&pixel);
            }
        }
        Self::new(width, height, pixels)
    }

    /// Triangle-filtered scale. Good for non-integer scales.
    pub fn scale_triangle(&self, width: u32, height: u32) -> Result<Self, RasterError> {
        if width == 0 || height == 0 {
            return Err(RasterError::InvalidDimensions);
        }
        let image = self.to_rgba_image().ok_or(RasterError::InvalidDimensions)?;
        let resized = imageops::resize(&image, width, height, imageops::FilterType::Triangle);
        Self::from_rgba_image(resized)
    }

    /// Convert to an `image::RgbaImage`.
    #[must_use]
    pub fn to_rgba_image(&self) -> Option<RgbaImage> {
        RgbaImage::from_raw(self.width, self.height, self.pixels.clone())
    }

    /// Take ownership of an `image::RgbaImage`.
    pub fn from_rgba_image(image: RgbaImage) -> Result<Self, RasterError> {
        let (width, height) = image.dimensions();
        Self::new(width, height, image.into_raw())
    }
}

/// Blend a straight-alpha source over a straight-alpha destination.
///
/// The output alpha is `sa + da * (1 - sa)`. The output color is weighted by
/// the source and destination alpha, then divided by the output alpha.
#[must_use]
pub fn blend_straight(source: [u8; 4], destination: [u8; 4]) -> [u8; 4] {
    let sa = u32::from(source[3]);
    let da = u32::from(destination[3]);
    let inverse = 255 - sa;
    let out_alpha = sa + (da * inverse + 127) / 255;
    if out_alpha == 0 {
        return [0, 0, 0, 0];
    }

    let mut output = [0; 4];
    for channel in 0..3 {
        let src = u32::from(source[channel]);
        let dst = u32::from(destination[channel]);
        let weighted = src * sa + (dst * da * inverse + 127) / 255;
        output[channel] = ((weighted + out_alpha / 2) / out_alpha).min(255) as u8;
    }
    output[3] = out_alpha.min(255) as u8;
    output
}

fn expected_len(width: u32, height: u32) -> Result<usize, RasterError> {
    (width as usize)
        .checked_mul(height as usize)
        .and_then(|pixels| pixels.checked_mul(CHANNELS))
        .ok_or(RasterError::InvalidDimensions)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_wrong_buffer_length() {
        let error = Raster::new(2, 2, vec![0; 15]).unwrap_err();
        assert_eq!(
            error,
            RasterError::BufferLength {
                expected: 16,
                actual: 15
            }
        );
    }

    #[test]
    fn rejects_zero_dimensions() {
        assert_eq!(
            Raster::new(0, 2, Vec::new()).unwrap_err(),
            RasterError::InvalidDimensions
        );
    }

    #[test]
    fn indexes_pixels_in_row_major_order() {
        let raster = Raster::filled(3, 2, [1, 2, 3, 4]).unwrap();
        assert_eq!(raster.index(0, 0), Some(0));
        assert_eq!(raster.index(2, 0), Some(8));
        assert_eq!(raster.index(0, 1), Some(12));
        assert_eq!(raster.index(3, 0), None);
        assert_eq!(raster.pixel(2, 1), Some([1, 2, 3, 4]));
    }

    #[test]
    fn transparent_source_leaves_destination_unchanged() {
        let destination = [10, 20, 30, 255];
        assert_eq!(blend_straight([255, 0, 0, 0], destination), destination);
    }

    #[test]
    fn opaque_source_replaces_destination() {
        assert_eq!(
            blend_straight([255, 0, 0, 255], [10, 20, 30, 255]),
            [255, 0, 0, 255]
        );
    }

    #[test]
    fn half_alpha_white_over_black_is_mid_gray() {
        let blended = blend_straight([255, 255, 255, 128], [0, 0, 0, 255]);
        assert_eq!(blended, [128, 128, 128, 255]);
    }

    #[test]
    fn blend_pixel_rejects_out_of_bounds() {
        let mut raster = Raster::filled(1, 1, [0, 0, 0, 255]).unwrap();
        assert!(!raster.blend_pixel(1, 0, [255, 255, 255, 255]));
    }

    #[test]
    fn crop_copies_the_requested_region() {
        let mut raster = Raster::filled(2, 2, [0, 0, 0, 255]).unwrap();
        raster.set_pixel(1, 1, [9, 8, 7, 255]);
        let cropped = raster.crop(1, 1, 1, 1).unwrap();
        assert_eq!(cropped.pixel(0, 0), Some([9, 8, 7, 255]));
    }

    #[test]
    fn crop_rejects_out_of_bounds() {
        let raster = Raster::filled(2, 2, [0, 0, 0, 255]).unwrap();
        assert!(raster.crop(1, 1, 2, 2).is_err());
    }

    #[test]
    fn nearest_upscale_duplicates_pixels() {
        let mut raster = Raster::filled(1, 1, [1, 2, 3, 255]).unwrap();
        raster.set_pixel(0, 0, [1, 2, 3, 255]);
        let scaled = raster.scale_nearest(2, 2).unwrap();
        for y in 0..2 {
            for x in 0..2 {
                assert_eq!(scaled.pixel(x, y), Some([1, 2, 3, 255]));
            }
        }
    }

    #[test]
    fn triangle_scale_preserves_size() {
        let raster = Raster::filled(2, 2, [50, 60, 70, 255]).unwrap();
        let scaled = raster.scale_triangle(4, 4).unwrap();
        assert_eq!((scaled.width(), scaled.height()), (4, 4));
        assert_eq!(scaled.pixels().len(), 64);
    }

    #[test]
    fn image_conversion_rejects_zero_dimensions() {
        let image = RgbaImage::new(0, 1);
        assert_eq!(
            Raster::from_rgba_image(image),
            Err(RasterError::InvalidDimensions)
        );
    }

    #[test]
    fn blend_accounts_for_transparent_destination_alpha() {
        assert_eq!(
            blend_straight([255, 0, 0, 128], [0, 0, 255, 128]),
            [170, 0, 85, 192]
        );
    }
}
