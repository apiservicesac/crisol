use std::path::Path;

use crisol_core::{CodeTerm, ExternalIdentifier};
use crisol_loader::{
    AddonsDirectory, DeclarativeModule, PoEntry, PoFile, PoReader, PoReference, PoWriter,
    TranslationExporter, TranslationFileChain,
};
use crisol_module_base::BaseModule;
use crisol_orm::{Module, ModuleTranslationFile, RegistryBuilder};

const SPANISH: &str = r#"# Translation of Crisol.
# This file contains the translation of the following modules:
#	* base
#
msgid ""
msgstr ""
"Project-Id-Version: Crisol\n"
"Language: es\n"
"Content-Type: text/plain; charset=UTF-8\n"

#. module: base
#: model:ir.model.fields,field_description:base.field_res_partner__city
#: model:ir.model.fields,field_description:base.field_res_users__city
#: model_terms:ir.ui.view,arch_db:base.view_partner_form
msgid "City"
msgstr "Ciudad"

#. module: base
#. crisol-python
#: code:crates/crisol-server/src/serialization/value_labeler.rs:0
msgid "Archived contacts "
"are hidden"
msgstr "Los contactos archivados "
"se ocultan"
#. modules: base, l10n_pe
#, python-format
#: model:res.country,name:base.pe selection:res.partner,type
msgctxt "country"
msgid "Say \"hi\"\n"
"to Peru"
msgstr "Di \"hola\"\n"
"al Perú"

#. module: base
#~ msgid "Gone"
#~ msgstr "Ido"

#. module: base
#: model:ir.ui.menu,name:base.menu_contacts
msgid "Untranslated"
msgstr ""
"#;

#[test]
fn reads_entries_with_comments_references_and_escapes() {
    let file = PoReader::read("base/i18n/es.po", SPANISH).unwrap();
    assert!(
        file.metadata
            .contains(&("Language".to_owned(), "es".to_owned()))
    );
    assert_eq!(file.header_comments[0], "Translation of Crisol.");
    assert_eq!(file.entries.len(), 4, "the obsolete entry is skipped");

    let city = &file.entries[0];
    assert_eq!(
        (city.source.as_str(), city.translation.as_str()),
        ("City", "Ciudad")
    );
    assert_eq!(city.modules, ["base"]);
    assert_eq!(
        city.references,
        [
            PoReference::model(
                "ir.model.fields",
                "field_description",
                ExternalIdentifier::from_static("base.field_res_partner__city")
            ),
            PoReference::model(
                "ir.model.fields",
                "field_description",
                ExternalIdentifier::from_static("base.field_res_users__city")
            ),
            PoReference::model_terms(
                "ir.ui.view",
                "arch_db",
                ExternalIdentifier::from_static("base.view_partner_form")
            ),
        ]
    );

    let archived = &file.entries[1];
    assert_eq!(archived.source, "Archived contacts are hidden");
    assert_eq!(archived.translation, "Los contactos archivados se ocultan");
    assert!(archived.has_comment(PoEntry::SERVER_CODE_COMMENT));
    assert!(archived.is_server_code());
    let mut imported = archived.clone();
    imported.comments = vec![PoEntry::IMPORTED_SERVER_CODE_COMMENT.to_owned()];
    assert!(
        imported.is_server_code(),
        "files written by other tools keep their marker"
    );
    assert_eq!(
        archived.references,
        [PoReference::code(
            "crates/crisol-server/src/serialization/value_labeler.rs"
        )]
    );

    let greeting = &file.entries[2];
    assert_eq!(greeting.modules, ["base", "l10n_pe"]);
    assert_eq!(greeting.context.as_deref(), Some("country"));
    assert_eq!(greeting.source, "Say \"hi\"\nto Peru");
    assert_eq!(greeting.translation, "Di \"hola\"\nal Perú");
    assert_eq!(greeting.flags, ["python-format"]);
    assert_eq!(
        greeting.references,
        [PoReference::model(
            "res.country",
            "name",
            ExternalIdentifier::from_static("base.pe")
        )],
        "deprecated `selection:` references are ignored"
    );
    assert!(!file.entries[3].is_translated());
}

