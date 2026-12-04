<div align="center">
  <img src="src-tauri/icons/icon.png" width="96" alt="QuotaMate 图标" />
  <h1>QuotaMate</h1>
  <p><strong>把 Codex 与 Antigravity 额度放进菜单栏、系统托盘和桌面宠物</strong></p>
  <p><a href="README.md">简体中文</a> · <a href="README_EN.md">English</a></p>
  <p>
    <img alt="Windows 10 / 11" src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?logo=windows" />
    <img alt="macOS 10.15+" src="https://img.shields.io/badge/macOS-10.15%2B-000000?logo=apple" />
    <img alt="Ubuntu 22.04 / 24.04" src="https://img.shields.io/badge/Ubuntu-22.04%20%7C%2024.04-E95420?logo=ubuntu" />
    <img alt="Tauri 2" src="https://img.shields.io/badge/Tauri-2-24C8DB?logo=tauri" />
    <img alt="本地优先" src="https://img.shields.io/badge/Data-Local%20first-24B47E" />
    <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/License-MIT-F4C542.svg" /></a>
  </p>
  <p><a href="https://github.com/yueyisui/QuotaMate/releases/latest"><strong>下载最新版本</strong></a> · <a href="#第一次使用">第一次使用</a> · <a href="#从源码构建">从源码构建</a></p>
</div>

QuotaMate 是一个轻量的本地额度助手。它读取本机 Codex CLI 返回的 **5 小时额度、一周额度、重置时间和额度重置卡**，也能显示运行中的 **Antigravity 模型剩余额度和重置时间**，用简洁显示或桌面宠物持续呈现。

应用复用本机 Codex 和 Antigravity 已有的登录状态，不要求粘贴 Token，不抓取网页，也不会把额度数据发送到 QuotaMate 自建服务器。

> [!IMPORTANT]
> QuotaMate 是社区开发的第三方工具，并非 OpenAI 官方产品。发布版支持 Windows x64、Apple Silicon Mac 和 Ubuntu x64。

## 一眼看懂

| 能力 | 说明 |
| --- | --- |
| 实时额度 | 按账号实际返回的窗口显示剩余额度、重置倒计时和准确时间；没有 5 小时窗口时自动适配 |
| 两种常驻方式 | macOS 菜单栏 / Ubuntu 顶栏 / Windows 简洁浮窗，或跨平台桌面宠物 |
| 自定义宠物 | 导入透明 PNG、WebP 或动态 GIF，保留本地历史记录 |
| 双来源额度 | Codex 与 Antigravity 独立刷新；一方不可用不影响另一方 |
| 本地优先 | 直接连接本机 Codex App Server 和 Antigravity 本地语言服务 |
| 计划任务 | 在指定本地时间运行一次最小化、只读的 Codex 会话 |
| 桌面体验 | 中英文界面、多显示器、位置记忆、透明度与开机启动 |

## Antigravity 额度

- 在同一台电脑上打开 Antigravity，并完成登录；QuotaMate 自动发现它的本地语言服务。
- 主界面分别展示 Codex 与 Gemini 的 5 小时、一周额度和重置时间；账号、等级及其他模型数据收在可点击展开的“详细信息”中。
- 简洁模式用 `C`、`G` 短标签显示两方实际返回的 `5h`、`W`；Ubuntu 顶栏以单行并列显示，只有一周额度时省略 `5h`，不按会员价格推断额度窗口。
- 设置中可关闭 Antigravity 监控、隐藏简洁模式中的 Gemini，或将桌宠能量来源切换为 Antigravity · Gemini。默认桌宠仍跟随 Codex。
- 查询只读取额度状态，不发起模型对话。未运行、连接失败和未知百分比分开提示；关闭监控后清空旧数据。
- Antigravity 的本地接口属于内部实现，版本更新可能需要适配；未返回的百分比或周期不会推算为 0%、100% 或固定的一周额度。

这里展示的是 Antigravity 中的模型额度，与 Gemini 网页聊天和 Gemini API 的用量分开。

## 简洁模式

简洁模式只保留最重要的数字。可以显示 `5h`、`W`，或同时显示两项；它与宠物模式互斥，避免桌面出现两套重复信息。

<p align="center">
  <img src="docs/images/status-bar-overview.png" width="100%" alt="QuotaMate 在 macOS 菜单栏和 Windows 简洁浮窗中常驻显示 Codex 额度" />
</p>

### macOS：原生菜单栏额度

