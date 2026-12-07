use crisol_transport::MimeSniffer;

#[test]
fn images_are_recognized_by_their_signature() {
    assert_eq!(
        MimeSniffer::detect(b"\x89PNG\r\n\x1a\n rest", None),
        "image/png"
    );
    assert_eq!(
        MimeSniffer::detect(b"\xff\xd8\xff\xe0 jfif", None),
        "image/jpeg"
    );
    assert_eq!(MimeSniffer::detect(b"GIF89a....", None), "image/gif");
    assert_eq!(
        MimeSniffer::detect(b"RIFF\x10\x00\x00\x00WEBPVP8 ", None),
        "image/webp"
    );
    assert_eq!(
        MimeSniffer::detect(b"%PDF-1.7 ...", None),
        "application/pdf"
    );
}

#[test]
fn the_client_name_never_decides_the_type() {
    assert_eq!(
        MimeSniffer::detect(b"%PDF-1.7", Some("photo.png")),
        "application/pdf"
    );
    assert_eq!(
        MimeSniffer::detect(b"\x89PNG\r\n\x1a\n", Some("page.html")),
        "image/png"
    );
    assert_eq!(
        MimeSniffer::detect(b"hello", Some("page.html")),
        "text/plain"
    );
    assert_eq!(
        MimeSniffer::detect(b"\x00\x01\x02", Some("a.txt")),
        "application/octet-stream"
    );
}

#[test]
fn text_formats_are_recognized_from_the_content() {
    assert_eq!(
        MimeSniffer::detect(b"<?xml version=\"1.0\"?><svg xmlns=\"...\"/>", None),
        "image/svg+xml"
    );
    assert_eq!(
        MimeSniffer::detect(b"  <!DOCTYPE html><html>", Some("a.txt")),
        "text/html"
    );
    assert_eq!(
        MimeSniffer::detect(b"<?xml version=\"1.0\"?><a/>", None),
        "application/xml"
    );
    assert_eq!(
        MimeSniffer::detect(b"a,b\n1,2\n", Some("data.CSV")),
        "text/csv"
    );
    assert_eq!(
        MimeSniffer::detect("Año,mes".as_bytes(), None),
        "text/plain"
    );
}

#[test]
fn containers_are_told_apart() {
    let mut docx = b"PK\x03\x04".to_vec();
    docx.extend_from_slice(b"\x14\x00\x06\x00[Content_Types].xml....word/document.xml");
    assert_eq!(
        MimeSniffer::detect(&docx, None),
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
    );
    assert_eq!(
        MimeSniffer::detect(b"PK\x03\x04plain zip", None),
        "application/zip"
    );
    let ole = b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1 content";
    assert_eq!(
        MimeSniffer::detect(ole, Some("report.xls")),
        "application/vnd.ms-excel"
    );
    assert_eq!(MimeSniffer::detect(ole, None), "application/x-ole-storage");
}

#[test]
fn active_contents_are_flagged() {
    for mimetype in [
        "text/html",
        "image/svg+xml",
        "application/xml",
        "text/javascript",
    ] {
        assert!(MimeSniffer::runs_in_browser(mimetype), "{mimetype}");
    }
    for mimetype in [
        "image/png",
        "application/pdf",
        "text/plain",
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    ] {
        assert!(!MimeSniffer::runs_in_browser(mimetype), "{mimetype}");
    }
}
