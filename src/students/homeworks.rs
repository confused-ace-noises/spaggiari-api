use std::sync::Arc;

use bees::{Endpoint, HandlerStacks, endpoint::EndpointInfo, handlers::{BaseHandler, Handler}, net::{HttpMethod, HttpVerb, bodies::{Body, JsonBody}}, pipe, provided::handlers::IntoJson};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{SpgError, students::{IntoSelectJson, StudentsRecord, grades::Json}};


#[derive(Debug, Endpoint, HandlerStacks)]
#[endpoint(
    record = StudentsRecord,
    path = "<ident>/homeworks",
    http_method = HttpMethod::new_no_body(HttpVerb::GET),
)]
#[stacks(
    Json: ~BaseHandler, IntoJson;
    Result<Homeworks, SpgError>: { pipe!(BaseHandler, IntoSelectJson::<Homeworks>::default()) } -> BaseHandler, IntoSelectJson<Homeworks>
)]
pub struct StudentHomeworks;

#[derive(Debug, HandlerStacks)]
#[stacks(
    <BaseHandler as Handler>::Output: BaseHandler
)]
pub struct DownloadTeacherFile;

impl EndpointInfo for DownloadTeacherFile {
    type Record = StudentsRecord;

    type CallContext = HomeworkInfo;

    const PATH: &str = "<ident>/homeworks/downloadTeacherFile/";

    fn capabilities(_: &mut Self::CallContext) -> Arc<[Box<dyn bees::capability::Capability>]> {
        Arc::new([])
    }

    async fn http_method(_: &mut Self::CallContext) -> HttpMethod {
        HttpMethod::new_no_body(HttpVerb::GET)
    }

    async fn modify_url(url: reqwest::Url, HomeworkInfo { event_code, homework_id }: &mut Self::CallContext) -> reqwest::Url {
        url.join(&format!("{event_code}/{homework_id}")).unwrap()
    }
}

#[derive(Debug, HandlerStacks)]
#[stacks(
    Json: ~BaseHandler, IntoJson;
    Result<HomeworkItem, SpgError>: { pipe!(BaseHandler, IntoSelectJson::<HomeworkItem>::default()) } -> BaseHandler, IntoSelectJson<HomeworkItem>
)]
pub struct SendStudentMessage;

impl EndpointInfo for SendStudentMessage {
    type Record = StudentsRecord;

    type CallContext = StudentMessageInfo;

    const PATH: &str = "<ident>/homeworks/insertStudentMsg/";

    fn capabilities(_: &mut Self::CallContext) -> std::sync::Arc<[Box<dyn bees::capability::Capability>]> {
        Arc::new([])
    }

    async fn http_method(ctx: &mut Self::CallContext) -> HttpMethod {
        HttpMethod::new(HttpVerb::POST, Some(
            Body::new(JsonBody(
                json!(
                    {
                        "studentMsg": ctx.message
                    }
                )
            ))
        ))
    }

    async fn modify_url(url: reqwest::Url, StudentMessageInfo { info: HomeworkInfo { event_code, homework_id }, .. }: &mut Self::CallContext) -> reqwest::Url {
        url.join(&format!("{event_code}/{homework_id}")).unwrap()
    }
}

#[derive(Debug, HandlerStacks)]
#[stacks(
    Json: ~BaseHandler, IntoJson;
    Result<HomeworkItem, SpgError>: { pipe!(BaseHandler, IntoSelectJson::<HomeworkItem>::default()) } -> BaseHandler, IntoSelectJson<HomeworkItem>
)]
pub struct UploadStudentFile;

impl EndpointInfo for UploadStudentFile {
    type Record = StudentsRecord;

    type CallContext = UploadStudentFileInfo;

    const PATH: &str = "<ident>/homeworks/uploadStudentFile/";

    fn capabilities(_: &mut Self::CallContext) -> std::sync::Arc<[Box<dyn bees::capability::Capability>]> {
        Arc::new([])
    }

    async fn http_method(ctx: &mut Self::CallContext) -> HttpMethod {
        HttpMethod::new(HttpVerb::POST, Some(
            Body::new(JsonBody(
                json!(
                    {
                        "filename": ctx.filename,
                        "file": ctx.file
                    }
                )
            ))
        ))
    }

