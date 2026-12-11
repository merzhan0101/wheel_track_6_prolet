use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    // версия статики для сброса кэша браузера при каждой пересборке
    let ts = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    println!("cargo:rustc-env=BUILD_VERSION={}", ts);
}