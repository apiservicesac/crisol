use std::collections::HashMap;

pub struct RoutePath;

impl RoutePath {
    pub fn matches(pattern: &str, path: &str) -> Option<HashMap<String, String>> {
        let mut pattern_segments = pattern.split('/');
        let mut path_segments = path.split('/');
        let mut parameters = HashMap::new();
        loop {
            match (pattern_segments.next(), path_segments.next()) {
                (None, None) => return Some(parameters),
                (Some(expected), Some(given)) => {
                    match expected
                        .strip_prefix('{')
                        .and_then(|name| name.strip_suffix('}'))
                    {
                        Some(name) if !given.is_empty() => {
                            parameters.insert(name.to_owned(), given.to_owned());
                        }
                        Some(_) => return None,
                        None if expected == given => {}
                        None => return None,
                    }
                }
                _ => return None,
            }
        }
    }

    pub fn parameter_names(pattern: &str) -> impl Iterator<Item = &str> {
        pattern.split('/').filter_map(|segment| {
            segment
                .strip_prefix('{')
                .and_then(|name| name.strip_suffix('}'))
        })
    }
}
