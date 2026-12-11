#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DynamicDefault {
    CurrentUser,
    CurrentCompany,
    Today,
    Now,
    Language,
    Timezone,
}
