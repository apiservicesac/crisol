use crisol_hooks::{PdfDocument, PdfPaper};
use crisol_pdf::{PaperMuncherArguments, PipeRequest};

#[test]
fn documents_become_paper_muncher_arguments() {
    let document = PdfDocument {
        body: "<p>Body</p>".to_owned(),
        header: Some("<div>Header</div>".to_owned()),
        footer: Some("<div>Footer</div>".to_owned()),
        paper: PdfPaper::A4,
    };
    assert_eq!(
        PaperMuncherArguments::of(&document).join(" "),
        "--sandboxed --quiet --memory 1GiB --width 210mm --height 297mm \
         --header pipe:/crisol/header.html --header-size 40mm \
         --footer pipe:/crisol/footer.html --footer-size 20mm \
         --margins 0mm 7mm 0mm 7mm pipe:/crisol/body.html --output pipe:/crisol/output.pdf"
    );
    let plain = PdfDocument {
        header: None,
        footer: None,
        ..document
    };
    assert_eq!(
        PaperMuncherArguments::of(&plain).join(" "),
        "--sandboxed --quiet --memory 1GiB --width 210mm --height 297mm \
         --margins 40mm 7mm 20mm 7mm pipe:/crisol/body.html --output pipe:/crisol/output.pdf"
    );
}

#[tokio::test]
async fn pipe_requests_are_read_with_limits() {
    let mut input: &[u8] = b"GET /crisol/body.html HTTP/1.1\r\nUser-Agent: Paper-Muncher\r\nHost: \r\n\r\nPUT /crisol/output.pdf HTTP/1.1\r\nContent-Length: 8\r\n\r\n%PDF-2.0";
    let get = PipeRequest::read(&mut input, 100).await.unwrap().unwrap();
    assert_eq!(
        (get.method.as_str(), get.target.as_str()),
        ("GET", "/crisol/body.html")
    );
    assert!(get.body.is_empty());
    let put = PipeRequest::read(&mut input, 100).await.unwrap().unwrap();
    assert_eq!(put.body, b"%PDF-2.0");
    assert_eq!(PipeRequest::read(&mut input, 100).await.unwrap(), None);

    let mut large: &[u8] = b"PUT /crisol/output.pdf HTTP/1.1\r\nContent-Length: 101\r\n\r\n";
    let error = PipeRequest::read(&mut large, 100)
        .await
        .unwrap_err()
        .to_string();
    assert!(error.contains("larger than 100 bytes"), "{error}");
    let mut cut: &[u8] = b"GET /crisol/body.html HTTP/1.1\r\n";
    assert!(PipeRequest::read(&mut cut, 100).await.is_err());
}
