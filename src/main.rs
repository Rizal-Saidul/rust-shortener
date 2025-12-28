use std::{collections::HashMap, sync::{Arc, RwLock}};

use serde::{Deserialize, Serialize};

type Db = Arc<RwLock<HashMap<String, String>>>;

#[derive(Deserialize)]
struct CreateRequest {
    url: String
}

#[derive(Serialize)]
struct CreateResponse {
    short_url: String
}
#[tokio::main]
fn main() {
}
