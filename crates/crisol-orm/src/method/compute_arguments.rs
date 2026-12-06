use serde_json::Value as Json;

/// What compute and inverse methods receive (see `docs/06-orm-reference.md`,
/// "Compute and inverse methods"): the records of a compute, each with its
/// dependency values and `id`, and the values an inverse turns into others.
pub struct ComputeArguments;

impl ComputeArguments {
    pub const RECORDS: &'static str = "records";
    pub const VALUES: &'static str = "values";

    /// The records a compute method answers one value for, in order.
    pub fn records(arguments: &Json) -> &[Json] {
        arguments
            .get(Self::RECORDS)
            .and_then(Json::as_array)
            .map_or(&[], Vec::as_slice)
    }

    /// The values an inverse method receives.
    pub fn values(arguments: &Json) -> &Json {
        arguments.get(Self::VALUES).unwrap_or(&Json::Null)
    }

    /// The same value for every record of a compute.
    pub fn same_for_all(arguments: &Json, value: Json) -> Json {
        Json::Array(vec![value; Self::records(arguments).len()])
    }
}