#[test]
fn refuses_malformed_files_with_their_line() {
    let error = PoReader::read("x.po", "msgid \"a\"\nmsgstr \"b\nfoo").unwrap_err();
    assert!(error.to_string().starts_with("x.po:2:"), "{error}");
    assert!(PoReader::read("x.po", "msgid \"a\"\nmsgstr[0] \"b\"").is_err());
}

#[test]
fn writes_what_it_reads() {
    let file = PoReader::read("base/i18n/es.po", SPANISH).unwrap();
    let written = PoWriter::write(&file);
    assert!(written.contains(
        "#. module: base\n#: model:ir.model.fields,field_description:base.field_res_partner__city\n"
    ));
    assert!(
        written.contains("#. modules: base, l10n_pe\n#: model:res.country,name:base.pe\n"),
        "{written}"
    );
    assert!(
        written.contains("#: code:crates/crisol-server/src/serialization/value_labeler.rs:0\n")
    );
    assert!(
        written.contains("msgctxt \"country\"\nmsgid \"\"\n\"Say \\\"hi\\\"\\n\"\n\"to Peru\"\n")
    );
    assert_eq!(PoReader::read("again.po", &written).unwrap(), file);
}

#[test]
fn wraps_long_strings_without_breaking_words() {
    let long = "Display format to use for addresses belonging to this country, with %(street)s and %(city)s";
    let file = PoFile {
        entries: vec![PoEntry::new(long, "")],
        ..PoFile::default()
    };
    let written = PoWriter::write(&file);
    let lines: Vec<&str> = written
        .lines()
        .skip_while(|line| *line != "msgid \"\"")
        .skip(1)
        .collect();
    assert!(
        lines
            .iter()
            .all(|line| line.chars().count() <= PoWriter::WRAP_WIDTH)
    );
    assert_eq!(
        PoReader::read("wrapped.po", &written).unwrap().entries[0].source,
        long
    );
}

#[test]
fn template_merge_takes_references_and_drops_obsolete_entries() {
    let mut translations = PoReader::read(
        "es.po",
        "#: model:res.country,name:base.old\nmsgid \"Peru\"\nmsgstr \"Perú\"\n\nmsgid \"Gone\"\nmsgstr \"Ido\"\n",
    )
    .unwrap();
    let template = PoReader::read(
        "base.pot",
        "#. module: base\n#: model:res.country,name:base.pe\nmsgid \"Peru\"\nmsgstr \"\"\n",
    )
    .unwrap();
    translations.entries.push(PoEntry {
        context: Some("base.pe_other".to_owned()),
        references: vec![PoReference::model(
            "res.country",
            "name",
            ExternalIdentifier::from_static("base.pe_other"),
        )],
        ..PoEntry::new("Peru", "Perú (otro)")
    });
    translations.merge_template(&template);
    assert_eq!(translations.entries.len(), 2, "the context entry stays");
    assert_eq!(
        translations.entries[1].references,
        [PoReference::model(
            "res.country",
            "name",
            ExternalIdentifier::from_static("base.pe_other")
        )]
    );
    assert_eq!(translations.entries[0].modules, ["base"]);
    assert_eq!(
        translations.entries[0].references,
        [PoReference::model(
            "res.country",
            "name",
            ExternalIdentifier::from_static("base.pe")
        )]
    );
    assert_eq!(translations.entries[0].translation, "Perú");
}

#[test]
fn language_chain_falls_back_from_region_to_language() {
    for (language, expected) in [
        ("es_PE", vec!["es", "es_419", "es_PE"]),
        ("es_419", vec!["es", "es_419"]),
        ("es_ES", vec!["es", "es_ES"]),
        ("es", vec!["es", "es_419"]),
        ("zh_HK", vec!["zh", "zh_TW", "zh_HK"]),
        ("zh_CN", vec!["zh", "zh_CN"]),
        ("pt_BR", vec!["pt", "pt_BR"]),
        ("en_US", vec!["en", "en_US"]),
    ] {
        assert_eq!(
            TranslationFileChain::languages(language),
            expected,
            "{language}"
        );
    }
}

