use std::sync::Arc;

use bees::{HandlerStacks, endpoint::EndpointInfo, handlers::BaseHandler, net::{HttpMethod, HttpVerb}, provided::handlers::IntoJson, pipe};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::{SpgError, students::{IntoSelectJson, StudentsRecord, grades::Json}};

#[derive(Debug, HandlerStacks)]
#[stacks(
    Json: ~BaseHandler, IntoJson;
    Result<Lessons, SpgError>: { pipe!(BaseHandler, IntoSelectJson::<Lessons>::default()) } -> BaseHandler, IntoSelectJson<Lessons>
)]
pub struct StudentLessons;

impl EndpointInfo for StudentLessons {
    type Record = StudentsRecord;

    type CallContext = LessonDate;

    const PATH: &str = "<ident>/lessons/";

    fn capabilities(_: &mut Self::CallContext) -> std::sync::Arc<[Box<dyn bees::capability::Capability>]> {
        Arc::new([])
    }

    async fn http_method(_: &mut Self::CallContext) -> bees::net::HttpMethod {
        HttpMethod::new_no_body(HttpVerb::GET)
    }

    async fn modify_url(url: reqwest::Url, ctx: &mut Self::CallContext) -> reqwest::Url {
        let string = match ctx {
            LessonDate::Today => "today".to_string(),
            LessonDate::Yesterday => "yesterday".to_string(),
            LessonDate::Date(naive_date) => naive_date.format("%Y%m%d").to_string(),
            LessonDate::FromTo { from, to } => {
                let from_string = from.format("%Y%m%d").to_string();
                let to_string = to.format("%Y%m%d").to_string();

                format!("{from_string}/{to_string}")
            },
            LessonDate::FromToSubject { from, to, subject_id } => {
                let from_string = from.format("%Y%m%d").to_string();
                let to_string = to.format("%Y%m%d").to_string();

                format!("{from_string}/{to_string}/{subject_id}")
            },
        };

        url.join(&string).unwrap()
    }
}

#[derive(Debug, HandlerStacks)]
#[stacks(
    Json: ~BaseHandler, IntoJson;
    Result<LessonsState, SpgError>: { pipe!(BaseHandler, IntoSelectJson::<LessonsState>::default()) } -> BaseHandler, IntoSelectJson<LessonsState>
)]
pub struct StudentStateLessons;

impl EndpointInfo for StudentStateLessons {
    type Record = StudentsRecord;

    type CallContext = LessonStateDate;

    const PATH: &str = "<ident>/lessons-status/";

    fn capabilities(_: &mut Self::CallContext) -> std::sync::Arc<[Box<dyn bees::capability::Capability>]> {
        Arc::new([])
    }

    async fn http_method(_: &mut Self::CallContext) -> bees::net::HttpMethod {
        HttpMethod::new_no_body(HttpVerb::GET)
    }

    async fn modify_url(url: reqwest::Url, ctx: &mut Self::CallContext) -> reqwest::Url {
        let string = match ctx {
            LessonStateDate::Today => "today".to_string(),
            LessonStateDate::Yesterday => "yesterday".to_string(),
            LessonStateDate::Date(naive_date) => naive_date.format("%Y%m%d").to_string(),
        };

        url.join(&string).unwrap()
    }
}


pub struct StudentLessonsState;

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Lessons {
    pub lessons: Vec<LessonItem>,
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LessonItem {
    pub evt_id: i64,
    pub evt_date: String,
    pub evt_code: String,
    #[serde(rename = "evtHPos")]
    pub evt_hpos: i64,
    pub evt_duration: i64,
    pub class_desc: String,
    pub author_name: String,
    pub subject_code: i64,
    pub subject_desc: String,
    pub lesson_type: String,
    pub lesson_arg: String,
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LessonsState {
    pub lessons: Vec<LessonStateItem>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LessonStateItem {
    pub evt_id: i64,
    pub evt_date: String,
    pub evt_code: String,
    #[serde(rename = "evtHPos")]
    pub evt_hpos: i64,
    pub evt_duration: i64,
    pub class_desc: String,
    pub author_name: String,
    pub subject_code: i64,
    pub subject_desc: String,
    pub lesson_type: String,
    pub lesson_arg: String,
    pub status: StudentStatus,
}

pub enum LessonStateDate {
    Today,
    Yesterday, 
    Date(NaiveDate),
}

pub enum LessonDate {
    Today,
    Yesterday, 
    Date(NaiveDate),
    FromTo {
        from: NaiveDate,
        to: NaiveDate,
    },
    FromToSubject {
        from: NaiveDate,
        to: NaiveDate,
        subject_id: i64,
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub enum LessonKind {
    #[serde(rename =  "LSF0")]
    Signature,
    
    #[serde(rename =  "LSC0")]
    CoPresenceSignature,

    #[serde(rename =  "LSS0")]
    SupportCoPresenceSignature
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum StudentStatus {
    #[serde(rename = "HAT0")]
    Present,
    #[serde(rename = "HAT1")]
    PresentOutsideClassroom,
    #[serde(rename = "HAB0")]
    Absent,
    #[serde(rename = "HNN0")]
    HourWithNoLesson
}