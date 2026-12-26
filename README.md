# M3U8 Downloader

一个用 Rust 编写的命令行 HLS / M3U8 视频下载工具，支持 Windows、macOS 和 Linux。

## 下载安装（普通用户推荐）

直接到 [Releases](https://github.com/JourneyToGlory/rust_m3u8_downloader/releases) 下载对应系统的压缩包，解压即可使用，**不需要自己安装 FFmpeg**——发布包里已经带好了：

| 系统 | 下载文件 | 压缩包内包含 |
| --- | --- | --- |
| Windows 10 及以上（64 位） | `m3u8dl-<版本>-x86_64-pc-windows-msvc.zip` | `m3u8dl.exe`、`ffmpeg.exe`、`LICENSE-FFMPEG.txt`、`README.md` |
| Linux（64 位） | `m3u8dl-<版本>-x86_64-unknown-linux-gnu.tar.gz` | `m3u8dl`、`ffmpeg`、`LICENSE-FFMPEG.txt`、`README.md` |
| macOS Intel 芯片 | `m3u8dl-<版本>-x86_64-apple-darwin.tar.gz` | `m3u8dl`、`ffmpeg`、`LICENSE-FFMPEG.txt`、`README.md` |
| macOS Apple 芯片 | `m3u8dl-<版本>-aarch64-apple-darwin.tar.gz` | `m3u8dl`、`ffmpeg`、`LICENSE-FFMPEG.txt`、`README.md` |

> macOS 提示：如果系统提示“无法验证开发者”，右键点击程序选择“打开”，或在终端执行 `xattr -d com.apple.quarantine m3u8dl`。

## 功能

- 解析 Master Playlist 和 Media Playlist，自动处理相对地址与跳转后的真实地址
- 多清晰度选择：交互式方向键菜单（默认），或 `-q best` / `-q worst` 自动选择
- 支持独立音轨（`EXT-X-MEDIA`）：画面与声音分开下载后自动合并
- 支持 `EXT-X-BYTERANGE` 分段下载、`EXT-X-MAP`（fMP4 初始化分片）
- 支持合法的 AES-128 加密播放列表（`METHOD=NONE` 与密钥切换也能识别）
- 分片并发下载，可调并发数，带终端进度条；下载失败自动重试
- 使用 FFmpeg 重新封装为 `.mp4`（`-c copy`，不重新编码、不损失画质）
- 支持 Ctrl+C 取消任务

## 从源码构建

克隆或下载源码后，仓库源码本身**不包含 FFmpeg 二进制文件**（避免仓库体积膨胀）。自己编译运行需要自备 FFmpeg：

- **Rust**：安装 [rustup](https://rustup.rs/) 后执行：

  ```bash
  cargo build --release
  ```

  编译完成后程序位于 `target/release/m3u8dl.exe`（Windows）或 `target/release/m3u8dl`（macOS / Linux）。

- **FFmpeg（运行源码构建的 `m3u8dl` 时必需）**，二选一获取：

  1. **从本项目的 Releases 发布包里拿**：下载对应系统的压缩包，解压出其中的 `ffmpeg.exe`（Windows）或 `ffmpeg`（macOS / Linux）；
  2. **自行下载 LGPL 版本**：
     - Windows：到 [BtbN/FFmpeg-Builds Releases](https://github.com/BtbN/FFmpeg-Builds/releases) 下载 **`ffmpeg-master-latest-win64-lgpl.zip`**（认准文件名里的 **`lgpl`**，不要下 `gpl`），解压后取 `bin/ffmpeg.exe`；
     - Linux：同一页面下载 **`ffmpeg-master-latest-linux64-lgpl.tar.xz`**，解压后取 `bin/ffmpeg`；
     - macOS：可用 Releases 包里自带的 `ffmpeg`，或按 FFmpeg 官方文档从源码编译并关闭 GPL 选项（`./configure --disable-gpl`）。

- **FFmpeg 放哪里**：程序启动 FFmpeg 时的查找顺序是——
  1. 优先找**和 `m3u8dl` 可执行文件同目录**的 `ffmpeg.exe` / `ffmpeg`；
  2. 找不到再到系统 `PATH` 里找 `ffmpeg`。

  所以用 `cargo run` 调试源码时，把 `ffmpeg.exe` 放到 **`target/debug/`**（和生成的 `m3u8dl.exe` 同目录）；用 `cargo build --release` 产出后放到 `target/release/`；或者放进系统 `PATH` 也可以。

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

## 第三方组件与许可证

本项目调用 FFmpeg 处理音视频合并与封装。

- **源码仓库**：不包含任何 FFmpeg 二进制文件。
- **GitHub Releases 发布包**：由 GitHub Actions 自动附带 **LGPL 版本**的 FFmpeg（不含 GPL 组件）：
  - Windows / Linux 包内的 FFmpeg 来自 [BtbN/FFmpeg-Builds](https://github.com/BtbN/FFmpeg-Builds/releases) 的 `lgpl` 构建；
  - macOS 包内的 FFmpeg 由 Actions 使用 FFmpeg 8.1 官方源码以 `--disable-gpl --disable-nonfree` 配置编译；
  - 每个发布包均附带 `LICENSE-FFMPEG.txt`（FFmpeg 的 LGPL 许可证文本）。
- **FFmpeg 源码**：https://github.com/FFmpeg/FFmpeg ，许可证说明：https://ffmpeg.org/legal.html
- 本项目仅以独立进程方式调用 `ffmpeg` 可执行文件，本项目自身代码与 FFmpeg 的许可证相互独立。
