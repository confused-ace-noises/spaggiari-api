use std::sync::Arc;

use bees::{HandlerStacks, endpoint::EndpointInfo, handlers::BaseHandler, net::{HttpMethod, HttpVerb}, provided::handlers::IntoJson, pipe};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::{SpgError, students::{IntoSelectJson, StudentsRecord, grades::Json}};

#[derive(Debug, HandlerStacks)]
#[stacks(
    Json: ~BaseHandler, IntoJson;
    Result<Absences, SpgError>: { pipe!(BaseHandler, IntoSelectJson::<Absences>::default()) } -> BaseHandler, IntoSelectJson<Absences>
)]
pub struct StudentAbsences;

impl EndpointInfo for StudentAbsences {
    type Record = StudentsRecord;

    type CallContext = SelectAbsences;

    const PATH: &str = "<ident>/absences/details/";

    fn capabilities(_: &mut Self::CallContext) -> std::sync::Arc<[Box<dyn bees::capability::Capability>]> {
        Arc::new([])
    }

    async fn http_method(_: &mut Self::CallContext) -> bees::net::HttpMethod {
        HttpMethod::new_no_body(HttpVerb::GET)
    }

    async fn modify_url(url: reqwest::Url, ctx: &mut Self::CallContext) -> reqwest::Url {
        let append = match ctx {
            SelectAbsences::NumberSoFar => "".to_string(),
            SelectAbsences::NumberSinceDay(naive_date) => naive_date.format("%Y%m%d").to_string(),
            SelectAbsences::NumberFromTo { from, to } => {
                // YYYYMMDD
                let from_string = from.format("%Y%m%d").to_string();
                let to_string = to.format("%Y%m%d").to_string();

                format!("{from_string}/{to_string}")
            },
        };

        url.join(&append).unwrap()
    }
}

pub enum SelectAbsences {
    NumberSoFar,
    NumberSinceDay(NaiveDate),
    NumberFromTo {
        from: NaiveDate,
        to: NaiveDate,
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EventKind {
    #[serde(rename = "ABA0")]
    Absence,
    #[serde(rename = "ABR0")]
    PartialAbsence,
    #[serde(rename = "ABR1")]
    Tardiness,
    #[serde(rename = "ABU0")]
    Exits,
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Absences {
    pub events: Vec<Event>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Event {
    pub evt_id: i64,
    pub evt_code: EventKind,
    pub evt_date: String,
    #[serde(rename = "evtHPos")]
    pub evt_hpos: Option<i64>,
    pub evt_value: Option<i64>,
    pub is_justified: bool,
    pub justif_reason_code: Option<String>,
    pub justif_reason_desc: Option<String>,
    pub hours_absence: Vec<HoursAbsence>,
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HoursAbsence {
    pub h_pos: i64,
    pub subject: String,
}