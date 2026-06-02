
use std::sync::Arc;

use bees::{Endpoint, HandlerStacks, endpoint::EndpointInfo, handler, handlers::BaseHandler, net::{HttpMethod, HttpVerb, net_error::NetError}, provided::handlers::IntoJson};
use reqwest::Response;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{SpgError, students::StudentsRecord};

#[derive(Debug, Endpoint, HandlerStacks)]
#[endpoint(
    record = StudentsRecord, 
    http_method = HttpMethod::new(bees::net::HttpVerb::GET, None),
    path = "/<ident>/grades2",
)]
#[stacks(
    Result<GradeCollection, SpgError>: BaseHandler, IntoGradeCollection;
    Json: ~BaseHandler, IntoJson
)]
pub struct Grades;


#[derive(Debug, HandlerStacks)]
#[stacks(
    Result<GradeCollection, SpgError>: BaseHandler, IntoGradeCollection;
    Json: ~BaseHandler, IntoJson
)]
pub struct GradesSubject;

impl EndpointInfo for GradesSubject {
    type Record = StudentsRecord;

    type CallContext = SubjectCode;

    const PATH: &str = "<ident>/grades2/subjects/";

    fn capabilities(_: &mut Self::CallContext) -> std::sync::Arc<[Box<dyn bees::capability::Capability>]> {
        Arc::new([])
    }

    async fn http_method(_: &mut Self::CallContext) -> HttpMethod {
        HttpMethod::new_no_body(HttpVerb::GET)
    }

    async fn modify_url(url: reqwest::Url, SubjectCode(code): &mut Self::CallContext) -> reqwest::Url {
        url.join(&format!("{code}")).unwrap()
    }
}

pub struct SubjectCode(pub i64);

pub type Json = Result<Result<Value, serde_json::Error>, NetError>;

#[handler]
pub async fn IntoGradeCollection(#[input] resp: Result<Response, NetError>) -> Result<GradeCollection, SpgError> {
    let text = resp?.text().await.expect("couldn't get response text in IntoGradeCollection");
    
    println!("response: {}", text);

    Ok(serde_json::from_str(&text)?)
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GradeCollection {
    pub grades: Vec<Grade>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Grade {
    pub subject_id: i64,
    pub subject_code: String,
    pub subject_desc: String,
    pub evt_id: i64,
    pub evt_code: GradeCode,
    pub evt_date: String,
    pub decimal_value: i64,
    pub display_value: String,
    pub display_pos: i64,
    pub notes_for_family: String,
    pub color: String,
    pub canceled: bool,
    pub underlined: bool,
    pub period_pos: i64,
    pub period_desc: String,
    pub component_pos: i64,
    pub component_desc: String,
    pub weight_factor: f64,
    pub skill_id: i64,
    pub grade_master_id: i64,
    pub skill_desc: Option<String>,
    pub skill_code: Option<String>,
    pub skill_master_id: i64,
    pub skill_value_desc: String,
    pub skill_value_short_desc: Value,
    pub oldskill_id: i64,
    pub oldskill_desc: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum GradeCode {
    #[serde(rename = "GRV0")]
    Decimal,

    #[serde(rename = "GRV1")]
    Competence,
    
    #[serde(rename = "GRV2")]
    NewCompetence,
    
    #[serde(rename = "GRT1")]
    StartingOrRecovery,
    
    #[serde(rename = "GRA1")]
    SchoolWorkAlternation,
}