use crisol_hooks::PdfDocument;

pub struct PaperMuncherArguments;

impl PaperMuncherArguments {
    pub const BODY: &'static str = "/crisol/body.html";
    pub const HEADER: &'static str = "/crisol/header.html";
    pub(crate) const FOOTER: &'static str = "/crisol/footer.html";
    pub(crate) const OUTPUT: &'static str = "/crisol/output.pdf";
    pub(crate) const MEMORY_LIMIT: &'static str = "1GiB";

    pub fn of(document: &PdfDocument) -> Vec<String> {
        let paper = &document.paper;
        let millimetres = |value: f64| format!("{value}mm");
        let mut arguments = vec![
            "--sandboxed".to_owned(),
            "--quiet".to_owned(),
            "--memory".to_owned(),
            Self::MEMORY_LIMIT.to_owned(),
            "--width".to_owned(),
            millimetres(paper.width),
            "--height".to_owned(),
            millimetres(paper.height),
        ];
        let mut margin_top = paper.margin_top;
        let mut margin_bottom = paper.margin_bottom;
        if document.header.is_some() {
            arguments.extend(Self::decoration("header", paper.margin_top, Self::HEADER));
            margin_top = 0.0;
        }
        if document.footer.is_some() {
            arguments.extend(Self::decoration(
                "footer",
                paper.margin_bottom,
                Self::FOOTER,
            ));
            margin_bottom = 0.0;
        }
        arguments.extend([
            "--margins".to_owned(),
            [
                margin_top,
                paper.margin_right,
                margin_bottom,
                paper.margin_left,
            ]
            .map(millimetres)
            .join(" "),
            Self::address(Self::BODY),
            "--output".to_owned(),
            Self::address(Self::OUTPUT),
        ]);
        arguments
    }

    // Must come before the body to apply to it.
    fn decoration(name: &str, size: f64, path: &str) -> [String; 4] {
        [
            format!("--{name}"),
            Self::address(path),
            format!("--{name}-size"),
            format!("{size}mm"),
        ]
    }

    pub fn address(path: &str) -> String {
        format!("pipe:{path}")
    }
}
