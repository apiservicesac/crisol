use super::ArchAccessFilter;
use crisol_core::{ExternalIdentifier, GroupExpression};
use crisol_orm::{FieldAccess, FieldAccessLevel};
use crisol_views::{XmlElement, XmlNode};
use std::collections::BTreeSet;

pub(crate) struct ArchAccess<'a> {
    pub(crate) field_access: Option<&'a FieldAccess>,
    pub(crate) denied_methods: &'a BTreeSet<String>,
    pub(crate) group_xml_ids: &'a [&'a ExternalIdentifier],
}

impl ArchAccess<'_> {
    pub(crate) fn filter(&self, element: &mut XmlElement) {
        element.children.retain(|node| match node {
            XmlNode::Element(child) => self.keeps(child),
            XmlNode::Text(_) => true,
        });
        for node in &mut element.children {
            let Some(child) = node.as_element_mut() else {
                continue;
            };
            if child.name == "field" {
                self.restrict_field(child);
                self.sub_views().filter(child);
            } else {
                self.filter(child);
            }
        }
    }

    pub(crate) fn keeps(&self, element: &XmlElement) -> bool {
        if let Some(groups) = element.attribute(ArchAccessFilter::GROUPS)
            && !self.has_groups(groups)
        {
            return false;
        }
        match element.name.as_str() {
            "field" => element
                .attribute("name")
                .is_none_or(|name| !self.hides(name)),
            "label" => element
                .attribute("for")
                .is_none_or(|name| !self.hides(name)),
            "button" => {
                element.attribute("type") != Some(ArchAccessFilter::OBJECT_BUTTON)
                    || element
                        .attribute("name")
                        .is_none_or(|name| !self.denied_methods.contains(name))
            }
            _ => true,
        }
    }

    pub(crate) fn sub_views(&self) -> ArchAccess<'_> {
        ArchAccess {
            field_access: None,
            denied_methods: self.denied_methods,
            group_xml_ids: self.group_xml_ids,
        }
    }

    pub(crate) fn has_groups(&self, groups: &str) -> bool {
        GroupExpression::parse(groups)
            .matches(|group| self.group_xml_ids.iter().any(|known| **known == *group))
    }

    pub(crate) fn hides(&self, field_name: &str) -> bool {
        self.field_access
            .is_some_and(|access| access.is_hidden(field_name))
    }

    pub(crate) fn restrict_field(&self, field: &mut XmlElement) {
        let read_only = field.attribute("name").is_some_and(|name| {
            self.field_access
                .is_some_and(|access| access.level(name) == FieldAccessLevel::ReadOnly)
        });
        if read_only {
            field.set_attribute(ArchAccessFilter::READONLY, "True");
        }
    }
}
