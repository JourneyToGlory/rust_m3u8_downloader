mod functions;

use clap::Parser;

use crate::functions::{args::Cli, download, http};

#[tokio::main]
async fn main() {
    let args = Cli::parse();

    // 第二次按 Ctrl+C 强制退出
    tokio::spawn(async {
        let _ = tokio::signal::ctrl_c().await;
        eprintln!("\n正在停止（再按一次 Ctrl+C 强制退出）");
        let _ = tokio::signal::ctrl_c().await;
        std::process::exit(130);
    });

    // 下载和等 Ctrl+C 同时进行，谁先结束听谁的
    let result = tokio::select! {
        result = async { download::run(&http::create_client(&args)?, &args).await } => result,
        _ = tokio::signal::ctrl_c() => Err(anyhow::anyhow!("下载已取消")),
    };

    if let Err(e) = result {
        eprintln!("错误：{e:#}");
        std::process::exit(1);
    }
}
