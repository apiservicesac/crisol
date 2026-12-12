use std::sync::Arc;

use crate::support::TestDatabase;
use chrono::{DateTime, NaiveDate, Utc};
use crisol_core::typed::{Binary, Html, Image, Many2one, Properties};
use crisol_core::{
    CodeTerm, CrisolError, DynamicDefault, ExternalIdentifier, FieldDefault, FieldDefinition,
    FieldKind, FieldValues, ModelDefinition, ModuleManifest, OnDelete, UserMessage, Value,
};
use crisol_macros::{extend, methods, model};
use crisol_orm::{DiskAttachmentStore, Module, OrmError, RegistryBuilder};

const PIXEL_PNG: &[u8] = b"\x89\x50\x4e\x47\x0d\x0a\x1a\x0a\x00\x00\x00\x0d\x49\x48\x44\x52\x00\x00\x00\x01\x00\x00\x00\x01\x08\x06\x00\x00\x00\x1f\x15\xc4\x89\x00\x00\x00\x0d\x49\x44\x41\x54\x78\xda\x63\xfc\xcf\xc0\x50\x0f\x00\x04\x85\x01\x80\x84\xa9\x8c\x21\x00\x00\x00\x00\x49\x45\x4e\x44\xae\x42\x60\x82";

#[model(
    name = "res.country",
    description = "Country",
    rec_name = "code",
    owner = "create_uid"
)]
pub struct Country {
    #[field(translate, required)]
    pub name: String,
    pub code: String,
}

#[model(
    name = "res.partner",
    description = "Contact",
    check(
        name = "email_has_at",
        sql = "email IS NULL OR email LIKE '%@%'",
        message = "Invalid email."
    )
)]
pub struct Partner {
    #[field(required)]
    pub name: String,
    pub email: Option<String>,
    pub country_id: Option<Many2one<Country>>,
    #[field(translate)]
    pub comment: Option<Html>,
    #[field(translate = "terms", text)]
    pub layout: Option<String>,
    pub lead_properties: Properties,
}

#[model(
    name = "res.users",
    description = "User",
    inherits = "res.partner:partner_id"
)]
pub struct User {
    #[field(required)]
    pub login: String,
    #[field(related = "partner_id.country_id.code")]
    pub country_code: Option<String>,
    #[field(related = "partner_id.email", store)]
    pub stored_email: Option<String>,
    #[field(max_bytes = 1024, max_width = 1920, max_height = 1920)]
    pub avatar: Option<Image>,
    #[field(related = "avatar", store, max_width = 128, max_height = 128)]
    pub avatar_128: Option<Image>,
    pub signature_file: Option<Binary>,
}

#[model(name = "export.wizard", description = "Export wizard", transient)]
pub struct ExportWizard {
    pub name: Option<String>,
}

#[model(name = "sale.settings", description = "Sales settings")]
pub struct SaleSettings {
    #[field(config_parameter = "sale.quotation_validity_days")]
    pub quotation_validity_days: i64,
    #[field(
        implied_group = "sale.group_discount",
        group = "base.group_user,base.group_portal"
    )]
    pub group_discount: bool,
    #[field(default_model = "sale.order")]
    pub default_note: Option<String>,
}

#[model(name = "product.category", description = "Category", parent_store)]
pub struct Category {
    pub name: String,
    pub parent_id: Option<Many2one<Self>>,
}

#[model(
    name = "account.group",
    description = "Account group",
    parent_store,
    parent_name = "group_parent_id"
)]
pub struct AccountGroup {
    pub group_parent_id: Option<Many2one<Self>>,
}

#[model(name = "project.task", description = "Task")]
pub struct Task {
    pub name: String,
    #[field(default = user())]
    pub user_id: Option<Many2one<User>>,
    #[field(default = today())]
    pub date_start: Option<NaiveDate>,
    #[field(default = now())]
    pub assigned_at: Option<DateTime<Utc>>,
    #[field(default = lang())]
    pub lang: Option<String>,
    #[field(default = tz())]
    pub tz: Option<String>,
    #[field(default = "<p>Describe the task</p>")]
    pub description: Option<Html>,
    #[field(selection = [("task", "Task"), ("bug", "Bug")], default = "task")]
    pub r#type: String,
}

