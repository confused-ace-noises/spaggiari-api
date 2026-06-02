
use bees::{Endpoint, HandlerStacks, handlers::BaseHandler, net::{HttpMethod, HttpVerb}, pipe, provided::handlers::IntoJson};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{SpgError, students::{IntoSelectJson, StudentsRecord, grades::Json}};


#[derive(Debug, Endpoint, HandlerStacks)]
#[endpoint(
    record = StudentsRecord,
    http_method = HttpMethod::new_no_body(HttpVerb::GET),
    path = "<ident>/card"
)]
#[stacks(
    Json: ~BaseHandler, IntoJson;
    Result<Card, SpgError>: { pipe!(BaseHandler, IntoSelectJson::<Card>::default()) } -> BaseHandler, IntoSelectJson<Card>
)]
pub struct StudentCard;

#[derive(Debug, Endpoint, HandlerStacks)]
#[endpoint(
    record = StudentsRecord,
    http_method = HttpMethod::new_no_body(HttpVerb::GET),
    path = "<ident>/cards"
)]
#[stacks(
    Json: ~BaseHandler, IntoJson;
    Result<Cards, SpgError>: { pipe!(BaseHandler, IntoSelectJson::<Cards>::default()) } -> BaseHandler, IntoSelectJson<Cards>
)]
pub struct StudentCards;

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Card {
    pub ident: String,
    pub usr_type: String,
    pub usr_id: i64,
    pub miur_school_code: Value,
    pub miur_division_code: Value,
    pub first_name: String,
    pub last_name: String,
    pub birth_date: String,
    pub fiscal_code: String,
    pub sch_code: Value,
    pub sch_name: String,
    pub sch_dedication: String,
    pub sch_city: String,
    pub sch_prov: String,
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Cards {
    pub cards: Vec<Card>,
}

#[derive(Debug, Endpoint, HandlerStacks)]
#[endpoint(
    record = StudentsRecord,
    http_method = HttpMethod::new_no_body(HttpVerb::GET),
    path = "<ident>/periods"
)]
#[stacks(
    Json: ~BaseHandler, IntoJson;
    Result<Periods, SpgError>: { pipe!(BaseHandler, IntoSelectJson::<Periods>::default()) } -> BaseHandler, IntoSelectJson<Periods>
)]
pub struct StudentPeriods;

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Periods {
    pub periods: Vec<PeriodItem>,
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PeriodItem {
    pub period_code: i64,
    pub period_pos: i64,
    pub period_desc: String,
    pub is_final: bool,
    pub date_start: String,
    pub date_end: String,
    pub miur_division_code: Option<String>,
}

#[derive(Debug, Endpoint, HandlerStacks)]
#[endpoint(
    record = StudentsRecord,
    http_method = HttpMethod::new_no_body(HttpVerb::GET),
    path = "<ident>/periods"
)]
#[stacks(
    Json: ~BaseHandler, IntoJson;
    Result<Subjects, SpgError>: { pipe!(BaseHandler, IntoSelectJson::<Subjects>::default()) } -> BaseHandler, IntoSelectJson<Subjects>
)]
pub struct StudentSubjects;

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Subjects {
    pub subjects: Vec<SubjectItem>,
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubjectItem {
    pub id: i64,
    pub description: String,
    pub order: i64,
    pub teachers: Vec<Teacher>,
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Teacher {
    pub teacher_id: i64,
    pub teacher_name: String,
}