- 在「设置 → 菜单栏 → 额度来源」可分别选择 Codex 和 Gemini，两项都关闭时仍保留 QuotaMate 图标入口。
- 「外观」可选择「双行」或「三行表格」，并分别隐藏 Logo、`C/G` 和 `5h/W` 标签。两个来源共同显示时，某一方缺失的对齐格用 `—` 表示。
- 「额度时段」同时适用于 Codex 和 Gemini。某个来源缺少所选时段时，该来源会显示实际返回的其他时段。
- 左键单击后，在菜单栏下方展开额度详情；切换到其他位置或鼠标移开后自动收起。
- 右键打开快捷菜单，从「显示方式」切换模式，或在「菜单栏额度来源」勾选 Codex、Gemini。
- 关闭或最小化主窗口后，点击 Dock 图标会恢复主界面。

### Ubuntu：原生顶栏额度

- 默认在右上角显示 **应用图标 + `C 5h 50% · W 63% | G 5h 80% · W 90%`**，不创建简洁桌面浮窗。
- 点击图标，在「顶栏额度来源」中分别勾选 Codex、Gemini；设置中的来源选择同步更新，重启后保留。两项都关闭时仅保留图标。关闭 Antigravity 监控后，Gemini 选项不可用。
- 额度时段选择同时适用于两方；缺少所选时段时回退到实际返回的时段，未知或不可用的 Gemini 额度显示 `—`。
- 点击图标打开原生菜单；顶部额度行可打开详情，也可刷新、进入计划任务和设置、切换模式或退出。
- 支持 Ubuntu AppIndicator；精简 GNOME 安装需要启用 Ubuntu AppIndicators 扩展。
- 部分桌面不显示图标旁文字时，原生菜单顶部仍保留实时额度。见 [Ubuntu 首次使用](docs/ubuntu-first-run.md)。

### Windows：桌面简洁浮窗

- 使用无边框浮窗，常驻只显示来源缩写、额度周期和百分比。
- 单击展开详情，鼠标移开后收起；拖动正文或左侧拖动柄移动，支持锁定位置和置顶。
- 右键可打开主界面、切换宠物模式或关闭浮窗。

## 桌面宠物

宠物优先把 5 小时额度转成直观的能量状态；账号没有该窗口时，改用一周或其他已返回的额度。未返回任何窗口时显示“等待数据”，不会误报额度耗尽或无限额度。

宠物下方的独立信息卡同时显示 Codex 与 Gemini，不受能量来源选择影响。常驻只保留 `C`、`G`、`5h`、`W` 和百分比；点击宠物打开完整信息。

<p align="center">
  <img src="docs/images/pet-energy-demo.gif" width="800" alt="桌面宠物随 5 小时额度变化的动画" />
</p>

| 5h 剩余额度 | 状态 | 视觉反馈 |
| --- | --- | --- |
| `75%–100%` | 能量充足 | 蓝紫色能量、开心表情、活跃光效 |
| `45%–74%` | 状态良好 | 绿色能量、放松表情、自然浮动 |
| `20%–44%` | 能量偏低 | 橙色提示、缩短的能量条 |
| `0%–19%` | 需要充能 | 红色提示、疲惫表情与低能量姿态 |

内置紫色小狐、小狗、火箭、汽车和机器人。点击宠物可展开完整额度，鼠标移开后恢复角色形态；按住左键拖动，右键打开快捷菜单。

### 自定义你的桌面伙伴

你可以把动物、卡通形象、个人 Logo、像素图案或动态贴纸导入为宠物。下面是几种适合小尺寸桌面显示的方向：

<table>
  <tr>
    <td align="center"><img src="docs/images/custom-pet-cat.png" width="140" alt="橘猫自定义宠物示例" /><br /><sub>像素感橘猫</sub></td>
    <td align="center"><img src="docs/images/custom-pet-capybara.png" width="140" alt="水豚自定义宠物示例" /><br /><sub>卡通水豚</sub></td>
    <td align="center"><img src="docs/images/custom-pet-astronaut.png" width="140" alt="宇航员自定义宠物示例" /><br /><sub>迷你宇航员</sub></td>
    <td align="center"><img src="docs/images/custom-pet-logo.png" width="140" alt="抽象 Logo 自定义宠物示例" /><br /><sub>个人 Logo</sub></td>
  </tr>
</table>

