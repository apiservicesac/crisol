/// Detects the MIME type of a content from its first bytes, never from what
/// the client claims. The file name only refines generic results (an Office
/// 97 container, plain text) and can never turn a content into a type the
/// browser would run, such as HTML or SVG.
pub struct MimeSniffer;

impl MimeSniffer {
    pub(crate) const OCTET_STREAM: &'static str = "application/octet-stream";
    pub const PLAIN_TEXT: &'static str = "text/plain";
    pub const PNG: &'static str = "image/png";
    pub(crate) const JPEG: &'static str = "image/jpeg";
    pub(crate) const GIF: &'static str = "image/gif";
    pub(crate) const WEBP: &'static str = "image/webp";
    pub const SVG: &'static str = "image/svg+xml";
    pub const HTML: &'static str = "text/html";
    pub const XML: &'static str = "application/xml";
    pub const PDF: &'static str = "application/pdf";
    pub(crate) const ZIP: &'static str = "application/zip";
    pub(crate) const OLE_STORAGE: &'static str = "application/x-ole-storage";

    /// Bytes of the beginning of a content looked at to recognize text formats.
    pub(crate) const TEXT_PROBE_BYTES: usize = 1024;

    /// Fixed signatures at the start of the content.
    const SIGNATURES: &'static [(&'static [u8], &'static str)] = &[
        (b"\x89PNG\r\n\x1a\n", Self::PNG),
        (b"\xff\xd8\xff", Self::JPEG),
        (b"GIF87a", Self::GIF),
        (b"GIF89a", Self::GIF),
        (b"%PDF-", Self::PDF),
        (b"\x00\x00\x01\x00", "image/x-icon"),
        (b"II*\x00", "image/tiff"),
        (b"MM\x00*", "image/tiff"),
        (b"BM", "image/bmp"),
        (b"\x1f\x8b", "application/gzip"),
        (b"7z\xbc\xaf\x27\x1c", "application/x-7z-compressed"),
        (b"Rar!\x1a\x07", "application/vnd.rar"),
        (b"ID3", "audio/mpeg"),
        (b"OggS", "application/ogg"),
        (b"{\\rtf", "application/rtf"),
        (b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1", Self::OLE_STORAGE),
        (b"PK\x03\x04", Self::ZIP),
    ];

    /// Formats stored in a ZIP container, recognized by the entries it starts with.
    const ZIP_FORMATS: &'static [(&'static [u8], &'static str)] = &[
        (
            b"word/",
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        ),
        (
            b"xl/",
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        ),
        (
            b"ppt/",
            "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        ),
        (
            b"mimetypeapplication/vnd.oasis.opendocument.text",
            "application/vnd.oasis.opendocument.text",
        ),
        (
            b"mimetypeapplication/vnd.oasis.opendocument.spreadsheet",
            "application/vnd.oasis.opendocument.spreadsheet",
        ),
        (
            b"mimetypeapplication/vnd.oasis.opendocument.presentation",
            "application/vnd.oasis.opendocument.presentation",
        ),
    ];

