pub(crate) struct AssetPath<'path> {
    path: &'path str,
}

impl<'path> AssetPath<'path> {
    pub(crate) const FINGERPRINTED_PREFIXES: [&'static str; 4] =
        ["main-", "chunk-", "polyfills-", "styles-"];
    pub(crate) const MEDIA_FOLDER: &'static str = "/media/";

    pub(crate) fn new(path: &'path str) -> Self {
        Self { path }
    }

    pub(crate) fn is_fingerprinted(&self) -> bool {
        self.path.starts_with(Self::MEDIA_FOLDER)
            || Self::FINGERPRINTED_PREFIXES
                .iter()
                .any(|prefix| self.file_name().starts_with(prefix))
    }

    pub(crate) fn names_file(&self) -> bool {
        self.file_name().contains('.')
    }

    fn file_name(&self) -> &str {
        self.path.rsplit('/').next().unwrap_or_default()
    }
}
