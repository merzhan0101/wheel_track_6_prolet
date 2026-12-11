use crate::db as db;
use actix_web::cookie::time::macros::datetime;
use chrono::{NaiveDateTime, NaiveDate, NaiveTime};
use serde::{Serialize, Deserialize};
use std::default;

//АВТОРИЗАЦИЯ
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UserData{
    pub login :Option<String>,
    pub fio: Option<String>,
    pub place_name: Option<String>,
    pub route: Option<String>,
    pub edit_route: Option<String>,
    pub downtime_route: Option<String>,
    pub place_id: Option<i32>,
    pub post_id: Option<i32>,
    pub allowed_pages: Vec<String>,
}