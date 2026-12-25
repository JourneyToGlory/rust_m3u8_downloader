use std::collections::HashMap;

use anyhow::{Result, anyhow, bail};
use quick_m3u8::config::ParsingOptions;
use quick_m3u8::tag::KnownTag;
use quick_m3u8::tag::hls::Tag;
use quick_m3u8::{HlsLine, Reader};
use url::Url;

/// 一种清晰度
pub struct Variant {
    pub url: Url,
    pub bandwidth: u64,
    pub resolution: Option<(u64, u64)>,
    pub audio: Option<Url>, // 声音单独存放时才有
}

/// 解密信息
pub struct Key {
    pub url: Url,
    pub iv: [u8; 16],
}

/// 一个要下载的分片
pub struct Part {
    pub url: Url,
    pub range: Option<(u64, u64)>, // 只取文件的一段：(起点, 长度)
    pub key: Option<Key>,
}

pub struct Media {
    pub parts: Vec<Part>,
    pub live: bool,
}

pub enum Playlist {
    Master(Vec<Variant>),
    Media(Media),
}

pub fn parse(text: &str, base: &Url) -> Result<Playlist> {
    let mut reader = Reader::from_str(text, ParsingOptions::default());
    let mut variants = Vec::new();
    let mut audios: HashMap<String, Url> = HashMap::new();
    let mut pending = None; // STREAM-INF 的信息，等下一行地址
    let mut media = Media {
        parts: Vec::new(),
        live: true,
    };
    let mut seq = 0u64;
    let mut key: Option<(Url, Option<u128>)> = None;
    let mut byterange: Option<(u64, Option<u64>)> = None;
    let mut next_start = 0u64;
    let mut is_segment = false;

    let make_key = |key: &Option<(Url, Option<u128>)>, seq: u64| {
        key.as_ref().map(|(url, iv)| Key {
            url: url.clone(),
            iv: iv.unwrap_or(seq as u128).to_be_bytes(), // 没写 IV 就用分片序号
        })
    };

    while let Some(line) = reader.read_line().map_err(|e| anyhow!("解析失败：{e}"))? {
        match line {
            HlsLine::KnownTag(KnownTag::Hls(tag)) => match tag {
                Tag::StreamInf(s) => {
                    let res = s.resolution().map(|r| (r.width, r.height));
                    pending = Some((s.bandwidth(), res, s.audio().map(str::to_string)));
                }
                Tag::Media(m) if m.media_type().to_string() == "AUDIO" => {
                    if let Some(uri) = m.uri() {
                        let url = base.join(uri)?;
                        // 同一组有多条声音时，优先默认的那条
                        if m.default() || !audios.contains_key(m.group_id()) {
                            audios.insert(m.group_id().to_string(), url);
                        }
                    }
                }
                Tag::MediaSequence(s) => seq = s.media_sequence(),
                Tag::Endlist(_) => media.live = false,
                Tag::Inf(_) => is_segment = true,
                Tag::Byterange(b) => byterange = Some((b.length(), b.offset())),
                Tag::Key(k) => {
                    key = match k.method().to_string().as_str() {
                        "NONE" => None,
                        "AES-128" if k.keyformat() == "identity" => {
                            let uri = k.uri().ok_or_else(|| anyhow!("加密信息缺少密钥地址"))?;
                            let iv = match k.iv() {
                                Some(v) => Some(u128::from_str_radix(
                                    v.trim_start_matches("0x").trim_start_matches("0X"),
                                    16,
                                )?),
                                None => None,
                            };
                            Some((base.join(uri)?, iv))
                        }
                        _ => bail!(
                            "这个视频有版权保护（DRM），本工具下不了，请用官方的播放或下载方式"
                        ),
                    };
                }
                Tag::Map(m) => {
                    //media.fmp4 = true;
                    media.parts.push(Part {
                        url: base.join(m.uri())?,
                        range: m.byterange().map(|b| (b.offset, b.length)),
                        key: make_key(&key, seq),
                    });
                }
                _ => {}
            },
            HlsLine::Uri(uri) => {
                let url = base.join(uri.as_ref())?;
                if let Some((bandwidth, resolution, group)) = pending.take() {
                    variants.push((
                        Variant {
                            url,
                            bandwidth,
                            resolution,
                            audio: None,
                        },
                        group,
                    ));
                } else if std::mem::take(&mut is_segment) {
                    let range = byterange.take().map(|(len, offset)| {
                        let start = offset.unwrap_or(next_start);
                        next_start = start + len;
                        (start, len)
                    });
                    media.parts.push(Part {
                        url,
                        range,
                        key: make_key(&key, seq),
                    });
                    seq += 1;
                }
            }
            _ => {}
        }
    }

    if variants.is_empty() {
        return Ok(Playlist::Media(media));
    }
    let mut list: Vec<Variant> = variants
        .into_iter()
        .map(|(mut v, group)| {
            v.audio = group.and_then(|g| audios.get(&g).cloned());
            v
        })
        .collect();
    // 有画面的选项存在时，去掉纯声音的选项
    if list.iter().any(|v| v.resolution.is_some()) {
        list.retain(|v| v.resolution.is_some());
    }
    list.sort_by(|a, b| b.bandwidth.cmp(&a.bandwidth));
    Ok(Playlist::Master(list))
}