- 支持透明 `PNG`、`WebP` 和动态 `GIF`；透明背景、轮廓清晰的方形素材效果最好。
- 导入后会复制到 QuotaMate 本地配置目录，不依赖原文件继续存在。
- 历史记录保留导入过的素材，可快速切换或删除本地副本。
- 静态图片保留原始造型，动态 GIF 保留动画；外层能量光效仍会随额度变化。
- 可调节宠物大小、整体透明度和是否始终置顶。

> [!NOTE]
> 请只使用你有权使用的图案或角色。上方示例均为本项目原创演示素材，不包含第三方品牌或角色。

## 主界面与计划任务

主界面集中展示账号等级、实际返回的额度窗口、重置时间、额度重置卡、下次计划任务和最近更新时间。未返回的额度窗口自动隐藏，其他缺失字段不补造数值。

计划任务可以在多个本地时间启动一次最小化 Codex 会话：

- 在 QuotaMate 的独立目录中运行，使用只读沙箱，不以你的项目目录作为工作目录。
- 不保存对话、不自动重试，单次最长 120 秒；同一计划每天最多执行一次。
- 电脑关机、休眠或 QuotaMate 完全退出时不会执行，也不会在恢复后补跑。

> [!WARNING]
> 计划任务会实际调用 Codex，可能消耗少量额度。不需要时请保持计划列表为空或关闭该功能。

## 下载与安装

