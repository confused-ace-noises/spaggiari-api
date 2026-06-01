use std::any::Any;

use bees::{Endpoint, HandlerStacks, Record, capability::Capability, chain, endpoint::{EndpointInfo, HandlerStack, HandlerStackError}, handler, handlers::{self, BaseHandler, Chain, Handler}, net::{HttpMethod, bodies::Body, net_error::NetError}, pipe, provided::{capabilities::add_headers::AddHeaders, handlers::{IntoJson, IntoText}}, resources::resource_handler::ResourceManager, utils::error::Error};
use derive_more::{Display, Error, From};
use reqwest::Response;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Record)]
#[record(path = "https://web.spaggiari.eu/rest/v1/students/")]
pub struct StudentsRecord;

#[derive(Debug, Endpoint, HandlerStacks)]
#[endpoint(
    record = StudentsRecord, 
    http_method = HttpMethod::new(bees::net::HttpVerb::GET, None),
    path = "/<ident>/grades",
    capabilities(AddHeaders(vec![
        ("User-Agent".into(), "CVVS/std/4.1.7 Android/10".into()), // fake being a phone
        ("Z-Dev-ApiKey".into(), "Tg1NWEwNGIgIC0K".into()), // static key to access the API
        ("Z-Auth-Token".into(), "<token>".into()), // authentication token
        ("Content-Type".into(), "application/json".into()),
        ("ContentsDiary-Type".into(), "application/json".into()),
    ]))
)]
#[stacks(
    Result<GradeCollection, ParseError>: BaseHandler, IntoGradeCollection;
    Json: ~BaseHandler, IntoJson 
)]
pub struct Grades;

pub type Json = Result<Result<Value, serde_json::Error>, NetError>;

#[handler]
pub async fn IntoGradeCollection(#[input] resp: Result<Response, NetError>) -> Result<GradeCollection, ParseError> {
    let text = resp?.text().await.expect("couldn't get response text in IntoGradeCollection");
    
    println!("response: {}", text);

    Ok(serde_json::from_str(&text)?)
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GradeCollection {
    pub grades: Vec<Grade>,
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Grade {
    pub subject_id: i64,
    pub subject_code: String,
    pub subject_desc: String,
    pub evt_id: i64,
    pub evt_code: String,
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
    pub weight_factor: i64,
    pub skill_id: i64,
    pub grade_master_id: i64,
    pub skill_desc: Value,
    pub skill_code: Value,
    pub skill_master_id: i64,
    pub skill_value_desc: String,
    pub skill_value_short_desc: Value,
    pub oldskill_id: i64,
    pub oldskill_desc: String,
}

#[derive(Debug, From, Error, Display)]
pub enum ParseError {
    #[display("{_0}")]
    RequestFailed(#[error(source)] NetError),

    #[display("{_0}")]
    ParseFailed(#[error(source)] serde_json::Error),
    
    #[display("Could not find the required field in the json.")]
    CouldNotFindRequiredField
}