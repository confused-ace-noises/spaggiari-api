use std::sync::Arc;

use bees::{HandlerStacks, endpoint::EndpointInfo, handlers::BaseHandler, net::{HttpMethod, HttpVerb}, provided::handlers::IntoJson, pipe};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{SpgError, students::{IntoSelectJson, StudentsRecord, grades::Json}};

#[derive(Debug, HandlerStacks)]
#[stacks(
    Json: ~BaseHandler, IntoJson;
    Result<Agenda, SpgError>: { pipe!(BaseHandler, IntoSelectJson::<Agenda>::default()) } -> BaseHandler, IntoSelectJson<Agenda>
)]
pub struct StudentAgenda;

impl EndpointInfo for StudentAgenda {
    type Record = StudentsRecord;

    type CallContext = AgendaSelect;

    const PATH: &str = "<ident>/agenda/";

    fn capabilities(_: &mut Self::CallContext) -> std::sync::Arc<[Box<dyn bees::capability::Capability>]> {
        Arc::new([])
    }

    async fn http_method(_: &mut Self::CallContext) -> bees::net::HttpMethod {
        HttpMethod::new_no_body(HttpVerb::GET)
    }

    async fn modify_url(url: reqwest::Url, ctx: &mut Self::CallContext) -> reqwest::Url {
        let append = match ctx {
            // YYYYMMDD
            AgendaSelect::SpecificEventFromTo { event_kind, from, to } => {
                let event_kind = &*event_kind;
                let code: String = event_kind.into();
                let from_string = from.format("%Y%m%d").to_string();
                let to_string = to.format("%Y%m%d").to_string();

                format!("{code}/{from_string}/{to_string}")
            },
            AgendaSelect::FromTo { from, to } => {
                let from_string = from.format("%Y%m%d").to_string();
                let to_string = to.format("%Y%m%d").to_string();

                format!("all/{from_string}/{to_string}")
            },
        };

        url.join(&append).unwrap()
    }
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Agenda {
    pub agenda: Vec<AgendaEvent>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgendaEvent {
    pub evt_id: i64,
    pub evt_code: EventKind,
    pub evt_datetime_begin: String,
    pub evt_datetime_end: String,
    pub is_full_day: bool,
    pub notes: String,
    pub author_name: String,
    pub class_desc: String,
    pub subject_id: i64,
    pub subject_desc: String,
    pub homework_id: Value, // TODO: figure out whether this is HomeworkItem
}

pub enum AgendaSelect {
    FromTo {
        from: chrono::NaiveDate,
        to: chrono::NaiveDateTime,
    },

    SpecificEventFromTo {
        event_kind: EventKind,
        from: chrono::NaiveDate,
        to: chrono::NaiveDateTime,
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EventKind {
    #[serde(rename = "AGNT")]
    Annotation,
    
    #[serde(rename = "AGHW")]
    Homework,

    #[serde(rename = "AGCR")]
    ClassroomReservation,
}

impl From<&EventKind> for String {
    fn from(value: &EventKind) -> Self {
        match value {
            EventKind::Annotation => "AGNT".into(),
            EventKind::Homework => "AGHW".into(),
            EventKind::ClassroomReservation => "AGCR".into(),
        }
    }
}