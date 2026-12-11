pub struct GroupExpression<'a> {
    required: Vec<&'a str>,
    excluded: Vec<&'a str>,
}

impl<'a> GroupExpression<'a> {
    pub fn parse(expression: &'a str) -> Self {
        let (excluded, required): (Vec<&str>, Vec<&str>) = expression
            .split(',')
            .map(str::trim)
            .filter(|group| !group.is_empty())
            .partition(|group| group.starts_with('!'));
        Self {
            required,
            excluded: excluded.iter().map(|group| &group[1..]).collect(),
        }
    }

    pub fn matches(&self, has_group: impl Fn(&str) -> bool) -> bool {
        (self.required.is_empty() || self.required.iter().any(|group| has_group(group)))
            && !self.excluded.iter().any(|group| has_group(group))
    }
}
