use std::io::Cursor;
use std::sync::OnceLock;

use crisol_core::CodeTerm;
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{
    DynamicImage, ImageDecoder, ImageError, ImageFormat, ImageReader, Limits, metadata::Orientation,
};
use tokio::sync::Semaphore;

use super::MimeSniffer;
use crate::TransportError;

pub struct ImageProcessor {
    original: Vec<u8>,
    format: ImageFormat,
    image: DynamicImage,
    reoriented: bool,
}

impl ImageProcessor {
    pub(crate) const MAX_PIXELS: u64 = 50_000_000;
    pub(crate) const MAX_DECODE_BYTES: u64 = Self::MAX_PIXELS * 4;
    pub const MAX_CONCURRENT_PER_CORE: usize = 1;
    pub(crate) const JPEG_QUALITY: u8 = 95;

    pub const NOT_AN_IMAGE: CodeTerm = CodeTerm::new(
        "base",
        "This file is not an image Crisol accepts: use a PNG, JPEG, GIF or WebP image.",
        file!(),
    );
    pub const TOO_MANY_PIXELS: CodeTerm = CodeTerm::new(
        "base",
        "This image is too large (above 50 megapixels): reduce its size.",
        file!(),
    );
    pub const MESSAGES: [CodeTerm; 2] = [Self::NOT_AN_IMAGE, Self::TOO_MANY_PIXELS];

    pub fn open(content: &[u8]) -> Result<Self, TransportError> {
        let format = match MimeSniffer::detect(content, None) {
            MimeSniffer::PNG => ImageFormat::Png,
            MimeSniffer::JPEG => ImageFormat::Jpeg,
            MimeSniffer::GIF => ImageFormat::Gif,
            MimeSniffer::WEBP => ImageFormat::WebP,
            _ => return Err(Self::refusal(Self::NOT_AN_IMAGE)),
        };
        let mut probe = ImageReader::with_format(Cursor::new(content), format);
        probe.no_limits();
        let (width, height) = probe
            .into_dimensions()
            .map_err(|_| Self::refusal(Self::NOT_AN_IMAGE))?;
        if u64::from(width) * u64::from(height) > Self::MAX_PIXELS {
            return Err(Self::refusal(Self::TOO_MANY_PIXELS));
        }
        let mut reader = ImageReader::with_format(Cursor::new(content), format);
        let mut limits = Limits::default();
        limits.max_alloc = Some(Self::MAX_DECODE_BYTES);
        reader.limits(limits);
        let mut decoder = reader.into_decoder().map_err(Self::decoding_refusal)?;
        let orientation = decoder.orientation().unwrap_or(Orientation::NoTransforms);
        let mut image = DynamicImage::from_decoder(decoder).map_err(Self::decoding_refusal)?;
        image.apply_orientation(orientation);
        Ok(Self {
            original: content.to_vec(),
            format,
            image,
            reoriented: orientation != Orientation::NoTransforms,
        })
    }

    pub async fn fit_many(
        content: Vec<u8>,
        bounds: Vec<(u32, u32)>,
    ) -> Result<(&'static str, Vec<Vec<u8>>), TransportError> {
        let _permit = Self::permits()
            .acquire()
            .await
            .map_err(|error| TransportError::Image(error.to_string()))?;
        tokio::task::spawn_blocking(move || {
            let image = Self::open(&content)?;
            let copies = bounds
                .iter()
                .map(|(max_width, max_height)| image.fit(*max_width, *max_height))
                .collect::<Result<Vec<_>, _>>()?;
            Ok((image.mimetype(), copies))
        })
        .await
        .map_err(|error| TransportError::Image(format!("cannot process an image: {error}")))?
    }

    fn permits() -> &'static Semaphore {
        static PERMITS: OnceLock<Semaphore> = OnceLock::new();
        PERMITS.get_or_init(|| {
            let cores = std::thread::available_parallelism().map_or(1, usize::from);
            Semaphore::new(cores * Self::MAX_CONCURRENT_PER_CORE)
        })
    }

    pub fn width(&self) -> u32 {
        self.image.width()
    }

    pub fn height(&self) -> u32 {
        self.image.height()
    }

    pub fn mimetype(&self) -> &'static str {
        self.format.to_mime_type()
    }

    pub fn fit(&self, max_width: u32, max_height: u32) -> Result<Vec<u8>, TransportError> {
        let bound = |limit: u32| if limit == 0 { u32::MAX } else { limit };
        let (max_width, max_height) = (bound(max_width), bound(max_height));
        let fits = self.width() <= max_width && self.height() <= max_height;
        if fits && !self.reoriented {
            return Ok(self.original.clone());
        }
        let scaled = if fits {
            self.image.clone()
        } else {
            self.image
                .resize(max_width, max_height, FilterType::Lanczos3)
        };
        self.encode(&scaled)
    }

    fn encode(&self, image: &DynamicImage) -> Result<Vec<u8>, TransportError> {
        let mut output = Cursor::new(Vec::new());
        let encoded = match self.format {
            ImageFormat::Jpeg => image
                .to_rgb8()
                .write_with_encoder(JpegEncoder::new_with_quality(
                    &mut output,
                    Self::JPEG_QUALITY,
                )),
            ImageFormat::WebP => image.to_rgba8().write_to(&mut output, ImageFormat::WebP),
            format => image.write_to(&mut output, format),
        };
        encoded
            .map_err(|error| TransportError::Image(format!("cannot encode an image: {error}")))?;
        Ok(output.into_inner())
    }

    fn decoding_refusal(error: ImageError) -> TransportError {
        match error {
            ImageError::Limits(_) => Self::refusal(Self::TOO_MANY_PIXELS),
            _ => Self::refusal(Self::NOT_AN_IMAGE),
        }
    }

    fn refusal(term: CodeTerm) -> TransportError {
        TransportError::Refused(term)
    }
}
