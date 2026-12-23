use super::{counter, date, progress, region_clock, timer};
use serde_json::{Map, Value};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(super) enum AddonKind {
    Date,
    RegionClock,
    Timer,
    Progress,
    Counter,
    Todo,
}

impl AddonKind {
    pub(super) fn from_str(kind: &str) -> Option<Self> {
        match kind {
            "date" => Some(Self::Date),
            "region_clock" => Some(Self::RegionClock),
            "timer" => Some(Self::Timer),
            "progress" => Some(Self::Progress),
            "counter" => Some(Self::Counter),
            "todo" => Some(Self::Todo),
            _ => None,
        }
    }

    pub(super) fn max_instances(self) -> usize {
        match self {
            Self::Date | Self::Timer | Self::Counter | Self::Todo => 1,
            Self::RegionClock => 12,
            Self::Progress => 16,
        }
    }

    pub(super) fn valid_options(self, options: &Map<String, Value>) -> bool {
        match self {
            Self::Date => date::valid_options(options),
            Self::RegionClock => region_clock::valid_options(options),
            Self::Timer => timer::valid_options(options),
            Self::Progress => progress::valid_options(options),
            Self::Counter => counter::valid_options(options),
            Self::Todo => {
                (1..=4).contains(&options.len())
                    && options.iter().all(|(key, value)| match key.as_str() {
                        "horizon_weeks" => value.as_u64().is_some_and(|weeks| weeks <= 65_535),
                        "project_id" => value.as_str().is_some_and(|id| !id.is_empty() && id.len() <= 128),
                        "sort" => value.as_str().is_some_and(|sort| matches!(sort, "created" | "due" | "priority" | "project")),
                        "background_transparency_percent" => value.as_u64().is_some_and(|percent| percent <= 100),
                        _ => false,
                    })
                    && options.contains_key("horizon_weeks")
            }
        }
    }
}
