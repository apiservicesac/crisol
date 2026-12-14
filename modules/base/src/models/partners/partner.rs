use crisol_core::typed::{Html, Image, Many2many, Many2one, One2many};
use crisol_core::{CodeTerm, Domain, FieldValues, Order, Value};
use crisol_loader::Language;
use crisol_macros::{methods, model};
use crisol_orm::{ComputeArguments, Environment, OrmError, RecordSet, SearchOptions};

use crate::BaseModule;
use crate::models::{
    CommercialCompanyName, CommercialPartner, Company, CompanyType, Country, CountryState,
    PartnerBank, PartnerCategory, PartnerCompleteName, PartnerIndustry, PartnerLanguage, User,
};
use crate::services::{
    AdditionalIdentifiers, PartnerAddress, PartnerDuplicates, TimezoneOffset, Timezones,
};

#[model(
    name = "res.partner",
    description = "Contact",
    company = "company_id",
    order = "complete_name, id desc",
    rec_name = "complete_name",
    unique = "barcode",
    check(
        name = "check_name",
        sql = "(type = 'contact' AND name IS NOT NULL) OR type <> 'contact'",
        message = Partner::NAME_REQUIRED
    )
)]
pub struct Partner {
    pub id: i64,
    #[field(help = "Name of the person or organization", index = "trigram")]
    pub name: Option<String>,
    #[field(
        string = "Complete Name",
        help = "Name with its company, e.g. Acme, John Smith",
        compute = PartnerCompleteName,
        store,
        depends = [
            "name",
            "is_company",
            "parent_id",
            "parent_name",
            "type",
            "company_name",
            "commercial_company_name"
        ],
        index = "btree_trigram"
    )]
    pub complete_name: Option<String>,
    #[field(
        string = "Is a Company",
        help = "Check if the contact is a company, otherwise it is a person",
        default = false
    )]
    pub is_company: bool,
    #[field(
        string = "Company Type",
        selection = [("person", "Person"), ("company", "Company")],
        compute = CompanyType,
        inverse = CompanyType,
        depends = ["is_company"]
    )]
    pub company_type: Option<String>,
    #[field(help = "Archived contacts are hidden", default = true)]
    pub active: bool,
    #[field(
        string = "Related Company",
        help = "Organization this contact works for",
        index
    )]
    pub parent_id: Many2one<Self>,
    #[field(string = "Parent name", related = "parent_id.name", store)]
    pub parent_name: Option<String>,
    #[field(
        string = "Contact",
        help = "People and addresses of this organization",
        inverse = "parent_id"
    )]
    pub child_ids: One2many<Self>,
    #[field(
        string = "Reference",
        help = "Internal reference of the contact",
        index
    )]
    pub r#ref: Option<String>,
    #[field(
        string = "Language",
        help = "All the emails and documents sent to this contact will be translated in this language.",
        selection = "lang_get",
        compute = PartnerLanguage,
        store,
        readonly = false,
        default = lang(),
        depends = ["parent_id", "parent_id.lang", "lang"]
    )]
    pub lang: Option<String>,
    #[field(
        string = "Timezone",
        help = "When printing documents and exporting/importing data, time values are computed \
                according to this timezone. If the timezone is not set, UTC (Coordinated \
                Universal Time) is used.",
        selection = "tz_get",
        default = tz()
    )]
    pub tz: Option<String>,
    #[field(
        string = "Timezone offset",
        compute = "compute_tz_offset",
        depends = ["tz"]
    )]
    pub tz_offset: Option<String>,
    #[field(compute = "compute_active_lang_count", depends = ["lang"])]
    pub active_lang_count: i64,
    #[field(
        string = "Tax ID",
        help = "You can use '/' to indicate that the customer has no Tax ID.",
        index
    )]
    pub vat: Option<String>,
    #[field(
        string = "Company ID",
        help = "The registry number of the company. Use it if it is different from the Tax ID. \
                It must be unique across all partners of a same country",
        index
    )]
    pub company_registry: Option<String>,
    #[field(
        string = "Barcode",
        help = "Use a barcode to identify this contact.",
        copy = false
    )]
    pub barcode: Option<String>,
    #[field(
        string = "Additional Identifiers",
        help = "Other identifiers of the contact (GLN, DUNS, LEI…), by type",
        copy = false
    )]
    pub additional_identifiers: Option<serde_json::Value>,
    #[field(
        string = "Partner with same Tax ID",
        compute = "compute_same_vat_partner_id",
        depends = ["vat", "company_id", "country_id", "parent_id"]
    )]
    pub same_vat_partner_id: Many2one<Self>,
    #[field(
        string = "Partner with same Company Registry",
        compute = "compute_same_company_registry_partner_id",
        depends = ["company_registry", "company_id", "parent_id"]
    )]
    pub same_company_registry_partner_id: Many2one<Self>,
    #[field(
        string = "Banks",
        help = "Bank accounts of the contact",
        inverse = "partner_id"
    )]
    pub bank_ids: One2many<PartnerBank>,
    #[field(string = "Website Link", help = "Website of the contact")]
    pub website: Option<String>,
    #[field(string = "Notes", help = "Internal notes about the contact")]
    pub comment: Option<Html>,
    #[field(
        string = "Tags",
        help = "Tags to classify the contact",
        relation = "res_partner_res_partner_category_rel",
        column = "partner_id",
        comodel_column = "category_id"
    )]
    pub category_id: Many2many<PartnerCategory>,
    #[field(
        string = "Job Position",
        help = "Position of the person in its company"
    )]
    pub function: Option<String>,
    #[field(
        string = "Address Type",
        help = "Use of the address: the contact itself, invoicing, deliveries or other",
        selection = [
            ("contact", "Contact"),
            ("invoice", "Invoice"),
            ("delivery", "Delivery"),
            ("other", "Other")
        ],
        default = "contact"
    )]
    pub r#type: String,
    #[field(help = "Street of the address")]
    pub street: Option<String>,
    #[field(string = "Street2", help = "Second line of the address")]
    pub street2: Option<String>,
    #[field(help = "Postal code of the address")]
    pub zip: Option<String>,
    #[field(help = "City of the address")]
    pub city: Option<String>,
    #[field(
        string = "State",
        help = "State of the address",
        on_delete = "restrict"
    )]
    pub state_id: Many2one<CountryState>,
    #[field(
        string = "Country",
        help = "Country of the address",
        on_delete = "restrict"
    )]
    pub country_id: Many2one<Country>,
    #[field(help = "Main email address")]
    pub email: Option<String>,
    #[field(help = "Main phone number")]
    pub phone: Option<String>,
    #[field(string = "Industry", help = "Sector the company works in")]
    pub industry_id: Many2one<PartnerIndustry>,
    #[field(
        help = "Company that owns the contact; empty means shared by all companies",
        index
    )]
    pub company_id: Many2one<Company>,
    #[field(
        string = "Color Index",
        help = "Color of the contact's card",
        default = 0
    )]
    pub color: i64,
    #[field(
        string = "Users",
        help = "Users linked to the contact",
        inverse = "partner_id"
    )]
    pub user_ids: One2many<User>,
    #[field(
        string = "Commercial Entity",
        help = "Company the contact belongs to, or the contact itself",
        compute = CommercialPartner,
        store,
        depends = ["id", "is_company", "parent_id", "parent_commercial_partner_id"],
        index
    )]
    pub commercial_partner_id: Many2one<Self>,
    #[field(
        string = "Parent's Commercial Entity",
        related = "parent_id.commercial_partner_id",
        store
    )]
    pub parent_commercial_partner_id: Many2one<Self>,
    #[field(
        string = "Company Name Entity",
        help = "Name of the company the contact belongs to",
        compute = CommercialCompanyName,
        store,
        depends = [
            "name",
            "is_company",
            "parent_id",
            "company_name",
            "parent_commercial_company_name"
        ]
    )]
    pub commercial_company_name: Option<String>,
    #[field(
        string = "Parent's Company Name Entity",
        related = "parent_id.commercial_company_name",
        store
    )]
    pub parent_commercial_company_name: Option<String>,
    #[field(
        string = "Company Name",
        help = "Name of the company of a person not linked to a company contact"
    )]
    pub company_name: Option<String>,
    #[field(
        string = "Image",
        help = "Photo or logo, scaled to 1920 pixels at most",
        max_width = 1920,
        max_height = 1920
    )]
    pub image_1920: Option<Image>,
    #[field(
        string = "Image 1024",
        related = "image_1920",
        store,
        max_width = 1024,
        max_height = 1024
    )]
    pub image_1024: Option<Image>,
    #[field(
        string = "Image 512",
        related = "image_1920",
        store,
        max_width = 512,
        max_height = 512
    )]
    pub image_512: Option<Image>,
    #[field(
        string = "Image 256",
        related = "image_1920",
        store,
        max_width = 256,
        max_height = 256
    )]
    pub image_256: Option<Image>,
    #[field(
        string = "Image 128",
        related = "image_1920",
        store,
        max_width = 128,
        max_height = 128
    )]
    pub image_128: Option<Image>,
}

