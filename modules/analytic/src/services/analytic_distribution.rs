use rust_decimal::Decimal;
use serde_json::{Map, Value as Json};

#[derive(Debug, Clone, PartialEq)]
pub struct DistributionShare {
    pub accounts: Vec<i64>,
    pub percentage: f64,
}

pub struct AnalyticDistribution;

impl AnalyticDistribution {
    pub const KEY_SEPARATOR: char = ',';
    const HUNDRED: f64 = 100.0;

    pub fn shares(distribution: &Json) -> Option<Vec<DistributionShare>> {
        match distribution {
            Json::Null => Some(Vec::new()),
            Json::Object(entries) => entries
                .iter()
                .map(|(key, value)| Self::share(key, value))
                .collect(),
            _ => None,
        }
    }

    fn share(key: &str, value: &Json) -> Option<DistributionShare> {
        let accounts: Option<Vec<i64>> = key
            .split(Self::KEY_SEPARATOR)
            .map(|id| id.trim().parse().ok())
            .collect();
        let accounts = accounts.filter(|accounts| !accounts.is_empty())?;
        let percentage = value.as_f64().filter(|percentage| percentage.is_finite())?;
        Some(DistributionShare {
            accounts,
            percentage,
        })
    }

    pub fn accounts(shares: &[DistributionShare]) -> Vec<i64> {
        let mut accounts: Vec<i64> = shares
            .iter()
            .flat_map(|share| share.accounts.iter().copied())
            .collect();
        accounts.sort_unstable();
        accounts.dedup();
        accounts
    }

    pub fn amounts(shares: &[DistributionShare], amount: Decimal) -> Vec<(i64, Decimal)> {
        shares
            .iter()
            .flat_map(|share| {
                let part = Decimal::from_f64_retain(share.percentage / Self::HUNDRED)
                    .map(|ratio| amount * ratio)
                    .unwrap_or_default();
                share.accounts.iter().map(move |account| (*account, part))
            })
            .collect()
    }

    pub fn merge(target: &mut Map<String, Json>, other: &Json) {
        if let Json::Object(entries) = other {
            for (key, value) in entries {
                target.insert(key.clone(), value.clone());
            }
        }
    }
}