#[test]
fn chain_reads_i18n_then_i18n_extra_for_each_language() {
    let files = [
        ModuleTranslationFile::new("i18n/es_PE.po", ""),
        ModuleTranslationFile::new("i18n_extra/es.po", ""),
        ModuleTranslationFile::new("i18n/sale.pot", ""),
        ModuleTranslationFile::new("i18n/es_419.po", ""),
        ModuleTranslationFile::new("i18n/es.po", ""),
        ModuleTranslationFile::new("i18n/es_CL.po", ""),
    ];
    let chain: Vec<&str> = TranslationFileChain::files(&files, "es_PE")
        .iter()
        .map(|file| file.path.as_str())
        .collect();
    assert_eq!(
        chain,
        [
            "i18n/es.po",
            "i18n_extra/es.po",
            "i18n/es_419.po",
            "i18n/es_PE.po"
        ]
    );
    assert!(files[2].is_template() && files[2].language().is_none());
}

#[test]
fn xml_only_modules_ship_i18n_and_i18n_extra() {
    let module = DeclarativeModule::load(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/addons/partner_note"),
    )
    .unwrap();
    let files = module.translation_files();
    let paths: Vec<&str> = files.iter().map(|file| file.path.as_str()).collect();
    assert_eq!(
        paths,
        ["i18n/es.po", "i18n/partner_note.pot", "i18n_extra/es_PE.po"]
    );
    let chain: Vec<&str> = TranslationFileChain::files(&files, "es_PE")
        .iter()
        .map(|file| file.path.as_str())
        .collect();
    assert_eq!(chain, ["i18n/es.po", "i18n_extra/es_PE.po"]);
}