#[methods]
impl Partner {
    #[api(
        read,
        description = "The types of additional identifiers a contact may have"
    )]
    async fn additional_identifier_types(
        environment: &mut Environment,
        _records: RecordSet,
        _arguments: serde_json::Value,
    ) -> Result<serde_json::Value, OrmError> {
        Ok(AdditionalIdentifiers::types(environment))
    }

    pub const NAME_REQUIRED: CodeTerm =
        CodeTerm::new(BaseModule::NAME, "Contacts require a name", file!());

    #[api(write)]
    async fn archive(
        environment: &mut Environment,
        records: RecordSet,
        arguments: serde_json::Value,
    ) -> Result<serde_json::Value, OrmError> {
        let _ = arguments;
        records
            .write(environment, FieldValues::new().with("active", false))
            .await?;
        Ok(serde_json::Value::from(records.len()))
    }

    #[api(private)]
    async fn lang_get(
        environment: &mut Environment,
        records: RecordSet,
        arguments: serde_json::Value,
    ) -> Result<serde_json::Value, OrmError> {
        let _ = (records, arguments);
        let domain = Domain::equal("active", true.into());
        let languages = environment
            .search_read(
                Language::NAME,
                &domain,
                &["code", "name"],
                &SearchOptions::new().order(Order::by("name")),
            )
            .await?;
        Ok(serde_json::Value::Array(
            languages
                .iter()
                .map(|language| {
                    serde_json::json!([
                        language.get("code").and_then(Value::as_text),
                        language.get("name").and_then(Value::as_text)
                    ])
                })
                .collect(),
        ))
    }

    #[api(private)]
    async fn compute_active_lang_count(
        environment: &mut Environment,
        records: RecordSet,
        arguments: serde_json::Value,
    ) -> Result<serde_json::Value, OrmError> {
        let _ = records;
        let domain = Domain::equal("active", true.into());
        let count = environment
            .as_superuser(async |environment| {
                environment
                    .search_count(Language::NAME, &domain, &SearchOptions::new())
                    .await
            })
            .await;
        Ok(ComputeArguments::same_for_all(&arguments, count?.into()))
    }

    #[api(private)]
    async fn compute_tz_offset(
        environment: &mut Environment,
        records: RecordSet,
        arguments: serde_json::Value,
    ) -> Result<serde_json::Value, OrmError> {
        let _ = records;
        TimezoneOffset::of(environment, &arguments).await
    }

    #[api(private)]
    async fn compute_same_vat_partner_id(
        environment: &mut Environment,
        records: RecordSet,
        arguments: serde_json::Value,
    ) -> Result<serde_json::Value, OrmError> {
        let _ = records;
        PartnerDuplicates::same_vat(environment, &arguments).await
    }

    #[api(private)]
    async fn compute_same_company_registry_partner_id(
        environment: &mut Environment,
        records: RecordSet,
        arguments: serde_json::Value,
    ) -> Result<serde_json::Value, OrmError> {
        let _ = records;
        PartnerDuplicates::same_company_registry(environment, &arguments).await
    }

    #[api(private)]
    async fn tz_get(
        environment: &mut Environment,
        records: RecordSet,
        arguments: serde_json::Value,
    ) -> Result<serde_json::Value, OrmError> {
        let _ = (environment, records, arguments);
        Ok(Timezones::options())
    }

    #[api(read)]
    async fn display_address(
        environment: &mut Environment,
        records: RecordSet,
        arguments: serde_json::Value,
    ) -> Result<serde_json::Value, OrmError> {
        let _ = arguments;
        PartnerAddress::display(environment, &records).await
    }
}
