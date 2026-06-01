use std::{any::Any, ops::{Deref, DerefMut}, sync::Arc, time::Duration};

use bees::{handlers::BaseHandler, net::{Client, net_error::NetError, rate_limiter::RateLimiter}, provided::resources::updating_token::{Token, UpdatingToken}, utils::error::Error};
use serde_json::Value;

use crate::{auth::{Ident, Login}, grades::{GradeCollection, Grades, Json, ParseError}, utils::general::FlattenResult};
use bees::provided::resources::constant_res::ConstRes;

pub mod auth;
pub mod grades;
pub mod utils;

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
            let (starting_token, Ident(ident)) = self.client.run_endpoint::<Login, Result<(Token, Ident), ParseError>>().await.unwrap().unwrap();


            let token = UpdatingToken::<Login, ParseError>::new_start_with(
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
            let _ = token.downcast_ref::<UpdatingToken<Login, ParseError>>().expect("i already know this is UpdatingToken<Login>").force_update().await;
            false
        }
    }

    pub async fn grades(&self) -> Result<Result<GradeCollection, ParseError>, Error> {
        self.client.run_endpoint::<Grades, Result<GradeCollection, ParseError>>().await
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