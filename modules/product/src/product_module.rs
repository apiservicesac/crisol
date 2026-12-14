use std::sync::Arc;

use crisol_core::CodeTerm;
use crisol_macros::module;
use crisol_orm::{Module, RegistryBuilder};

use crate::models::{
    Attribute, AttributeValue, Category, PartnerPricelist, Pricelist, PricelistItem, Product,
    Supplierinfo, Tag, Template, TemplateAttributeLine, TemplateAttributeValue,
};
use crate::services::{
    CategoryNames, PricelistEngine, PricelistRuleText, ProductDefaults, VariantObserver,
};

pub struct ProductModule;

#[module(manifest = "manifest.toml")]
impl Module for ProductModule {
    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(Category::definition());
        registry.model(Tag::definition());
        registry.model(Attribute::definition());
        registry.model(AttributeValue::definition());
        registry.model(Template::definition());
        registry.model(TemplateAttributeLine::definition());
        registry.model(TemplateAttributeValue::definition());
        registry.model(Product::definition());
        registry.model(Supplierinfo::definition());
        registry.model(Pricelist::definition());
        registry.model(PricelistItem::definition());
        registry.extend(PartnerPricelist::extension());
        Product::register_methods(registry);
        Pricelist::register_methods(registry);
        PricelistItem::register_methods(registry);
        registry.record_observer(Arc::new(VariantObserver));
        registry.record_observer(Arc::new(CategoryNames));
        registry.defaults_provider(Arc::new(ProductDefaults));
    }

    fn code_terms(&self) -> Vec<CodeTerm> {
        [
            vec![PricelistEngine::LOOP],
            PricelistRuleText::MESSAGES.to_vec(),
        ]
        .concat()
    }
}
