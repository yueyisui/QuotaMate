# QuotaMate on Ubuntu / Ubuntu 首次使用

本文说明 Ubuntu 0.2.2 安装包，支持 Ubuntu 22.04 / 24.04 LTS x86_64，可从 [GitHub Releases](https://github.com/yueyisui/QuotaMate/releases/tag/v0.2.2) 下载。推荐使用 `.deb`，安装时会解析 WebKitGTK 和 Ayatana AppIndicator 运行依赖：

```bash
sudo apt install ./QuotaMate_0.2.2_amd64.deb
```

如果安装输出最后报 `shim-signed`、`grub-multi-install: not found`，先检查 QuotaMate 本身的状态：

```bash
dpkg-query -W -f='${Status}\n' quota-mate
```

`install ok installed` 表示 QuotaMate 已安装；此时 apt 的失败可能来自之前未配置完成的系统引导包。不要把引导包修复当成 QuotaMate 的安装步骤。已有运行依赖且只需更新 QuotaMate 时，可以把安装包复制到 `/tmp`，用 `sudo dpkg -i /tmp/QuotaMate_0.2.2_amd64.deb` 定向安装；引导包错误需单独检查。下载目录的 `_apt` 权限提示可通过使用可读的 `/tmp` 安装包避免。

在 Ubuntu 的应用菜单搜索 **QuotaMate**。首次启动默认在右上角显示 Codex 和 Gemini 双来源额度，例如 `C 5h 80% · W 65% | G 5h 90% · W 75%`；等待本地服务返回数据后自动更新。点击图标打开原生菜单，选择额度行或“打开 QuotaMate”查看完整详情，也可刷新、打开计划任务、切换显示模式和退出。关闭主窗口后仍然更新额度并执行已启用的计划任务。

## 顶栏图标与 GNOME

Ubuntu 默认桌面通常已启用 AppIndicator 扩展。使用精简安装或原生 GNOME 时，如顶栏没有图标：

```bash
sudo apt install gnome-shell-extension-appindicator
gnome-extensions enable ubuntu-appindicators@ubuntu.com
```

若扩展尚未加载，请注销再登录。在 GNOME“扩展”应用中确认 **Ubuntu AppIndicators** 已启用。其他桌面环境需要支持 StatusNotifier/AppIndicator 的托盘。

部分桌面只显示图标，不显示图标旁文字；菜单顶部仍显示实时额度。Linux 托盘使用原生菜单，不依赖 macOS 的托盘坐标或点击事件。

## Codex

先确认已安装并登录 Codex：

```bash
codex --version
codex login
```

QuotaMate 支持 PATH、`~/.local/bin`、`~/.npm-global/bin`、nvm、Volta 等常见安装位置，以及 `/usr/lib/codex/resources/codex` 和 `/usr/lib/chatgpt/resources/codex`。自定义位置可运行：

```bash
CODEX_CLI_PATH=/absolute/path/to/codex quotamate
```

不需要复制 Token。计划任务使用当前本机 Codex 登录，在应用运行时按本地时间执行；休眠、关机或退出时不会执行，也不会补跑。

## Antigravity · Gemini

与 macOS 一样，QuotaMate 复用本机 Antigravity 登录，读取的是 Antigravity 中 Gemini 模型的额度。先打开 Antigravity 并登录，应用会自动识别当前用户的本地语言服务，无需粘贴 Token。

如果已经安装官方 `agy` CLI（稳定版 1.5.22 或更新），也可先运行以下只读命令确认额度可用：

```bash
agy --version
agy usage --json
```

QuotaMate 会优先尝试该 CLI，再回退到运行中的本地语言服务。支持 PATH、`~/.local/bin/agy` 和 `~/.gemini/antigravity-cli/bin/agy`；从应用菜单启动时不一定继承终端 PATH，可使用这些固定用户路径。

在托盘菜单「顶栏额度来源」中勾选「显示 Codex」「显示 Gemini」，也可在设置中调整；选择自动保存，重启后保留。全部取消时只显示图标。关闭设置中的 Antigravity 监控后，Gemini 菜单项变灰，旧数据清空；重新开启后恢复原来的来源选择。

顶栏以单行并列显示两方数据；5 小时与一周时段的设置对两方都生效。某方只有一周额度时会显示实际返回的 `W`，不会虚构 5 小时数值；未运行、连接失败或未知百分比用 `—` 表示，具体原因可打开主界面查看。桌宠也可在设置中选择 Antigravity · Gemini 作为能量来源。

## AppImage

```bash
chmod +x QuotaMate_0.2.2_amd64.AppImage
./QuotaMate_0.2.2_amd64.AppImage
```

若系统没有 FUSE，可免挂载运行：

```bash
./QuotaMate_0.2.2_amd64.AppImage --appimage-extract-and-run
```

AppImage 也需要桌面支持 AppIndicator。建议安装 `.deb` 以获得应用菜单和可靠的开机启动路径；若使用 AppImage 并开启自启动，请将文件保存在固定位置。

配置保存在 `~/.config/com.quotamate.app/`。在“关于”页面点击“打开日志目录”查看诊断信息；反馈时请移除个人信息。桌面宠物的拖动、定位和置顶效果取决于窗口管理器，Wayland 下尤其如此；顶栏模式使用原生 AppIndicator。

旧版 WebKitGTK 的透明绘制存在[旧帧叠加缺陷](https://bugs.webkit.org/show_bug.cgi?id=319864)。源码中的 Linux 宠物对受影响引擎使用完整透明帧，最多约 30 帧/秒，保留动画并清除旧图像；隐藏宠物后停止取帧。此兼容方式增加 CPU 消耗，顶栏模式不受影响。已包含上游修复的稳定版 WebKitGTK 2.52.6、2.54 及以上使用常规绘制。

## English

Supports Ubuntu 22.04 / 24.04 LTS x86_64. Install the `.deb` with `sudo apt install ./QuotaMate_0.2.2_amd64.deb`, then launch QuotaMate from the application menu. Download version 0.2.2 from [GitHub Releases](https://github.com/yueyisui/QuotaMate/releases/tag/v0.2.2). Sign in to the local Codex CLI and open/sign in to Antigravity, or use an already-installed official agy CLI >= 1.5.22. The **Top bar sources** menu independently selects Codex and Gemini and saves the selection across restarts. Disabling Antigravity monitoring disables its menu item. Top-bar quota is enabled by default; click the indicator for current usage and actions. Closing the main window keeps the app running; choose Exit from the indicator menu to quit.

GNOME requires the Ubuntu AppIndicators extension. Some desktops only show the icon; live quota remains available in the first menu row. AppImage users can use `--appimage-extract-and-run` without FUSE. Prefer `.deb` for desktop integration and autostart. Scheduled sessions run only while the app and computer are awake. Floating pet positioning and always-on-top behavior depend on the desktop, particularly under Wayland.
