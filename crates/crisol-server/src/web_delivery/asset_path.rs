/// A path under the web client's directory, read for how it is served.
pub(crate) struct AssetPath<'path> {
    path: &'path str,
}

impl<'path> AssetPath<'path> {
    /// Name prefixes of the build's files whose name carries a hash of
    /// their content: a new build gives them a new name.
    pub(crate) const FINGERPRINTED_PREFIXES: [&'static str; 4] =
        ["main-", "chunk-", "polyfills-", "styles-"];
    /// The build's folder of fonts and images, all named after their content.
    pub(crate) const MEDIA_FOLDER: &'static str = "/media/";

    pub(crate) fn new(path: &'path str) -> Self {
        Self { path }
    }

    /// Named after its content, so it never changes and can be kept a year.
    pub(crate) fn is_fingerprinted(&self) -> bool {
        self.path.starts_with(Self::MEDIA_FOLDER)
            || Self::FINGERPRINTED_PREFIXES
                .iter()
                .any(|prefix| self.file_name().starts_with(prefix))
    }

    /// Asks for a file (it has an extension) rather than for a screen of the
    /// client: a missing file is not found, a screen is the client's page.
    pub(crate) fn names_file(&self) -> bool {
        self.file_name().contains('.')
    }

    fn file_name(&self) -> &str {
        self.path.rsplit('/').next().unwrap_or_default()
    }
}