#[extend(model = "res.partner")]
pub struct PartnerPeru {
    pub l10n_pe_ubigeo: Option<String>,
}

#[methods]
impl Partner {
    const UPPERCASE: CodeTerm = CodeTerm::new("test", "`%s` is all uppercase", file!());

    #[constraint(fields = ["name"])]
    fn check_name_not_uppercase(records: &[FieldValues]) -> Result<(), UserMessage> {
        let shouting = records
            .iter()
            .filter_map(|record| record.get("name").and_then(Value::as_text))
            .find(|name| name.len() > 1 && name.chars().all(|character| character.is_uppercase()));
        match shouting {
            Some(name) => Err(UserMessage::new(Self::UPPERCASE).argument(name)),
            None => Ok(()),
        }
    }
}

#[methods]
impl PartnerPeru {
    const UBIGEO_LENGTH: CodeTerm = CodeTerm::new("test", "an ubigeo has six digits", file!());

    #[constraint(fields = ["l10n_pe_ubigeo"])]
    fn check_ubigeo_length(records: &[FieldValues]) -> Result<(), UserMessage> {
        let invalid = records
            .iter()
            .filter_map(|record| record.get("l10n_pe_ubigeo").and_then(Value::as_text))
            .any(|ubigeo| ubigeo.len() != 6);
        if invalid {
            return Err(UserMessage::new(Self::UBIGEO_LENGTH));
        }
        Ok(())
    }
}

struct OptionsModule;

impl Module for OptionsModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("options", "1.0.0", "ORM options")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(
            ModelDefinition::new("ir.attachment", "Attachment")
                .field(FieldDefinition::char("name"))
                .field(FieldDefinition::char("res_model"))
                .field(FieldDefinition::char("res_field"))
                .field(FieldDefinition::integer("res_id"))
                .field(FieldDefinition::char("type"))
                .field(FieldDefinition::char("checksum"))
                .field(FieldDefinition::integer("file_size"))
                .field(FieldDefinition::char("mimetype")),
        );
        registry.model(Country::definition());
        registry.model(Partner::definition());
        registry.model(User::definition());
        registry.model(Category::definition());
        registry.model(AccountGroup::definition());
        registry.model(Task::definition());
        Partner::register_methods(registry);
    }
}

struct PeruModule;

impl Module for PeruModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("l10n_pe", "1.0.0", "Peru").depends(&["options"])
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.extend(PartnerPeru::extension());
        PartnerPeru::register_methods(registry);
    }
}

#[test]
fn model_options_become_definition_calls() {
    let user = User::definition();
    assert_eq!(user.inherits.len(), 1);
    assert_eq!(user.inherits[0].parent_model, "res.partner");
    assert_eq!(user.inherits[0].link_field, "partner_id");
    let category = Category::definition();
    assert!(category.parent_store);
    assert_eq!(category.parent_name, "parent_id");
    assert_eq!(AccountGroup::definition().parent_name, "group_parent_id");
    assert_eq!(Country::definition().rec_name.as_deref(), Some("code"));
    assert_eq!(Country::definition().owner.as_deref(), Some("create_uid"));
    assert!(ExportWizard::definition().transient);
    assert!(!Country::definition().transient);
    let partner = Partner::definition();
    assert_eq!(partner.checks[0].name, "email_has_at");
    assert_eq!(partner.checks[0].message, "Invalid email.");
}

