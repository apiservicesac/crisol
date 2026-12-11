use serde_json::Value as Json;

pub struct ComputeArguments;

impl ComputeArguments {
    pub const RECORDS: &'static str = "records";
    pub const VALUES: &'static str = "values";

    pub fn records(arguments: &Json) -> &[Json] {
        arguments
            .get(Self::RECORDS)
            .and_then(Json::as_array)
            .map_or(&[], Vec::as_slice)
    }

    pub fn values(arguments: &Json) -> &Json {
        arguments.get(Self::VALUES).unwrap_or(&Json::Null)
    }

    pub fn same_for_all(arguments: &Json, value: Json) -> Json {
        Json::Array(vec![value; Self::records(arguments).len()])
    }
}
