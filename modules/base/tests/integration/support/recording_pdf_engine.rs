use std::sync::Mutex;

use crisol_core::BoxFuture;
use crisol_orm::{OrmError, PdfDocument, PdfEngine};
use lopdf::content::{Content, Operation};
use lopdf::{Document, Object, Stream, dictionary};

/// A PDF engine for tests: keeps the documents it is given and answers a
/// one-page PDF for each.
#[derive(Default)]
pub(crate) struct RecordingPdfEngine {
    pub documents: Mutex<Vec<PdfDocument>>,
}

impl RecordingPdfEngine {
    pub(crate) fn rendered(&self) -> Vec<PdfDocument> {
        self.documents.lock().unwrap().clone()
    }

    fn one_page() -> Vec<u8> {
        let mut document = Document::with_version("1.5");
        let pages_id = document.new_object_id();
        let content = Content {
            operations: vec![Operation::new("BT", vec![]), Operation::new("ET", vec![])],
        };
        let content_id =
            document.add_object(Stream::new(dictionary! {}, content.encode().unwrap()));
        let page_id = document.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "Contents" => content_id,
        });
        document.objects.insert(
            pages_id,
            Object::Dictionary(dictionary! {
                "Type" => "Pages",
                "Kids" => vec![page_id.into()],
                "Count" => 1,
                "MediaBox" => vec![0.into(), 0.into(), 595.into(), 842.into()],
            }),
        );
        let catalog_id = document.add_object(dictionary! {
            "Type" => "Catalog",
            "Pages" => pages_id,
        });
        document.trailer.set("Root", catalog_id);
        let mut output = Vec::new();
        document.save_to(&mut output).unwrap();
        output
    }
}

impl PdfEngine for RecordingPdfEngine {
    fn name(&self) -> &str {
        "recording"
    }

    fn render<'a>(&'a self, document: &'a PdfDocument) -> BoxFuture<'a, Result<Vec<u8>, OrmError>> {
        Box::pin(async move {
            self.documents.lock().unwrap().push(document.clone());
            Ok(Self::one_page())
        })
    }
}
