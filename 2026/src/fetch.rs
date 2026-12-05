use std::{env, str::pattern::Pattern, sync::Arc};

use cached::macros::concurrent_cached;
use reqwest::{Url, blocking::Client, cookie::Jar};

const YEAR: usize = 2026;

#[concurrent_cached(
    disk = true,
    disk_dir = "/tmp/aoc_cache",
    ttl_secs = 2_678_400,
    map_error = |e| format!("{e:?}")
)]
pub fn fetch(lv: usize, #[cached_skip] p: impl Pattern) -> Result<Vec<String>, String> {
    let jar = Arc::new(Jar::default());
    jar.add_cookie_str(
        &format!(
            "session={}",
            env::var("AOC_SESSION").unwrap()
        ),
        &Url::parse("https:///adventofcode.com").unwrap(),
    );

    let mut ret: Vec<String> = Client::builder()
        .cookie_provider(jar)
        .build()
        .unwrap()
        .get(format!("https://adventofcode.com/{YEAR}/day/{lv}/input"))
        .send()
        .unwrap()
        .text()
        .unwrap()
        .split(p)
        .map(|s| s.to_string())
        .collect();
    if ret.last().unwrap().is_empty() {
        ret.pop();
    }
    Ok(ret)
}