#[test]
fn field_options_become_definition_calls() {
    let partner = Partner::definition();
    let field = |name: &str| {
        partner
            .fields
            .iter()
            .find(|field| field.name == name)
            .unwrap()
            .clone()
    };
    assert!(
        field("comment").translation.is_translated() && !field("comment").translation.is_by_terms()
    );
    assert!(
        field("layout").translation.is_translated() && field("layout").translation.is_by_terms()
    );
    assert_eq!(field("comment").kind, FieldKind::Html);
    assert_eq!(field("lead_properties").kind, FieldKind::Properties);
    let user = User::definition();
    let field = |name: &str| {
        user.fields
            .iter()
            .find(|field| field.name == name)
            .unwrap()
            .clone()
    };
    let related = field("country_code").related.unwrap();
    assert_eq!(related.path.as_str(), "partner_id.country_id.code");
    assert!(!related.stored);
    assert!(field("stored_email").related.unwrap().stored);
    assert_eq!(
        field("avatar").kind,
        FieldKind::Image {
            max_bytes: 1024,
            max_width: 1920,
            max_height: 1920
        }
    );
    let settings = SaleSettings::definition();
    let parameters = |name: &str| {
        settings
            .fields
            .iter()
            .find(|field| field.name == name)
            .unwrap()
            .settings
            .clone()
    };
    assert_eq!(
        parameters("quotation_validity_days")
            .config_parameter
            .as_deref(),
        Some("sale.quotation_validity_days")
    );
    let discount = parameters("group_discount");
    assert_eq!(
        discount.implied_group.as_deref(),
        Some("sale.group_discount")
    );
    assert_eq!(
        discount.groups().unwrap(),
        [
            ExternalIdentifier::from_static("base.group_user"),
            ExternalIdentifier::from_static("base.group_portal")
        ]
    );
    assert_eq!(
        parameters("default_note").default_model.as_deref(),
        Some("sale.order")
    );
    assert_eq!(
        parameters("default_note").groups().unwrap(),
        [ExternalIdentifier::from_static("base.group_user")]
    );
    let thumbnail = field("avatar_128");
    assert_eq!(thumbnail.resized_from.as_deref(), Some("avatar"));
    assert!(thumbnail.related.is_none() && thumbnail.readonly);
    assert!(matches!(
        thumbnail.kind,
        FieldKind::Image {
            max_width: 128,
            max_height: 128,
            ..
        }
    ));
    assert_eq!(field("signature_file").kind, FieldKind::Binary);
    let task = Task::definition();
    let field = |name: &str| {
        task.fields
            .iter()
            .find(|field| field.name == name)
            .unwrap()
            .clone()
    };
    assert_eq!(field("type").string, "Type");
    assert_eq!(
        field("type").default,
        Some(FieldDefault::Value(Value::from("task")))
    );
    assert_eq!(
        field("user_id").default,
        Some(FieldDefault::Dynamic(DynamicDefault::CurrentUser))
    );
    assert_eq!(
        field("date_start").default,
        Some(FieldDefault::Dynamic(DynamicDefault::Today))
    );
    assert_eq!(
        field("assigned_at").default,
        Some(FieldDefault::Dynamic(DynamicDefault::Now))
    );
    assert_eq!(
        field("lang").default,
        Some(FieldDefault::Dynamic(DynamicDefault::Language))
    );
    assert_eq!(
        field("tz").default,
        Some(FieldDefault::Dynamic(DynamicDefault::Timezone))
    );
    assert_eq!(
        field("description").default,
        Some(FieldDefault::Value(Value::from("<p>Describe the task</p>")))
    );
}

