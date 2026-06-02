use std::{ops::{Deref, DerefMut}, time::Duration};

use bees::{net::{Client, net_error::NetError, rate_limiter::RateLimiter}, provided::{capabilities::add_headers::AddHeaders, resources::updating_token::{Token, UpdatingToken}}, utils::error::Error};
use derive_more::{Display, Error, From};
use serde_json::Value;

use crate::{auth::{Ident, Login}, students::grades::{GradeCollection, Grades, Json}, utils::general::FlattenResult};
use bees::provided::resources::constant_res::ConstRes;

pub mod auth;
pub mod students;
pub mod utils;

#[derive(Debug, From, Error, Display)]
pub enum SpgError {
    #[display("{_0}")]
    RequestFailed(#[error(source)] NetError),

    #[display("{_0}")]
    ParseFailed(#[error(source)] serde_json::Error),
    
    #[display("Could not find the required field in the json.")]
    CouldNotFindRequiredField
}

pub struct Credentials {
    uid: String,
    password: String,
}

impl Credentials {
    pub fn new(uid: impl AsRef<str>, password: impl AsRef<str>) -> Self {
        Self {
            uid: uid.as_ref().to_string(),
            password: password.as_ref().to_string()
        }
    }
}

pub struct ApiClient {
    client: Client,
}

impl ApiClient {
    const UID: &str = "uid";
    const PSWD: &str = "password";
    const TKN: &str = "token";

    pub async fn new(credentials: Credentials) -> Self {
        let client = Self::_new(credentials);
        client._login().await;
        client
    }

    fn _new(Credentials { uid, password }: Credentials) -> Self {
        let client = Client::new(reqwest::Client::new(), RateLimiter::new(2.0, 2));

        client
            .resource_manager
            .add_resource(ConstRes::new(Self::UID, uid));
        client
            .resource_manager
            .add_resource(ConstRes::new(Self::PSWD, password));

        ApiClient { client }
    }

    /// returns true if it logged in for the first time, and returns false if it updated the token
    async fn _login(&self) -> bool {
        if !self.resource_manager.contains(Self::TKN) {
            let (starting_token, Ident(ident)) = self.client.run_endpoint::<Login, Result<(Token, Ident), SpgError>>().await.unwrap().unwrap();


            let token = UpdatingToken::<Login, SpgError>::new_start_with(
                Self::TKN,
                starting_token,
                Duration::from_mins(30),
                self.client.clone(),
            );

            self.client.resource_manager.add_resource(ConstRes::new("ident", ident.trim_matches(|c: char| c.is_alphabetic())));
            self.client.resource_manager.add_resource(token);
            true
        } else {
            let token = self.client.resource_manager.get_resource(Self::TKN).expect("did the if stmt just lie to me");
            let _ = token.downcast_ref::<UpdatingToken<Login, SpgError>>().expect("i already know this is UpdatingToken<Login>").force_update().await;
            false
        }
    }

    pub async fn grades(&self) -> Result<Result<GradeCollection, SpgError>, Error> {
        self.client.run_endpoint::<Grades, Result<GradeCollection, SpgError>>().await
    }

    pub async fn grades_verbatim(&self) -> Result<Value, Error> {
        self.client.run_endpoint::<Grades, Json>().await.flatten().map(|x| x.unwrap())
    }
}

impl Deref for ApiClient {
    type Target = Client;

    fn deref(&self) -> &Self::Target {
        &self.client
    }
}

impl DerefMut for ApiClient {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.client
    }
}

pub fn universal_headers() -> AddHeaders {
    AddHeaders(vec![
        ("Content-Type".into(), "application/json".into()),
        ("User-Agent".into(), "CVVS/std/4.1.7 Android/10".into()), // fake being a phone
        ("Z-Dev-ApiKey".into(), "Tg1NWEwNGIgIC0K".into()), // static key to access the API
        ("ContentsDiary-Type".into(), "application/json".into()),
    ])
}

pub fn headers_token() -> AddHeaders {
    AddHeaders(vec![
        ("Content-Type".into(), "application/json".into()),
        ("User-Agent".into(), "CVVS/std/4.1.7 Android/10".into()), // fake being a phone
        ("Z-Dev-ApiKey".into(), "Tg1NWEwNGIgIC0K".into()), // static key to access the API
        ("ContentsDiary-Type".into(), "application/json".into()),
        ("Z-Auth-Token".into(), "<token>".into()), // authentication token
    ])
}