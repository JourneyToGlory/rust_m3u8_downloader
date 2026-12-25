use anyhow::Result;
use clap::{Parser, ValueEnum};
use std::path::PathBuf;
use url::Url;

#[derive(Parser, Debug)]
#[command(
    version,
    // 关键配置：直接输入文件名（不带任何参数）时，自动打印 help 信息并退出
    arg_required_else_help = true,
    max_term_width = 80,
    next_line_help = true,
)]
pub struct Cli {
    /// M3U8 播放列表的 URL 地址（必填）
    #[arg(value_parser = parse_url)]
    pub url: Url,

    /// 视频输出目录
    #[arg(short, long, default_value = "./downloads")]
    pub output: PathBuf,

    /// 并发下载线程数（协程数）

    #[arg(short, long, default_value_t = 8, value_parser = clap::value_parser!(u8).range(1..=64))]
    pub threads: u8,
    /// 自定义请求头 User-Agent（不传则使用默认浏览器标识）
    #[arg(short = 'u', long)]
    pub user_agent: Option<String>,

    /// 请求携带的 Cookie 字符串（不传则不携带）
    #[arg(short, long)]
    pub cookie: Option<String>,

    /// 自定义 HTTP Header，格式为 "Key: Value"，可多次使用（如 -H "Referer: https://a.com" -H "Origin: https://a.com"）
    #[arg(short = 'H', long = "header")]
    pub headers: Vec<String>,

    /// 当 URL 返回多清晰度（Master Playlist）时的选择策略
    #[arg(short, long, value_enum, default_value_t = QualityMode::Ask)]
    pub quality: QualityMode,
}

/// 清晰度选择策略
#[derive(ValueEnum, Clone, Debug)]
pub enum QualityMode {
    /// 交互式菜单，列出所有清晰度让用户手动输入序号选择（默认）
    Ask,
    /// 自动选择最高画质
    Best,
    /// 自动选择最低画质
    Worst,
}

/// 只接受完整的 http / https 网址
pub fn parse_url(s: &str) -> Result<Url, String> {
    // Url::parse 很宽松，"https:a.com" 也会放行，这里先拦掉
    if !s.contains("://") {
        return Err("网址要写完整，例如 https://a.com/index.m3u8".into());
    }
    let url = Url::parse(s).map_err(|e| format!("网址格式不对：{e}"))?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err("网址必须以 http:// 或 https:// 开头".into());
    }
    Ok(url)
}