前往 [GitHub Releases](https://github.com/yueyisui/QuotaMate/releases/latest) 下载与你的系统对应的文件。v0.2.2 提供 Windows、macOS 和 Ubuntu 安装包，三个系统均支持 Codex 与 Antigravity · Gemini 额度。

| 平台 | 当前支持 | 推荐文件 | 安装方式 |
| --- | --- | --- | --- |
| Windows | Windows 10/11 x64 | [0.2.2 安装包](https://github.com/yueyisui/QuotaMate/releases/download/v0.2.2/QuotaMate_0.2.2_x64-setup.exe) | 运行安装程序，或下载同版本免安装 EXE |
| macOS | macOS 10.15+，Apple Silicon | [0.2.2 DMG](https://github.com/yueyisui/QuotaMate/releases/download/v0.2.2/QuotaMate_0.2.2_aarch64.dmg) | 打开 DMG，将 QuotaMate 拖入“应用程序” |
| Ubuntu | 22.04 / 24.04 LTS x64 | [0.2.2 DEB](https://github.com/yueyisui/QuotaMate/releases/download/v0.2.2/QuotaMate_0.2.2_amd64.deb) / [AppImage](https://github.com/yueyisui/QuotaMate/releases/download/v0.2.2/QuotaMate_0.2.2_amd64.AppImage) | 推荐 `sudo apt install ./QuotaMate_0.2.2_amd64.deb`；见 [Ubuntu 说明](docs/ubuntu-first-run.md) |

运行前请确保 Codex CLI 或包含 Codex CLI 的 Codex 桌面应用已经安装并登录。Windows 还需要 WebView2 Runtime（多数 Windows 10/11 设备已预装）；macOS 使用系统 WebKit。

> [!WARNING]
> 当前安装包尚未使用受信任的代码签名证书。请只从本仓库 Releases 下载并核对 SHA-256。Windows 可能显示 SmartScreen 提醒；macOS 0.1.2 起使用完整 App 临时签名，仍未进行 Apple 公证，首次启动请参考 [macOS 首次安装说明](docs/macos-first-run.txt)。无需关闭系统安全保护。

### 切换账号

QuotaMate 每 5 秒通过官方 Codex 检查一次本机当前账号。检测到切换或退出登录后，会清空旧额度并重新连接；实际数据到达时间取决于 Codex 启动和网络响应。主界面显示脱敏邮箱，点击“刷新”也会重新读取登录状态。

仅在 ChatGPT 网页切换账号不会改变本机 Codex 的登录。当前监控的是同一 Codex 配置目录下的当前账号，而不是同时监控多个账号或全部 ChatGPT 聊天额度。

### 第一次使用

1. 在终端确认 `codex --version` 可以正常运行，并已完成登录。
2. 启动 QuotaMate，等待主界面出现第一份额度快照。
3. 打开“设置”，选择菜单栏/简洁模式、桌面宠物或不显示。
4. 按需调整显示项目、刷新间隔、透明度、宠物大小和开机启动。
5. 关闭主窗口后应用仍会驻留；需要彻底关闭时，从菜单栏或系统托盘选择“退出”。

## 操作速查

| 平台与位置 | 操作 | 结果 |
| --- | --- | --- |
| macOS 菜单栏 | 左键单击 | 展开/收起额度详情面板 |
| macOS 菜单栏 | 右键单击 | 打开快捷菜单 |
| macOS Dock | 单击图标 | 恢复已关闭或最小化的主窗口 |
| Ubuntu 顶栏 | 单击图标 | 打开原生额度菜单 |
| Ubuntu 额度菜单 | 单击额度行 / 打开 QuotaMate | 打开主界面和完整额度 |
| Windows 系统托盘 | 左键单击 | 打开主界面 |
| Windows 系统托盘 | 右键单击 | 打开快捷菜单 |
| Windows 简洁浮窗 | 单击 / 拖动 / 右键 | 展开详情 / 移动 / 打开快捷菜单 |
| 桌面宠物 | 单击 / 拖动 / 右键 | 展开详情 / 移动 / 打开快捷菜单 |
| 已展开详情 | 鼠标移开 | 自动恢复简洁或宠物形态 |

选择“不显示”会隐藏实时额度文字和桌面宠物，但保留菜单栏/系统托盘入口，便于重新打开主界面或切换模式。

## 本地数据与隐私

<p align="center">
  <img src="docs/images/local-data-flow.svg" width="900" alt="QuotaMate 本地数据流示意图" />
</p>

QuotaMate 在本机查找 `codex`，启动官方 Codex App Server，并通过 Tauri 本地 IPC 把额度信息传给界面。开启 Antigravity 监控后，也会连接当前用户运行中的 Antigravity 语言服务。

- 不要求输入、复制或导入访问令牌。
- 不写入 Authorization Header、Cookie 或 Codex 对话内容。
- 不把额度信息上传到 QuotaMate 自建服务器或其他第三方服务。
- Antigravity 查询仅访问已识别进程的本机回环端口；临时本地 CSRF 会话值仅用于该请求，不记录或保存，不读取 Google OAuth 凭据文件。
- 配置、自定义宠物图片和运行日志保存在本机；疑似认证信息会在日志中隐藏。
- 计划任务使用临时会话、独立运行目录和只读沙箱。

## 常见问题

<details>
<summary><strong>为什么显示“Codex 不可用”或一直等待数据？</strong></summary>

请先在终端运行 `codex --version`，确认 Codex CLI 已安装并完成登录。随后从菜单栏或系统托盘选择“刷新额度”，必要时重启 QuotaMate。
</details>

<details>
<summary><strong>关闭主窗口后，为什么程序仍在运行？</strong></summary>

QuotaMate 需要继续更新菜单栏、系统托盘或桌面宠物，因此关闭按钮只隐藏主窗口。请从快捷菜单选择“退出”来完全关闭应用。
</details>

<details>
<summary><strong>为什么没有 5 小时额度，或部分信息没有显示？</strong></summary>

不同 Codex CLI 版本、登录方式和账号类型返回的字段可能不同。QuotaMate 只展示实际返回的额度窗口；只有一周额度时，主页、简洁模式和宠物会自动适配。账号名称不会决定显示哪些窗口，未返回也不代表无限额度。
</details>

<details>
<summary><strong>电脑关机后，计划任务还会执行吗？</strong></summary>

不会。电脑关机、休眠或应用完全退出时任务不会执行，之后也不会补跑。
</details>

## 从源码构建

通用依赖：Node.js、pnpm、Rust stable，以及已经安装并登录的 Codex CLI。

```bash
pnpm install
pnpm tauri dev
```

### macOS

需要 Apple Silicon Mac 和 Xcode Command Line Tools：

```bash
pnpm tauri:build:mac
```

产物写入 `artifacts/macos-arm64/`。脚本会在本机临时目录构建，避开部分外接磁盘产生的 AppleDouble 文件。

### Windows

需要 Visual Studio C++ Build Tools（MSVC）：

```powershell
pnpm tauri:build:windows
```

产物写入 `artifacts/windows-x64/`，包括 NSIS 安装包和免安装 EXE。

### Ubuntu

建议在 Ubuntu 22.04 LTS 上构建，以兼容 22.04 和 24.04。安装系统开发依赖及通用依赖后运行：

```bash
sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev patchelf python3 squashfs-tools
pnpm install --frozen-lockfile
pnpm tauri:build:linux
```

产物写入 `artifacts/linux-x64/`，包括 `.deb`、AppImage、SHA-256 和首次使用说明。Tauri 自动加载 Linux 专用配置，Windows/macOS 打包配置保持原样。

Linux 打包前会校验官方 AppRun 启动器的 SHA-256，并将缓存权限设为 `0755`。打包后通过 `unsquashfs` 检查 AppImage 内保存的原始权限，确保启动器、程序和目录可供其他用户读取及执行；检查失败时不会导出该 AppImage。解压运行可能改变权限，因此不能替代此检查。

GitHub Actions 从同一份源码构建 Windows x64、Apple Silicon macOS 和 Ubuntu x64，并在 Ubuntu 24.04 上安装验证。普通 main 推送、版本标签推送和未勾选发布的手动运行只生成候选安装包。候选包可在对应工作流的 Artifacts 中下载。

Ubuntu 22.04 和 24.04 还会在 Xvfb、Openbox 与 xcompmgr 下，对 Debian 和 AppImage 宠物窗口的合成画面做像素检查，覆盖宠物切换、连续动画、移动和透明区域清除。成功或失败的截图、结果与隔离日志保存在 `linux-visual-ubuntu-22` / `linux-visual-ubuntu-24` Artifacts 中；测试使用模拟 Codex，不读取真实账号。

正式发布前，须在真实 Ubuntu 桌面合成器下验证透明背景、连续动画无残影、快速切换宠物、拖动、缩放、展开收起和关闭重开；涉及 NVIDIA 的修复还须在对应显卡环境验证。Xvfb 冒烟测试和进程未退出不能替代这些画面检查。验证同一份源码的候选包后，默认手动运行工作流并明确勾选 `publish`。也可在 main 推送中新增 `.github/release-requests/v版本-源码SHA前12位.json`，显式记录发布授权、固定源码提交及完整树、两种 Linux 包的 SHA-256 和各 32 项真实桌面验收结果；请求提交除该目录外须与固定源码完全一致，四处版本及发布说明须匹配，已有标签会被拒绝。旧请求或修改旧请求不能触发发布。两种入口均须所有平台检查通过后才发布。手动入口可为已有标签补齐缺少的平台安装包，已有安装包不会被替换；请求入口只创建新版本。`SHA256SUMS` 统一列出所有平台安装包的校验值。新版本发布后，会在 v0.1.4/v0.1.5 的原说明顶部标注 Ubuntu 宠物已知问题并指向最新版，保留原说明及安装包。

经明确授权先发布 Windows 时，先为验证过的源码推送相应版本标签。随后在 main 新增 `.github/windows-release-requests/v版本.txt`，文件内容为标签对应的完整提交 SHA。工作流会从该标签构建并验证 Windows 安装包和免安装版。之后可用全平台流程从同一标签补齐已验证的平台；应用源码有变动时请使用新版本号。

### 验证

```bash
pnpm build
pnpm test:quota
cargo test --manifest-path src-tauri/Cargo.toml
```

Linux 原生托盘与计划任务冒烟测试使用模拟 Codex，不读取真实凭据、不消耗额度：

```bash
sudo apt install xvfb xauth dbus-x11 python3-dbus python3-gi
dbus-run-session -- xvfb-run -a /usr/bin/python3 scripts/linux_smoke.py /path/to/quotamate
```

## 技术栈与目录

- [Tauri 2](https://tauri.app/)：跨平台窗口、菜单栏/系统托盘和本地 IPC
- [Rust](https://www.rust-lang.org/)：Codex App Server、配置、计划任务与窗口管理
- [React](https://react.dev/) + [TypeScript](https://www.typescriptlang.org/)：主界面、浮窗与宠物
- [Vite](https://vite.dev/)：前端开发与构建

```text
src/                         React 界面、宠物与国际化
src-tauri/src/codex/         CLI 查找、App Server 与额度解析
src-tauri/src/config/        本地配置与迁移
src-tauri/src/scheduler/     每日计划任务
src-tauri/src/tray/          macOS 菜单栏、Ubuntu 顶栏与 Windows 系统托盘
src-tauri/src/windows/       主窗口和浮窗生命周期
docs/images/                 README 图片与演示素材
```

## 反馈

QuotaMate 仍处于早期版本。欢迎通过 [GitHub Issues](https://github.com/yueyisui/QuotaMate/issues) 提交 Bug、功能建议和界面反馈；上传日志或截图前，请先移除账号凭据及其他敏感信息。
