use std::collections::HashMap;
use std::fs::{self, File};
use std::path::{Path, PathBuf};

use aes::cipher::{BlockDecryptMut, KeyIvInit, block_padding::Pkcs7};
use anyhow::{Context, Result, anyhow, bail, ensure};
use futures::{StreamExt, TryStreamExt, stream};
use indicatif::{ProgressBar, ProgressStyle};
use reqwest::Client;
use url::Url;

use super::args::Cli;
use super::playlist::{self, Media, Playlist};
use super::{ffmpeg, http, select};

/// 总流程：读列表 →（选清晰度）→ 下载 → 合并
pub async fn run(client: &Client, args: &Cli) -> Result<()> {
    let (video, audio) = load(client, args).await?;
    ensure!(!video.parts.is_empty(), "没有可下载的分片");
    if video.live {
        println!("注意：这是直播，只下载当前列表里已有的部分");
    }

    fs::create_dir_all(&args.output).context("无法创建输出目录")?;
    let temp = TempDir::new(&args.output)?;
    let threads = usize::from(args.threads);

    let video_tmp = download(client, &video, &temp.0, "video", threads).await?;
    let audio_tmp = match &audio {
        Some(a) => Some(download(client, a, &temp.0, "audio", threads).await?),
        None => None,
    };

    // 用 FFmpeg 合并画面和（可选的）声音，先输出到临时目录
    let muxed = temp.0.join("output.mp4");
    ffmpeg::mux(&video_tmp, audio_tmp.as_deref(), &muxed).await?;

    // 全部成功后才移到输出目录
    let output = claim_path(&args.output, "output")?;
    fs::rename(&muxed, &output)?;
    println!("完成：{}", output.display());
    Ok(())
}

/// 返回要下载的画面列表，以及单独的声音列表（如果有）
async fn load(client: &Client, args: &Cli) -> Result<(Media, Option<Media>)> {
    let (text, base) = http::get_text(client, &args.url).await?;
    let list = match playlist::parse(&text, &base)? {
        Playlist::Media(m) => return Ok((m, None)),
        Playlist::Master(list) => list,
    };
    let chosen = select::choose(list, &args.quality).await?;
    let video = load_media(client, &chosen.url).await?;
    let audio = match &chosen.audio {
        Some(url) => Some(load_media(client, url).await?),
        None => None,
    };
    Ok((video, audio))
}

async fn load_media(client: &Client, url: &Url) -> Result<Media> {
    let (text, base) = http::get_text(client, url).await?;
    match playlist::parse(&text, &base)? {
        Playlist::Media(m) => Ok(m),
        Playlist::Master(_) => bail!("清晰度列表里又套了一个清晰度列表"),
    }
}

/// 并发下载全部分片，按顺序合并，返回合并后的临时文件
async fn download(
    client: &Client,
    media: &Media,
    dir: &Path,
    name: &str,
    threads: usize,
) -> Result<PathBuf> {
    // 先把用到的密钥取回来
    let mut keys: HashMap<Url, Vec<u8>> = HashMap::new();
    for key in media.parts.iter().filter_map(|p| p.key.as_ref()) {
        if !keys.contains_key(&key.url) {
            let data = http::get_bytes(client, &key.url, None)
                .await
                .context("取密钥失败")?;
            ensure!(data.len() == 16, "密钥长度不对，可能需要带 Cookie 或请求头");
            keys.insert(key.url.clone(), data);
        }
    }

    let bar = ProgressBar::new(media.parts.len() as u64);
    bar.set_style(
        ProgressStyle::with_template(
            "{prefix} [{elapsed_precise}] {bar:30.cyan/blue} {pos}/{len}，进度：{percent}% ，剩余：{eta}",
        )?
        .progress_chars("━╸ "),
    );
    bar.set_prefix(if name == "video" {
        "画面："
    } else {
        "声音："
    });

    let files: Vec<PathBuf> = (0..media.parts.len())
        .map(|i| dir.join(format!("{name}_{i:06}")))
        .collect();

    stream::iter(media.parts.iter().zip(&files).enumerate())
        .map(|(i, (part, file))| {
            let (keys, bar) = (&keys, &bar);
            async move {
                let mut data = http::get_bytes(client, &part.url, part.range)
                    .await
                    .with_context(|| format!("第 {} 个分片下载失败", i + 1))?;
                if let Some(key) = &part.key {
                    let cipher =
                        cbc::Decryptor::<aes::Aes128>::new_from_slices(&keys[&key.url], &key.iv)
                            .map_err(|e| anyhow!("密钥不对：{e}"))?;
                    let len = cipher
                        .decrypt_padded_mut::<Pkcs7>(&mut data)
                        .map_err(|_| anyhow!("第 {} 个分片解密失败", i + 1))?
                        .len();
                    data.truncate(len);
                }
                fs::write(file, data)?;
                bar.inc(1);
                anyhow::Ok(())
            }
        })
        .buffer_unordered(threads)
        .try_collect::<()>()
        .await?;
    bar.finish();

    let merged = dir.join(format!("{name}_merged"));
    let mut out = File::create(&merged)?;
    for file in &files {
        std::io::copy(&mut File::open(file)?, &mut out)?;
        // TODO: 调试阶段先保留分片文件，确认后再恢复
        //fs::remove_file(file)?; // 边合并边删，少占磁盘
        tokio::task::yield_now().await; // 让 Ctrl+C 有机会生效
    }
    Ok(merged)
}

/// 原子地抢占一个还没被占用的文件名：output.mp4、output_1.mp4……
/// 用 create_new 创建空占位文件，操作系统保证并发时只有一个进程能成功
fn claim_path(dir: &Path, stem: &str) -> Result<PathBuf> {
    let mut n = 0u32;
    loop {
        let name = if n == 0 {
            format!("{stem}.mp4")
        } else {
            format!("{stem}_{n}.mp4")
        };
        let path = dir.join(name);
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(_) => return Ok(path),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => n += 1,
            Err(e) => {
                return Err(e).with_context(|| format!("无法创建输出文件 {}", path.display()));
            }
        }
    }
}

/// 临时目录：不管成功、出错还是取消，离开时都删除
struct TempDir(PathBuf);

impl TempDir {
    fn new(base: &Path) -> Result<Self> {
        // 进程号 + 毫秒时间戳；create_dir 遇到同名会报错，不会悄悄共用
        let millis = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let path = base.join(format!(".tmp_segments_{}_{}", std::process::id(), millis));
        fs::create_dir(&path).context("无法创建临时目录")?;
        Ok(Self(path))
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        // TODO: 调试阶段先不自动清理，确认下载结果正确后再恢复
        // if let Err(e) = fs::remove_dir_all(&self.0) {
        //     eprintln!("清理失败，请手动删除 {}：{e}", self.0.display());
        // }
        println!("临时目录保留在：{}", self.0.display());
    }
}
