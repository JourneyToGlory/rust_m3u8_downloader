use anyhow::{Result, anyhow};
use dialoguer::{Select, theme::ColorfulTheme};

use super::args::QualityMode;
use super::playlist::Variant;

/// 列表已经按清晰度从高到低排好
pub async fn choose(mut list: Vec<Variant>, mode: &QualityMode) -> Result<Variant> {
    let index = match mode {
        QualityMode::Best => 0,
        QualityMode::Worst => list.len() - 1,
        QualityMode::Ask if list.len() == 1 => 0,
        QualityMode::Ask => ask(&list).await?,
    };
    Ok(list.swap_remove(index))
}

async fn ask(list: &[Variant]) -> Result<usize> {
    let labels: Vec<String> = list
        .iter()
        .map(|v| {
            let size = v
                .resolution
                .map(|(w, h)| format!("{w}x{h}"))
                .unwrap_or_else(|| "未标分辨率".into());
            format!("{size}  {} kbps", v.bandwidth / 1000)
        })
        .collect();

    // 菜单是阻塞操作，放到阻塞线程池里等，不卡住 tokio 主线程
    let picked = tokio::task::spawn_blocking(move || {
        Select::with_theme(&ColorfulTheme::default())
            .with_prompt("选择清晰度（↑↓ 移动，回车确认）")
            .items(&labels)
            .default(0)
            .interact()
    })
    .await
    .map_err(|e| anyhow!("等待选择失败：{e}"))?
    .map_err(|e| anyhow!("已取消选择：{e}"))?;

    Ok(picked)
}