    async fn modify_url(url: reqwest::Url, UploadStudentFileInfo { info: HomeworkInfo { event_code, homework_id }, .. }: &mut Self::CallContext) -> reqwest::Url {
        url.join(&format!("{event_code}/{homework_id}")).unwrap()
    }
}

#[derive(Debug, HandlerStacks)]
#[stacks(
    Json: ~BaseHandler, IntoJson;
    Result<HomeworkItem, SpgError>: { pipe!(BaseHandler, IntoSelectJson::<HomeworkItem>::default()) } -> BaseHandler, IntoSelectJson<HomeworkItem>
)]
pub struct SetReadStatusTeacherMessage;

impl EndpointInfo for SetReadStatusTeacherMessage {
    type Record = StudentsRecord;

    type CallContext = SetReadStatusTeacherMessageInfo;

    const PATH: &str = "<ident>/homeworks/setTeacherMsgStatus/";

    fn capabilities(_: &mut Self::CallContext) -> std::sync::Arc<[Box<dyn bees::capability::Capability>]> {
        Arc::new([])
    }

    async fn http_method(ctx: &mut Self::CallContext) -> HttpMethod {
        HttpMethod::new(HttpVerb::POST, Some(
            Body::new(JsonBody(
                json!(
                    {
                        "messageRead": ctx.is_read
                    }
                )
            ))
        ))
    }

    async fn modify_url(url: reqwest::Url, SetReadStatusTeacherMessageInfo { info: HomeworkInfo { event_code, homework_id }, .. }: &mut Self::CallContext) -> reqwest::Url {
        url.join(&format!("{event_code}/{homework_id}")).unwrap()
    }
}

#[derive(Debug, HandlerStacks)]
#[stacks(
    Json: ~BaseHandler, IntoJson;
    Result<HomeworkItem, SpgError>: { pipe!(BaseHandler, IntoSelectJson::<HomeworkItem>::default()) } -> BaseHandler, IntoSelectJson<HomeworkItem>
)]
pub struct RemoveStudentFile;

impl EndpointInfo for RemoveStudentFile {
    type Record = StudentsRecord;

    type CallContext = RemoveStudentFileInfo;

    const PATH: &str = "<id-studente>/homeworks/removeStudentFile/";

    fn capabilities(_: &mut Self::CallContext) -> Arc<[Box<dyn bees::capability::Capability>]> {
        Arc::new([])
    }

    async fn http_method(_: &mut Self::CallContext) -> HttpMethod {
        HttpMethod::new_no_body(HttpVerb::POST)
    }

    async fn modify_url(url: reqwest::Url, RemoveStudentFileInfo { info: HomeworkInfo { event_code, homework_id }, .. }: &mut Self::CallContext) -> reqwest::Url {
        url.join(&format!("{event_code}/{homework_id}")).unwrap()
    }
}

pub struct RemoveStudentFileInfo {
    pub info: HomeworkInfo,
    pub file_id: i64
}

pub struct SetReadStatusTeacherMessageInfo {
    pub info: HomeworkInfo,
    pub is_read: bool,
}

pub struct UploadStudentFileInfo {
    pub info: HomeworkInfo,
    /// base64 of file
    pub filename: String,
    pub file: String
}

pub struct StudentMessageInfo {
    pub info: HomeworkInfo,
    pub message: String
}

pub struct HomeworkInfo {
    pub event_code: String,
    pub homework_id: i64,
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Homeworks {
    pub items: Vec<HomeworkItem>,
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HomeworkItem {
    pub evt_id: i64,
    pub evt_code: String,
    pub teacher_id: i64,
    pub teacher_name: String,
    pub homework_desc: String,
    pub homework_done: bool,
    pub expiry_date: String,
    pub subject_id: i64,
    pub subject_desc: String,
    pub last_student_msg: String,
    pub last_teacher_msg: String,
    pub new_messages: bool,

    // TODO: get someone to check whether these are right
    pub teacher_files: Vec<Vec<TeacherFile>>,
    pub teacher_links: Vec<Vec<TeacherLink>>,
    pub student_files: Vec<Vec<StudentFile>>,
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeacherFile {
    pub file_id: i64,
    pub file_name: String,
    pub attach_num: i64,
    pub note: String,
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeacherLink {
    pub file_id: i64,
    pub file_name: String,
    pub attach_num: i64,
    pub note: String,
    pub link: String,
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StudentFile {
    pub file_id: i64,
    pub file_name: String,
    pub attach_num: i64,
    pub note: String,
}
