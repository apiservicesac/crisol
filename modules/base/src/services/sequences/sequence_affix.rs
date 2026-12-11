use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};

pub struct SequenceAffix {
    moments: [NaiveDateTime; 3],
}

impl SequenceAffix {
    pub const PLACEHOLDERS: [(&'static str, &'static str); 14] = [
        ("year", "%Y"),
        ("month", "%m"),
        ("day", "%d"),
        ("y", "%y"),
        ("doy", "%j"),
        ("woy", "%W"),
        ("weekday", "%w"),
        ("h24", "%H"),
        ("h12", "%I"),
        ("min", "%M"),
        ("sec", "%S"),
        ("isoyear", "%G"),
        ("isoy", "%g"),
        ("isoweek", "%V"),
    ];
    pub const RANGE_PREFIX: &'static str = "range_";
    pub const CURRENT_PREFIX: &'static str = "current_";

    pub fn new(
        now: DateTime<Utc>,
        date: Option<NaiveDate>,
        range_start: Option<NaiveDate>,
    ) -> Self {
        let now = now.naive_utc();
        let effective = date.map_or(now, |date| date.and_time(now.time()));
        let range = range_start.map_or(effective, |start| {
            start.and_hms_opt(0, 0, 0).unwrap_or(effective)
        });
        Self {
            moments: [effective, range, now],
        }
    }

    pub fn fill(&self, template: &str) -> Option<String> {
        let mut filled = String::with_capacity(template.len());
        let mut rest = template;
        while let Some(position) = rest.find('%') {
            filled.push_str(&rest[..position]);
            let after = &rest[position + 1..];
            if let Some(remaining) = after.strip_prefix('%') {
                filled.push('%');
                rest = remaining;
                continue;
            }
            let inner = after.strip_prefix('(')?;
            let end = inner.find(")s")?;
            filled.push_str(&self.value(&inner[..end])?);
            rest = &inner[end + 2..];
        }
        filled.push_str(rest);
        Some(filled)
    }

    fn value(&self, key: &str) -> Option<String> {
        let (moment, name) = if let Some(name) = key.strip_prefix(Self::RANGE_PREFIX) {
            (self.moments[1], name)
        } else if let Some(name) = key.strip_prefix(Self::CURRENT_PREFIX) {
            (self.moments[2], name)
        } else {
            (self.moments[0], key)
        };
        let (_, format) = Self::PLACEHOLDERS
            .iter()
            .find(|(placeholder, _)| *placeholder == name)?;
        Some(moment.format(format).to_string())
    }
}