#[test]
fn export_lists_labels_records_view_terms_and_code_messages() {
    let addons =
        AddonsDirectory::scan(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/addons"))
            .unwrap();
    let mut modules: Vec<&dyn Module> = vec![&BaseModule];
    modules.extend(addons.iter().map(|module| module as &dyn Module));
    let registry = RegistryBuilder::build(&modules, &["partner_note".to_owned()]).unwrap();
    let code_terms = [
        CodeTerm::new("partner_note", "Note saved", "addons/partner_note/note.rs"),
        CodeTerm::new("base", "Not mine", "crates/x.rs"),
    ];
    let template =
        TranslationExporter::export(&registry, &modules, "partner_note", &code_terms, None)
            .unwrap();
    let parsed = PoReader::read("partner_note.pot", &template).unwrap();
    let entry = |source: &str| {
        parsed
            .entries
            .iter()
            .find(|entry| entry.source == source)
            .unwrap_or_else(|| panic!("no `{source}` in {template}"))
            .clone()
    };
    assert_eq!(
        entry("Contact").references,
        [PoReference::model(
            "ir.model",
            "name",
            ExternalIdentifier::from_static("partner_note.model_res_partner")
        )]
    );
    assert_eq!(
        entry("Internal note").references,
        [
            PoReference::model(
                "ir.model.fields",
                "field_description",
                ExternalIdentifier::from_static("partner_note.field_res_company__x_note")
            ),
            PoReference::model(
                "ir.model.fields",
                "field_description",
                ExternalIdentifier::from_static("partner_note.field_res_partner__x_note")
            ),
            PoReference::model(
                "ir.model.fields",
                "field_description",
                ExternalIdentifier::from_static("partner_note.field_res_users__x_note")
            )
        ],
        "users and companies show the fields added to contacts"
    );
    assert_eq!(
        entry("Write a note").references,
        [PoReference::model_terms(
            "ir.ui.view",
            "arch_db",
            ExternalIdentifier::from_static("partner_note.view_partner_form_note")
        )]
    );
    let code = entry("Note saved");
    assert_eq!(
        code.references,
        [PoReference::code("addons/partner_note/note.rs")]
    );
    assert!(code.has_comment(PoEntry::SERVER_CODE_COMMENT));
    assert!(
        parsed
            .entries
            .iter()
            .all(|entry| entry.modules == ["partner_note"] && !entry.is_translated())
    );
    assert!(
        !template.contains("Not mine") && !template.contains("City"),
        "{template}"
    );
    assert!(template.contains("#: model:ir.model.fields,field_description:partner_note.field_res_company__x_note\n#: model:ir.model.fields,field_description:partner_note.field_res_partner__x_note\n#: model:ir.model.fields,field_description:partner_note.field_res_users__x_note\nmsgid \"Internal note\"\nmsgstr \"\"\n"));

    let spanish =
        TranslationExporter::export(&registry, &modules, "partner_note", &code_terms, Some("es"))
            .unwrap();
    let parsed = PoReader::read("es.po", &spanish).unwrap();
    assert!(
        parsed
            .metadata
            .contains(&("Language".to_owned(), "es".to_owned()))
    );
    let translated: Vec<(&str, &str)> = parsed
        .entries
        .iter()
        .filter(|entry| entry.is_translated())
        .map(|entry| (entry.source.as_str(), entry.translation.as_str()))
        .collect();
    assert_eq!(
        translated,
        [
            ("Contact", "Contacto"),
            ("Internal note", "Nota interna"),
            ("Short note for the team", "Nota breve para el equipo"),
            ("Write a note", "Escriba una nota")
        ]
    );

    let base_template =
        TranslationExporter::export(&registry, &modules, "base", &code_terms, None).unwrap();
    let base = PoReader::read("base.pot", &base_template).unwrap();
    let city = base
        .entries
        .iter()
        .find(|entry| entry.source == "City")
        .unwrap();
    assert!(city.references.contains(&PoReference::model(
        "ir.model.fields",
        "field_description",
        ExternalIdentifier::from_static("base.field_res_partner__city")
    )));
    assert!(city.references.iter().any(|reference| matches!(reference, PoReference::ModelTerms { identifier, .. } if *identifier == *"base.view_partner_form")), "{:?}", city.references);
    let contacts = base
        .entries
        .iter()
        .find(|entry| entry.source == "Contacts")
        .unwrap();
    assert!(contacts.references.contains(&PoReference::model(
        "ir.ui.menu",
        "name",
        ExternalIdentifier::from_static("base.menu_contacts")
    )));
    assert!(contacts.references.contains(&PoReference::model(
        "ir.actions.act_window",
        "name",
        ExternalIdentifier::from_static("base.action_partners")
    )));
}

#[test]
fn homonyms_translated_differently_get_their_own_context() {
    struct Places;
    impl Module for Places {
        fn manifest(&self) -> crisol_core::ModuleManifest {
            crisol_core::ModuleManifest::new("places", "1.0.0", "Places").depends(&["base"])
        }
        fn register(&self, registry: &mut RegistryBuilder) {
            registry.model(
                crisol_core::ModelDefinition::new("test.place", "Place")
                    .field(crisol_core::FieldDefinition::char("name").translate()),
            );
        }
        fn data_files(&self) -> Vec<crisol_orm::ModuleDataFile> {
            vec![crisol_orm::ModuleDataFile::new(
                "data/places.xml",
                r#"<crisol>
    <record id="west_a" model="test.place"><field name="name">Western</field></record>
    <record id="west_b" model="test.place"><field name="name">Western</field></record>
    <record id="west_c" model="test.place"><field name="name">Western</field></record>
</crisol>"#,
            )]
        }
        fn translation_files(&self) -> Vec<ModuleTranslationFile> {
            vec![ModuleTranslationFile::new(
                "i18n/es.po",
                "#: model:test.place,name:places.west_a\n#: model:test.place,name:places.west_b\nmsgid \"Western\"\nmsgstr \"Oeste\"\n\n#: model:test.place,name:places.west_c\nmsgctxt \"places.west_c\"\nmsgid \"Western\"\nmsgstr \"Región Occidental\"\n",
            )]
        }
    }
    let modules: Vec<&dyn Module> = vec![&BaseModule, &Places];
    let registry = RegistryBuilder::build(&modules, &["places".to_owned()]).unwrap();
    let template = TranslationExporter::export(&registry, &modules, "places", &[], None).unwrap();
    let western = |file: &str| {
        PoReader::read("places.po", file)
            .unwrap()
            .entries
            .into_iter()
            .filter(|entry| entry.source == "Western")
            .collect::<Vec<_>>()
    };
    assert_eq!(western(&template).len(), 1);
    let spanish =
        TranslationExporter::export(&registry, &modules, "places", &[], Some("es")).unwrap();
    let entries = western(&spanish);
    let summary: Vec<(Option<&str>, &str, usize)> = entries
        .iter()
        .map(|entry| {
            (
                entry.context.as_deref(),
                entry.translation.as_str(),
                entry.references.len(),
            )
        })
        .collect();
    assert_eq!(
        summary,
        [
            (None, "Oeste", 2),
            (Some("places.west_c"), "Región Occidental", 1)
        ]
    );
}