#[tokio::test]
async fn macro_declared_options_work_against_the_database() {
    let database = TestDatabase::synchronized(
        "orm2_macro_options",
        &[&OptionsModule, &PeruModule],
        &["l10n_pe"],
    )
    .await;
    let users = database.registry.model(User::NAME).unwrap();
    assert!(users.field("l10n_pe_ubigeo").unwrap().is_delegated());
    assert!(matches!(
        users.field("partner_id").unwrap().kind,
        FieldKind::Many2one {
            on_delete: OnDelete::Cascade,
            ..
        }
    ));

    let directory = std::env::temp_dir().join(format!("crisol_orm2_macros_{}", std::process::id()));
    let mut environment = database.environment().await.with_services(|services| {
        services.with_attachment_store(Arc::new(DiskAttachmentStore::new(directory)))
    });
    let peru = environment
        .create(
            Country::NAME,
            vec![FieldValues::new().with("name", "Peru").with("code", "PE")],
        )
        .await
        .unwrap()
        .ids()[0];
    let created = environment
        .create(
            User::NAME,
            vec![
                FieldValues::new()
                    .with("name", "Ana")
                    .with("email", "ana@crisol.dev")
                    .with("country_id", peru)
                    .with("login", "ana")
                    .with("avatar", PIXEL_PNG.to_vec()),
            ],
        )
        .await
        .unwrap();
    let row = &created
        .read(
            &mut environment,
            &["country_code", "stored_email", "avatar", "name"],
        )
        .await
        .unwrap()[0];
    assert_eq!(row.get("country_code"), Some(&Value::from("PE")));
    assert_eq!(
        row.get("stored_email"),
        Some(&Value::from("ana@crisol.dev"))
    );
    assert!(matches!(row.get("avatar"), Some(Value::Text(reference)) if reference.len() == 64));
    let names = environment
        .display_names(Country::NAME, &[peru])
        .await
        .unwrap();
    assert_eq!(names[&peru], "PE");

    let error = created
        .write(&mut environment, FieldValues::new().with("name", "ANA"))
        .await
        .unwrap_err();
    assert!(
        matches!(error, OrmError::Core(CrisolError::UserError(message)) if message == "`ANA` is all uppercase")
    );
    environment.rollback().await.unwrap();

    let mut environment = database
        .environment()
        .await
        .with_context(|context| context.with_user(1));
    let partner = environment
        .create(Partner::NAME, vec![FieldValues::new().with("name", "Bob")])
        .await
        .unwrap();
    let error = partner
        .write(
            &mut environment,
            FieldValues::new().with("l10n_pe_ubigeo", "15"),
        )
        .await
        .unwrap_err();
    assert!(error.to_string().contains("six digits"));
    environment.rollback().await.unwrap();

    let mut environment = database.environment().await;
    let error = environment
        .create(
            Partner::NAME,
            vec![FieldValues::new().with("name", "Eve").with("email", "nope")],
        )
        .await
        .unwrap_err();
    assert!(
        matches!(error, OrmError::Core(CrisolError::UserError(message)) if message == "Invalid email.")
    );
    environment.rollback().await.unwrap();

    let mut environment = database.environment().await;
    let root = environment
        .create(Category::NAME, vec![FieldValues::new().with("name", "All")])
        .await
        .unwrap()
        .ids()[0];
    let child = environment
        .create(
            Category::NAME,
            vec![
                FieldValues::new()
                    .with("name", "Goods")
                    .with("parent_id", root),
            ],
        )
        .await
        .unwrap();
    let row = &child
        .read(&mut environment, &["parent_path"])
        .await
        .unwrap()[0];
    assert_eq!(
        row.get("parent_path"),
        Some(&Value::Text(format!("{root}/{}/", child.ids()[0])))
    );

    let tasks = environment
        .create(Task::NAME, vec![FieldValues::new().with("name", "Plan")])
        .await
        .unwrap();
    let typed = tasks.read_as::<Task>(&mut environment).await.unwrap();
    assert_eq!(typed[0].date_start, Some(Utc::now().date_naive()));
    assert!(typed[0].assigned_at.is_some());
    assert_eq!(
        typed[0].description,
        Some(Html::new("<p>Describe the task</p>"))
    );
}

#[test]
fn typed_values_read_binary_and_properties() {
    use crisol_core::typed::FromFieldValue;
    let reference = "a".repeat(64);
    assert_eq!(
        Image::from_field_value(&Value::Text(reference.clone()))
            .unwrap()
            .reference(),
        reference
    );
    assert_eq!(
        Option::<Binary>::from_field_value(&Value::Null).unwrap(),
        None
    );
    let properties =
        Properties::from_field_value(&Value::Json(serde_json::json!({"size": "XL"}))).unwrap();
    assert_eq!(properties.get("size"), Some(&serde_json::json!("XL")));
}
