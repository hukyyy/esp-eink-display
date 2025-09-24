use chrono::{DateTime, Local, Offset, Utc};
use log::error;
use serde::{de, Deserialize};
use std::collections::HashMap;

use crate::widgets::Widget;

const MARIE_LOUISE_STOP_TIMES: &str = "https://stibmivb.opendatasoft.com/api/explore/v2.1/catalog/datasets/waiting-time-rt-production/records?select=*&where=pointid%3D3080%20or%20pointid%3D3081&order_by=lineid&limit=20";
const MAELBEEK_STOP_TIMES: &str = "https://stibmivb.opendatasoft.com/api/explore/v2.1/catalog/datasets/waiting-time-rt-production/records?where=pointid%20%3D%202719%20or%20pointid%20%3D%206464%20or%20pointid%20%3D%206465%20or%20pointid%20%3D%208051%20or%20pointid%20%3D%208052&limit=30";

struct TransitDataWidget {
    data: PassingTimesResult,
    tz: Local,
}

impl TransitDataWidget {
    pub fn new() -> Self {
        TransitDataWidget {
            data: PassingTimesResult::default(),
            tz: Local::now().timezone(),
        }
    }
}

impl Widget for TransitDataWidget {
    fn draw(&self, display: &mut Box<epd_waveshare::epd7in5_v2::Display7in5>) {
        todo!("Implement drawing the transit data on screen.");
    }

    fn refresh_data(&mut self, wifi_connection: &mut crate::wifi::WifiConnection) {
        if let Ok(data_json) = wifi_connection.get_request(MAELBEEK_STOP_TIMES) {
            let data: Result<PassingTimesResult, serde_json::Error> =
                serde_json::from_str(&data_json);
            if let Ok(data) = data {
                self.data = combine_lines(data);
            }
        } else {
            error!("Failed to get transit request!");
        }
    }
}

#[derive(Deserialize, Default, Debug)]
struct PassingTimesResult {
    results: Vec<StopLineTime>,
}

#[derive(Deserialize, Default, Debug)]
struct StopLineTime {
    #[serde(alias = "pointid")]
    stop_id: String,
    #[serde(alias = "lineid")]
    line_id: String,
    #[serde(deserialize_with = "deserialize_json_string", alias = "passingtimes")]
    passing_times: Vec<PassingTime>,
}

#[derive(Deserialize, Default, Debug)]
struct PassingTime {
    #[serde(alias = "destination")]
    direction: Destination,
    #[serde(alias = "expectedArrivalTime")]
    time: DateTime<Utc>,
}

#[derive(Deserialize, Debug, Default)]
struct Destination {
    fr: String,
    nl: String,
}

fn combine_lines(raw: PassingTimesResult) -> PassingTimesResult {
    let mut combined: HashMap<String, StopLineTime> = HashMap::new();

    for line in raw.results {
        match combined.get_mut(&line.line_id) {
            Some(existing) => {
                existing.passing_times.extend(line.passing_times);
            }
            None => {
                combined.insert(line.line_id.clone(), line);
            }
        }
    }

    let mut combined: Vec<StopLineTime> = combined.into_values().collect();

    combined.sort_by(|a, b| a.line_id.cmp(&b.line_id));
    for line in &mut combined {
        line.passing_times.sort_by(|a, b| a.time.cmp(&b.time));
    }

    PassingTimesResult { results: combined }
}

fn deserialize_json_string<'de, D>(deserilizer: D) -> Result<Vec<PassingTime>, D::Error>
where
    D: de::Deserializer<'de>,
{
    struct JsonStringVisitor;

    impl<'de> de::Visitor<'de> for JsonStringVisitor {
        type Value = Vec<PassingTime>;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter.write_str("a string containing json data")
        }

        fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
        where
            E: de::Error,
        {
            serde_json::from_str(v).map_err(E::custom)
        }
    }

    deserilizer.deserialize_any(JsonStringVisitor)
}
