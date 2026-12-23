use crate::place::Place;
use serde::Deserialize;
use std::collections::BTreeSet;
use std::time::Duration;

const HOUR: u64 = 60 * 60;
const MEGABYTE: u64 = 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Group {
    Safe,
    Suggestion,
    Caution,
    Large,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Risk {
    Low,
    Medium,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Category {
    pub name: String,
    pub place: Place,
    pub group: Group,
    pub risk: Option<Risk>,
    #[serde(default)]
    selected: bool,
    #[serde(default)]
    min_age_hours: u64,
    #[serde(default)]
    min_size_mb: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub category: Vec<Category>,
}

impl Category {
    pub fn is_selected_at_start(&self) -> bool {
        self.selected && !self.place.is_personal() && !self.place.needs_administrator()
    }

    pub fn min_age(&self) -> Duration {
        let hours = self.min_age_hours.max(self.place.min_age_hours());
        Duration::from_secs(hours.saturating_mul(HOUR))
    }

    pub fn min_size(&self) -> u64 {
        let megabytes = self.min_size_mb.max(self.place.min_size_megabytes());
        megabytes.saturating_mul(MEGABYTE)
    }
}

impl Plan {
    pub fn parse(content: &str) -> Option<Self> {
        let plan: Self = toml::from_str(content).ok()?;
        let names: BTreeSet<_> = plan.category.iter().map(|category| &category.name).collect();
        let places: BTreeSet<_> = plan.places().collect();
        let count = plan.category.len();
        (count > 0 && names.len() == count && places.len() == count).then_some(plan)
    }

    pub fn places(&self) -> impl Iterator<Item = Place> {
        self.category.iter().map(|category| category.place)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn category(place: &str, extra: &str) -> String {
        format!("[[category]]\nname = \"{place}\"\nplace = \"{place}\"\ngroup = \"safe\"\n{extra}\n")
    }

    #[test]
    fn a_plan_cannot_weaken_the_limits_of_a_place() -> Result<(), &'static str> {
        let content = ["user_temp", "downloads", "browser_cookies", "recycle_bin", "large_files"]
            .map(|place| category(place, "selected = true"))
            .concat();
        let plan = Plan::parse(&content).ok_or("plan")?;
        let selected: Vec<_> = plan.category.iter().map(Category::is_selected_at_start).collect();
        assert_eq!(selected, [true, false, false, false, false]);
        assert_eq!(plan.category[0].min_age().as_secs(), 24 * HOUR);
        assert_eq!(plan.category[1].min_age().as_secs(), 30 * 24 * HOUR);
        assert_eq!(plan.category[4].min_size(), 100 * MEGABYTE);
        Ok(())
    }

    #[test]
    fn unknown_places_and_repeats_are_refused() {
        assert_eq!(Plan::parse(&category("documents", "")), None);
        assert_eq!(Plan::parse(&category("user_temp", "path = \"C:/\"")), None);
        assert_eq!(Plan::parse(&category("user_temp", "").repeat(2)), None);
        assert_eq!(Plan::parse(""), None);
    }
}
