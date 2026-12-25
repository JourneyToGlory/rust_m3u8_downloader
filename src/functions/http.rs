use std::time::Duration;

use anyhow::{ensure, Context, Result};
use reqwest::header::{HeaderMap, HeaderName, HeaderValue, COOKIE, RANGE};
use reqwest::{Client, StatusCode};
use url::Url;

use super::args::Cli;

const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 \
    (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36";

pub fn create_client(args: &Cli) -> Result<Client> {
    let mut headers = HeaderMap::new();
    if let Some(c) = &args.cookie {
        headers.insert(COOKIE, HeaderValue::from_str(c).context("Cookie 里有不允许的字符")?);
    }
    for h in &args.headers {
        let (name, value) = h
            .split_once(':')
            .with_context(|| format!("请求头格式应为 \"名称: 值\"，收到的是 {h}"))?;
        headers.append(
            HeaderName::from_bytes(name.trim().as_bytes())?,
            HeaderValue::from_str(value.trim())?,
        );
    }
    Client::builder()
        .user_agent(args.user_agent.as_deref().unwrap_or(UA))
        .default_headers(headers)
        .connect_timeout(Duration::from_secs(8))
        .read_timeout(Duration::from_secs(30))
        .build()
        .context("创建 HTTP 客户端失败")
}

/// 取 m3u8 文字，同时返回跳转后的地址
pub async fn get_text(client: &Client, url: &Url) -> Result<(String, Url)> {
    let mut resp = client.get(url.clone()).send().await?.error_for_status()?;
    let final_url = resp.url().clone();
    let mut data = Vec::new();
    while let Some(chunk) = resp.chunk().await? {
        data.extend_from_slice(&chunk);
        ensure!(data.len() <= 10 * 1024 * 1024, "内容超过 10MB，不像 m3u8");
    }
    let text = String::from_utf8(data).context("返回的不是文字内容")?;
    let text = text.trim_start_matches('\u{feff}').to_string();
    ensure!(text.starts_with("#EXTM3U"), "这个地址返回的不是 m3u8：{final_url}");
    Ok((text, final_url))
}

/// 下载二进制内容，失败最多试 3 次。range 是 (起点, 长度)
pub async fn get_bytes(client: &Client, url: &Url, range: Option<(u64, u64)>) -> Result<Vec<u8>> {
    let mut wait = 1;
    loop {
        match try_get(client, url, range).await {
            Ok(data) => return Ok(data),
            Err(e) if wait >= 3 => return Err(e),
            Err(_) => tokio::time::sleep(Duration::from_secs(wait)).await,
        }
        wait += 1;
    }
}

async fn try_get(client: &Client, url: &Url, range: Option<(u64, u64)>) -> Result<Vec<u8>> {
    let mut req = client.get(url.clone());
    if let Some((start, len)) = range {
        req = req.header(RANGE, format!("bytes={start}-{}", start + len - 1));
    }
    let resp = req.send().await?.error_for_status()?;
    if range.is_some() {
        ensure!(resp.status() == StatusCode::PARTIAL_CONTENT, "服务器不支持分段下载");
    }
    Ok(resp.bytes().await?.to_vec())
}
