use std::path::{Path, PathBuf};
use std::process::Stdio;

use anyhow::{Context, Result, bail};

/// 先找程序旁边的 ffmpeg，找不到再交给系统 PATH
pub fn find_ffmpeg() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let name = if cfg!(windows) {
                "ffmpeg.exe"
            } else {
                "ffmpeg"
            };
            let beside = dir.join(name);
            if beside.exists() {
                return beside;
            }
        }
    }
    PathBuf::from("ffmpeg")
}

/// 把画面（以及可选的单独声音）合并成一个 mp4，只搬数据不重新编码
pub async fn mux(video: &Path, audio: Option<&Path>, output: &Path) -> Result<()> {
    let mut cmd = tokio::process::Command::new(find_ffmpeg());
    cmd.arg("-y")
        .arg("-hide_banner")
        .arg("-loglevel")
        .arg("error")
        .arg("-i")
        .arg(video);

    if let Some(a) = audio {
        cmd.arg("-i").arg(a);
        // 明确指定：画面取第一个输入，声音取第二个输入
        cmd.arg("-map").arg("0:v:0").arg("-map").arg("1:a:0");
    }

    cmd.arg("-c").arg("copy").arg(output);

    let out = cmd
        .stdin(Stdio::null())
        .output()
        .await
        .context("启动 ffmpeg 失败，请确认它和本程序在同一目录或已加入 PATH")?;

    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        bail!("ffmpeg 合并失败：{}", err.trim());
    }
    Ok(())
}
