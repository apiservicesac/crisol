use std::any::{Any, TypeId};
use std::collections::HashMap;

#[derive(Default)]
pub(crate) struct ModuleServices {
    entries: HashMap<TypeId, Box<dyn Any + Send + Sync>>,
}

impl ModuleServices {
    pub(crate) fn provide<T: Any + Send + Sync>(&mut self, service: T) {
        self.entries.insert(TypeId::of::<T>(), Box::new(service));
    }

    pub(crate) fn contribute<T: Any + Send + Sync>(&mut self, item: T) {
        let entry = self
            .entries
            .entry(TypeId::of::<Vec<T>>())
            .or_insert_with(|| Box::new(Vec::<T>::new()));
        if let Some(items) = entry.downcast_mut::<Vec<T>>() {
            items.push(item);
        }
    }

    pub(crate) fn get<T: Any>(&self) -> Option<&T> {
        self.entries.get(&TypeId::of::<T>())?.downcast_ref::<T>()
    }

    pub(crate) fn all<T: Any>(&self) -> &[T] {
        self.get::<Vec<T>>().map_or(&[], Vec::as_slice)
    }
}
