use dotenvy::dotenv;
use std::env;

pub fn load_env() {
    dotenv().ok();
}

pub fn get_value(key: String) -> Option<String> {
    let value = env::var(key);

    match value {
        Ok(v) => Some(v),
        Err(_) => None,
    }
}

pub fn get_value_and_stop_if_not_exists(key: String) -> String {
    let res = get_value(key);

    res.expect("Value not defined")
}