    /// Extensions that name a precise type for an Office 97 container.
    const OLE_EXTENSIONS: &'static [(&'static str, &'static str)] = &[
        ("doc", "application/msword"),
        ("xls", "application/vnd.ms-excel"),
        ("ppt", "application/vnd.ms-powerpoint"),
        ("msg", "application/vnd.ms-outlook"),
    ];

    /// Extensions that name a precise type for plain text; none of them runs in a browser.
    const TEXT_EXTENSIONS: &'static [(&'static str, &'static str)] = &[
        ("csv", "text/csv"),
        ("tsv", "text/tab-separated-values"),
        ("md", "text/markdown"),
        ("json", "application/json"),
        ("ics", "text/calendar"),
        ("vcf", "text/vcard"),
    ];

    /// The MIME type of `content`; `file_name` only refines a generic result.
    pub fn detect(content: &[u8], file_name: Option<&str>) -> &'static str {
        let extension = file_name.and_then(Self::extension);
        if let Some(mimetype) = Self::container(content) {
            return mimetype;
        }
        let signed = Self::SIGNATURES
            .iter()
            .find(|(signature, _)| content.starts_with(signature))
            .map(|(_, mimetype)| *mimetype);
        match signed {
            Some(Self::ZIP) => Self::zip_format(content),
            Some(Self::OLE_STORAGE) => {
                Self::by_extension(Self::OLE_EXTENSIONS, extension).unwrap_or(Self::OLE_STORAGE)
            }
            Some(mimetype) => mimetype,
            None => match Self::text_format(content) {
                Some(Self::PLAIN_TEXT) => {
                    Self::by_extension(Self::TEXT_EXTENSIONS, extension).unwrap_or(Self::PLAIN_TEXT)
                }
                Some(mimetype) => mimetype,
                None => Self::OCTET_STREAM,
            },
        }
    }

    /// Whether a browser would run scripts found in a content of this type
    /// (HTML, SVG and other XML): such contents are served as downloads.
    pub fn runs_in_browser(mimetype: &str) -> bool {
        mimetype.contains("ht")
            || (mimetype.contains("xml") && !mimetype.starts_with("application/vnd.openxmlformats"))
            || mimetype.contains("javascript")
    }

    /// RIFF and ISO media containers, recognized by the brand after the size.
    fn container(content: &[u8]) -> Option<&'static str> {
        let brand = content.get(8..12)?;
        if content.starts_with(b"RIFF") {
            return match brand {
                b"WEBP" => Some(Self::WEBP),
                b"WAVE" => Some("audio/wav"),
                b"AVI " => Some("video/x-msvideo"),
                _ => None,
            };
        }
        if content.get(4..8) == Some(b"ftyp") {
            return match brand {
                b"qt  " => Some("video/quicktime"),
                b"heic" | b"heix" => Some("image/heic"),
                b"avif" => Some("image/avif"),
                b"M4A " => Some("audio/mp4"),
                _ => Some("video/mp4"),
            };
        }
        None
    }

    fn zip_format(content: &[u8]) -> &'static str {
        let entries = &content[..content.len().min(Self::TEXT_PROBE_BYTES * 4)];
        Self::ZIP_FORMATS
            .iter()
            .find(|(marker, _)| {
                entries
                    .windows(marker.len())
                    .any(|window| window == *marker)
            })
            .map_or(Self::ZIP, |(_, mimetype)| *mimetype)
    }

    /// Text without NUL bytes in its first kilobyte: SVG, HTML, XML or plain text.
    fn text_format(content: &[u8]) -> Option<&'static str> {
        let probe = &content[..content.len().min(Self::TEXT_PROBE_BYTES)];
        if probe.is_empty() || probe.contains(&0) {
            return None;
        }
        let text = match std::str::from_utf8(probe) {
            Ok(text) => text,
            Err(error) if error.valid_up_to() + 4 >= probe.len() => {
                std::str::from_utf8(&probe[..error.valid_up_to()]).ok()?
            }
            Err(_) => return None,
        };
        let lowered = text
            .trim_start_matches('\u{feff}')
            .trim_start()
            .to_ascii_lowercase();
        if lowered.contains("<svg") {
            Some(Self::SVG)
        } else if lowered.starts_with("<!doctype html")
            || lowered.starts_with("<html")
            || lowered.contains("<script")
        {
            Some(Self::HTML)
        } else if lowered.starts_with("<?xml") {
            Some(Self::XML)
        } else {
            Some(Self::PLAIN_TEXT)
        }
    }

    fn extension(file_name: &str) -> Option<String> {
        let (_, extension) = file_name.rsplit_once('.')?;
        Some(extension.to_ascii_lowercase())
    }

    fn by_extension(
        table: &[(&'static str, &'static str)],
        extension: Option<String>,
    ) -> Option<&'static str> {
        let extension = extension?;
        table
            .iter()
            .find(|(known, _)| *known == extension)
            .map(|(_, mimetype)| *mimetype)
    }
}
