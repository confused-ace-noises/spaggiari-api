use std::sync::Arc;

use bees::{HandlerStacks, endpoint::EndpointInfo, handlers::BaseHandler, net::{HttpMethod, HttpVerb}, provided::handlers::IntoJson, pipe};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize, de::Visitor};

use crate::{SpgError, students::{IntoSelectJson, StudentsRecord, grades::Json}};

#[derive(Debug, HandlerStacks)]
#[stacks(
    Json: ~BaseHandler, IntoJson;
    Result<Calendar, SpgError>: { pipe!(BaseHandler, IntoSelectJson::<Calendar>::default()) } -> BaseHandler, IntoSelectJson<Calendar>
)]
pub struct StudentCalendar;

impl EndpointInfo for StudentCalendar {
    type Record = StudentsRecord;

    type CallContext = CalendarType;

    const PATH: &str = "<ident>/calendar/";

    fn capabilities(_: &mut Self::CallContext) -> std::sync::Arc<[Box<dyn bees::capability::Capability>]> {
        Arc::new([])
    }

    async fn http_method(_: &mut Self::CallContext) -> HttpMethod {
        HttpMethod::new_no_body(HttpVerb::GET)
    }

    async fn modify_url(url: reqwest::Url, ctx: &mut Self::CallContext) -> reqwest::Url {
        let to_append = match ctx {
            CalendarType::All => "all".to_string(),
            CalendarType::Range { from, to } => {
                // YYYYMMDD
                let from_string = from.format("%Y%m%d").to_string();
                let to_string = to.format("%Y%m%d").to_string();

                format!("{from_string}/{to_string}")
            },
        };
        
        url.join(&to_append).unwrap()
    }
}

pub enum CalendarType {
    All,
    Range {
        from: NaiveDate,
        to: NaiveDate
    }
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Calendar {
    pub calendar: Vec<Day>,
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Day {
    pub day_date: String,
    pub day_of_week: i64,
    pub day_status: String,
}

#[derive(Serialize, Deserialize)]
pub enum DayStatus {
    #[serde(rename = "SD")]
    SchoolDay,
    #[serde(rename = "ND")]
    NoLessonDay,
    #[serde(rename = "HD")]
    Holiday,
    #[serde(rename = "NW")]
    FestiveDay,
    #[serde(rename = "US")]
    Undefined,
}

pub struct Weekday(pub chrono::Weekday);

impl From<&Weekday> for usize {
    fn from(value: &Weekday) -> Self {
        match value.0 {
            chrono::Weekday::Sun => 1,
            chrono::Weekday::Mon => 2,
            chrono::Weekday::Tue => 3,
            chrono::Weekday::Wed => 4,
            chrono::Weekday::Thu => 5,
            chrono::Weekday::Fri => 6,
            chrono::Weekday::Sat => 7,
        }
    }
}

impl From<i64> for Weekday {
    fn from(value: i64) -> Self {
        Self(match value {
            1 => chrono::Weekday::Sun,
            2 => chrono::Weekday::Mon,
            3 => chrono::Weekday::Tue,
            4 => chrono::Weekday::Wed,
            5 => chrono::Weekday::Thu,
            6 => chrono::Weekday::Fri,
            7 => chrono::Weekday::Sat,
            _ => unimplemented!()
        })
    }
}

impl Serialize for Weekday {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer 
    {
        let num = <usize as From<&Weekday>>::from(self) as i64;

        serializer.serialize_i64(num)
    }
}

impl<'de> Deserialize<'de> for Weekday {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de> 
    {
        let n = deserializer.deserialize_i64(I64Visitor)?;

        Ok(n.into())
    }

}

struct I64Visitor;
impl<'de> Visitor<'de> for I64Visitor {
    type Value = i64;

    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(formatter, "a 64 bit wide signed integer")
    }

    fn visit_i64<E>(self, v: i64) -> Result<Self::Value, E>
    where
        E: serde::de::Error,
    {
        Ok(v)
    }
}