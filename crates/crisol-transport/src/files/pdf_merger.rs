use crate::TransportError;
use lopdf::{Document, Object, ObjectId};

/// Joins PDFs into one, their pages in order, as Odoo does when several
/// records print together.
pub struct PdfMerger;

impl PdfMerger {
    /// Page attributes a page may take from its parent `Pages` node.
    const INHERITED: [&'static [u8]; 4] = [b"Resources", b"MediaBox", b"CropBox", b"Rotate"];

    pub fn merge(documents: &[Vec<u8>]) -> Result<Vec<u8>, TransportError> {
        match documents {
            [] => return Err(Self::error("there is no document to print")),
            [single] => return Ok(single.clone()),
            _ => {}
        }
        let mut merged = Document::load_mem(&documents[0]).map_err(Self::lopdf)?;
        let pages_id = merged
            .catalog()
            .and_then(|catalog| catalog.get(b"Pages"))
            .and_then(Object::as_reference)
            .map_err(Self::lopdf)?;
        for content in &documents[1..] {
            let mut next = Document::load_mem(content).map_err(Self::lopdf)?;
            next.renumber_objects_with(merged.max_id + 1);
            let page_ids: Vec<ObjectId> = next.get_pages().into_values().collect();
            for page_id in &page_ids {
                Self::take_inherited_attributes(&mut next, *page_id)?;
            }
            merged.max_id = next.max_id;
            merged.objects.extend(next.objects);
            for page_id in &page_ids {
                merged
                    .get_object_mut(*page_id)
                    .and_then(Object::as_dict_mut)
                    .map_err(Self::lopdf)?
                    .set("Parent", pages_id);
            }
            let pages = merged
                .get_object_mut(pages_id)
                .and_then(Object::as_dict_mut)
                .map_err(Self::lopdf)?;
            let count = pages.get(b"Count").and_then(Object::as_i64).unwrap_or(0);
            pages.set("Count", count + page_ids.len() as i64);
            let kids = pages
                .get_mut(b"Kids")
                .and_then(Object::as_array_mut)
                .map_err(Self::lopdf)?;
            kids.extend(page_ids.iter().map(|page_id| Object::Reference(*page_id)));
        }
        merged.prune_objects();
        let mut output = Vec::new();
        merged
            .save_to(&mut output)
            .map_err(|error| Self::error(&error.to_string()))?;
        Ok(output)
    }

    /// Copies onto the page what it inherited from its old parent, which it leaves.
    fn take_inherited_attributes(
        document: &mut Document,
        page_id: ObjectId,
    ) -> Result<(), TransportError> {
        let page = document
            .get_object(page_id)
            .and_then(Object::as_dict)
            .map_err(Self::lopdf)?;
        let Ok(parent_id) = page.get(b"Parent").and_then(Object::as_reference) else {
            return Ok(());
        };
        let missing: Vec<&[u8]> = Self::INHERITED
            .into_iter()
            .filter(|key| !page.has(key))
            .collect();
        let Ok(parent) = document.get_object(parent_id).and_then(Object::as_dict) else {
            return Ok(());
        };
        let inherited: Vec<(Vec<u8>, Object)> = missing
            .into_iter()
            .filter_map(|key| {
                parent
                    .get(key)
                    .ok()
                    .map(|value| (key.to_vec(), value.clone()))
            })
            .collect();
        let page = document
            .get_object_mut(page_id)
            .and_then(Object::as_dict_mut)
            .map_err(Self::lopdf)?;
        for (key, value) in inherited {
            page.set(key, value);
        }
        Ok(())
    }

    fn lopdf(error: lopdf::Error) -> TransportError {
        Self::error(&error.to_string())
    }

    fn error(reason: &str) -> TransportError {
        TransportError::Pdf(format!("cannot join the documents: {reason}"))
    }
}
