use std::io::Cursor;

use crisol_core::CrisolError;
use crisol_orm::{ImageProcessor, OrmError};
use image::{DynamicImage, ImageFormat, RgbaImage};

fn encoded(width: u32, height: u32, format: ImageFormat) -> Vec<u8> {
    let image = DynamicImage::ImageRgba8(RgbaImage::from_pixel(
        width,
        height,
        image::Rgba([200, 30, 30, 255]),
    ));
    let mut output = Cursor::new(Vec::new());
    match format {
        ImageFormat::Jpeg => image.to_rgb8().write_to(&mut output, format).unwrap(),
        _ => image.write_to(&mut output, format).unwrap(),
    }
    output.into_inner()
}

fn dimensions(content: &[u8]) -> (u32, u32) {
    let image = image::load_from_memory(content).unwrap();
    (image.width(), image.height())
}

#[test]
fn images_shrink_to_fit_keeping_their_aspect_ratio() {
    let wide = encoded(400, 200, ImageFormat::Png);
    let processor = ImageProcessor::open(&wide).unwrap();
    assert_eq!((processor.width(), processor.height()), (400, 200));
    assert_eq!(processor.mimetype(), "image/png");
    let thumbnail = processor.fit(128, 128).unwrap();
    assert_eq!(dimensions(&thumbnail), (128, 64));
    let tall = processor.fit(0, 100).unwrap();
    assert_eq!(dimensions(&tall), (200, 100));
}

#[test]
fn small_images_are_kept_as_they_are() {
    let small = encoded(64, 32, ImageFormat::Jpeg);
    let processor = ImageProcessor::open(&small).unwrap();
    assert_eq!(processor.fit(128, 128).unwrap(), small);
    assert_eq!(processor.fit(0, 0).unwrap(), small);
}

#[test]
fn every_accepted_format_keeps_its_format() {
    for (format, mimetype) in [
        (ImageFormat::Png, "image/png"),
        (ImageFormat::Jpeg, "image/jpeg"),
        (ImageFormat::Gif, "image/gif"),
        (ImageFormat::WebP, "image/webp"),
    ] {
        let processor = ImageProcessor::open(&encoded(300, 300, format)).unwrap();
        assert_eq!(processor.mimetype(), mimetype);
        let scaled = processor.fit(100, 100).unwrap();
        assert_eq!(image::guess_format(&scaled).unwrap(), format);
        assert_eq!(dimensions(&scaled), (100, 100));
    }
}

#[test]
fn anything_but_an_accepted_image_is_refused() {
    let svg = br#"<svg xmlns="http://www.w3.org/2000/svg"><script>alert(1)</script></svg>"#;
    for content in [
        &svg[..],
        b"%PDF-1.7",
        b"\x89PNG\r\n\x1a\nbroken",
        b"BM bitmap",
    ] {
        let error = ImageProcessor::open(content).err().unwrap();
        assert!(
            matches!(&error, OrmError::Core(CrisolError::Validation(message)) if message == ImageProcessor::NOT_AN_IMAGE.source),
            "{error:?}"
        );
    }
}

#[test]
fn huge_images_are_refused_before_decoding() {
    let mut header = b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR".to_vec();
    header.extend_from_slice(&20_000u32.to_be_bytes());
    header.extend_from_slice(&20_000u32.to_be_bytes());
    header.extend_from_slice(&[8, 6, 0, 0, 0]);
    header.extend_from_slice(&crc32(&header[12..]).to_be_bytes());
    header.extend_from_slice(b"\x00\x00\x00\x00IDAT");
    header.extend_from_slice(&crc32(b"IDAT").to_be_bytes());
    let error = ImageProcessor::open(&header).err().unwrap();
    assert!(
        matches!(&error, OrmError::Core(CrisolError::Validation(message)) if message == ImageProcessor::TOO_MANY_PIXELS.source),
        "{error:?}"
    );
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for byte in bytes {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xedb8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

#[tokio::test]
async fn images_are_processed_on_the_blocking_pool_one_per_core() {
    let wide = encoded(400, 200, ImageFormat::Png);
    let processed: Vec<_> = (0..8)
        .map(|_| ImageProcessor::fit_many(wide.clone(), vec![(100, 100), (0, 0)]))
        .collect();
    for result in processed {
        let (mimetype, copies) = result.await.unwrap();
        assert_eq!(mimetype, "image/png");
        assert_eq!(dimensions(&copies[0]), (100, 50));
        assert_eq!(copies[1], wide, "an image that fits is kept as it is");
    }
    assert!(matches!(
        ImageProcessor::fit_many(b"not an image".to_vec(), Vec::new()).await,
        Err(OrmError::Core(CrisolError::Validation(_)))
    ));
}
