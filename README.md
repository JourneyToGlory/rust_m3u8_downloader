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

## 从源码构建（开发者）

> **注意：源码仓库里没有 FFmpeg！** 自己从源码编译运行，必须手动下载 `ffmpeg.exe` 并复制到 `target\debug\` 目录里，否则程序下载完分片后会在合并那一步报错 `启动 ffmpeg 失败`。按下面步骤一步步做就行。

### 第 1 步：安装 Rust

到 https://rustup.rs/ 下载并安装 Rust，安装后新开一个命令行窗口，输入 `cargo --version` 能看到版本号就说明装好了。

### 第 2 步：下载源码

在命令行执行（或者到 GitHub 仓库页面点绿色 `Code` → `Download ZIP` 后解压）：

```bash
git clone https://github.com/JourneyToGlory/rust_m3u8_downloader.git
cd rust_m3u8_downloader
```

### 第 3 步：下载 FFmpeg（必须选 LGPL 版）

Windows 用户：

1. 打开 https://github.com/BtbN/FFmpeg-Builds/releases
2. 在文件列表里找到 **`ffmpeg-master-latest-win64-lgpl.zip`** 并下载（文件名里要有 **`lgpl`**，不要下成 `gpl`）
3. 解压这个 zip，打开里面的 `bin` 文件夹，里面有一个 **`ffmpeg.exe`**，先记着它在哪。

Linux 用户下载同一页面的 **`ffmpeg-master-latest-linux64-lgpl.tar.xz`**，解压后取 `bin/ffmpeg`。
macOS 用户可以直接用本项目的 Releases 压缩包里自带的 `ffmpeg`。

### 第 4 步：编译一次，生成 target\debug 目录

在源码目录下打开命令行（cmd / PowerShell），执行：

```bash
cargo run -- --help
```

第一次会编译，等它跑完。这时源码目录里会自动出现 `target\debug\` 文件夹，里面有编译好的 `m3u8dl.exe`。

### 第 5 步：把 ffmpeg.exe 复制到 target\debug 目录

把第 3 步拿到的 `ffmpeg.exe` **复制到源码目录下的 `target\debug\` 文件夹里**，和 `m3u8dl.exe` 放在同一个文件夹：

```text
源码目录（例如 E:\code_rust\code\study）
├─ Cargo.toml
├─ src\
└─ target\
   └─ debug\
      ├─ m3u8dl.exe
      └─ ffmpeg.exe   ← 必须放在这里！和 m3u8dl.exe 在同一个目录
```

> 千万不要放到项目根目录、`src\` 或 `target\` 根目录，必须是 `target\debug\` 里面。
> 如果以后执行 `cargo build --release` 生成发布版，要把 `ffmpeg.exe` 复制到 `target\release\` 里（和 `m3u8dl.exe` 同目录）。
> macOS / Linux 同理：把 `ffmpeg` 复制到 `target/debug/ffmpeg`。

### 第 6 步：运行

```bash
cargo run -- "https://example.com/video/index.m3u8"
```

（网址一定要加双引号，原因见下面“用法”。）下载完成后最后一行出现 `完成：...\\output.mp4` 就说明 FFmpeg 被正确调用了。

> 说明：程序会优先找和自己同目录的 `ffmpeg.exe`，找不到再去系统 `PATH` 里找 `ffmpeg`。上面的做法就是把 `ffmpeg.exe` 放到 `m3u8dl.exe` 旁边，这是最省事的办法。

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
