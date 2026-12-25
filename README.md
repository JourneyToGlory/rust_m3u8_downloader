# M3U8 Downloader

一个用 Rust 编写的命令行 HLS / M3U8 视频下载工具，支持 Windows、macOS 和 Linux。

## 功能

- 解析 Master Playlist 和 Media Playlist，自动处理相对地址与跳转后的真实地址
- 多清晰度选择：交互式方向键菜单（默认），或 `-q best` / `-q worst` 自动选择
- 支持独立音轨（`EXT-X-MEDIA`）：画面与声音分开下载后自动合并
- 支持 `EXT-X-BYTERANGE` 分段下载、`EXT-X-MAP`（fMP4 初始化分片）
- 支持合法的 AES-128 加密播放列表（`METHOD=NONE` 与密钥切换也能识别）
- 分片并发下载，可调并发数，带终端进度条；下载失败自动重试
- 使用 FFmpeg 重新封装为 `.mp4`（`-c copy`，不重新编码、不损失画质）
- 支持 Ctrl+C 取消任务

## 依赖

- [Rust](https://rustup.rs/)（构建时需要）
- [FFmpeg](https://ffmpeg.org/)（运行时需要）：把 `ffmpeg.exe`（Windows）或 `ffmpeg`（macOS / Linux）放在和本程序相同的目录，或加入系统 `PATH`。建议使用 LGPL 构建版本。

## 构建

```bash
cargo build --release
```

编译完成后程序位于 `target/release/m3u8dl.exe`（Windows）或 `target/release/m3u8dl`（macOS / Linux）。

## 用法

> **重要：如果网址里带有 `&`、`?`、`%` 等字符，必须用双引号把整个网址包起来！**
> 命令行会把 `&` 当成命令分隔符，不加引号会导致网址被截断并报错。

```bash
# 推荐写法：整个 URL 用双引号包起来
m3u8dl.exe "https://example.com/video/index.m3u8?appId=ncat&sign=xxxx&timestamp=123&ref=0"

# 用 cargo run 时，用 -- 把 cargo 参数和程序参数隔开
cargo run -- "https://example.com/video/index.m3u8?appId=ncat&sign=xxxx&timestamp=123&ref=0"
```

PowerShell 和 bash 下同样需要双引号（bash 中 `&` 会把命令放到后台，PowerShell 中 `&` 是调用运算符）。

### 参数

| 参数 | 说明 | 默认值 |
| --- | --- | --- |
| `<URL>` | M3U8 播放列表地址（必填，建议加双引号） | - |
| `-o, --output <DIR>` | 视频输出目录 | `./downloads` |
| `-t, --threads <N>` | 并发下载数（1-64） | `8` |
| `-u, --user-agent <UA>` | 自定义 User-Agent | 默认浏览器标识 |
| `-c, --cookie <COOKIE>` | 请求携带的 Cookie | 不携带 |
| `-H, --header <K: V>` | 自定义请求头，可多次使用 | - |
| `-q, --quality <MODE>` | 清晰度选择策略：`ask` / `best` / `worst` | `ask` |
| `-h, --help` | 显示帮助 | - |
| `-V, --version` | 显示版本 | - |

### 示例

```bash
# 交互式选择清晰度（↑↓ 移动，回车确认）
m3u8dl.exe "https://example.com/video/index.m3u8"

# 自动选择最高画质，保存到 D:\videos，并发 16
m3u8dl.exe "https://example.com/video/index.m3u8" -q best -o "D:\videos" -t 16

# 带 Referer 和 Cookie 的请求
m3u8dl.exe "https://example.com/video/index.m3u8" -c "session=abc" -H "Referer: https://example.com/"
```

下载完成后，输出目录中会生成 `output.mp4`（已存在时自动命名为 `output_1.mp4`、`output_2.mp4`……，不会覆盖旧文件）。

## 免责声明

本项目是一个通用的 HLS 下载工具，仅用于下载用户拥有权利或已经获得授权的媒体内容。

本项目不提供也不会实现任何 DRM 破解、绕过付费订阅、绕过登录/访问权限或版权保护措施的功能。请遵守当地法律法规及内容平台的服务条款。

## 第三方组件

本项目调用 FFmpeg 处理音视频合并与封装，FFmpeg 采用 LGPL / GPL 许可证（取决于所用构建版本），详见 [FFmpeg](https://ffmpeg.org/legal.html)。本项目不包含 FFmpeg 二进制文件，请自行安装。
