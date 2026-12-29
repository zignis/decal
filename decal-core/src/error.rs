//! Errors raised when rendering a scene.

use crate::primitives::Size;
use png::EncodingError;
use thiserror::Error;

/// The error that may occur during vectorization of a scene.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum VectorizeError {
    /// The scene has no nodes.
    #[error("cannot vectorize an empty scene")]
    EmptyScene,
    /// The scene has zero width or height.
    #[error("scene does not have a valid size")]
    InvalidSize,
    /// Writing to the output buffer failed.
    #[error("failed to write to the output stream")]
    Write(#[from] std::fmt::Error),
    /// Vectorizing a text node failed.
    #[error("failed to vectorize text")]
    TextVectorize(#[from] TextVectorizeError),
}

/// The error that may occur during rasterization of a scene.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum RasterizeError {
    /// Vectorizing the scene failed.
    #[error("failed to vectorize")]
    Vectorize(#[from] VectorizeError),
    /// Writing to the output buffer failed.
    #[error("failed to write to the output stream")]
    Write(#[from] std::fmt::Error),
    /// The image is larger than [`RasterizeOptions::max_size`].
    ///
    /// [`RasterizeOptions::max_size`]: crate::layout::RasterizeOptions::max_size
    #[error("image of {}x{} pixels exceeds the maximum size", .size.width, .size.height)]
    TooLarge {
        /// The size of the image in pixels.
        size: Size<u32>,
    },
    /// Parsing the SVG failed.
    #[error("failed to parse svg")]
    Parse(#[from] usvg::Error),
    /// The pixmap could not be created for the scene.
    #[error("failed to allocate pixmap")]
    PixmapAlloc,
}

/// Errors that can occur while vectorizing text nodes.
#[derive(Error, Debug)]
#[non_exhaustive]
pub enum TextVectorizeError {
    /// Writing to the output buffer failed.
    #[error("failed to write to the output stream")]
    Write(#[from] std::fmt::Error),
    /// Encoding an emoji bitmap as PNG failed.
    #[error("failed to encode emoji image")]
    EncodeEmoji(#[from] EncodingError),
}
