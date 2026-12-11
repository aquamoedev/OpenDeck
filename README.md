# OpenDeck

简体中文 · [English](README.en.md)

OpenDeck 是一款适用于 Windows、Linux 和 macOS 的开源控制台软件。你可以把打开网页、发送快捷键、运行命令等动作放到 Stream Deck 的实体按键上，也可以为不同软件准备各自的按键布局。本仓库基于 [上游 OpenDeck](https://github.com/nekename/OpenDeck)，加入了简体中文工作台、可切换的明暗主题、图标包和前台应用配置规则。

![浅色工作台：左侧是六键设备预览，右侧是 Starter Pack 动作库](.github/readme/zh-CN/workspace-light.png)

## 从第一个按键开始

1. 连接设备并打开 OpenDeck，在顶部选好设备和配置方案。初次启动时，可在 **Settings → Language** 选择 **简体中文**。
2. 在 **设置 → 常规 → 界面主题** 选择 **浅色**、**深色** 或 **跟随系统**。主题会立即生效并保存；设备上的按键图像保留原色。
3. 从右侧 **动作库** 拖一个动作到左侧空键。例如，拖入 Starter Pack 的「打开网页」，点击这个键，再在 **按键设置** 中填写目标网址。

宽屏下，滚动插件表单时，左侧设备预览保持原位。窗口变窄后，动作库和按键设置会在右侧抽屉中打开。动作库为透明图标提供中性灰底，白色线稿在浅色主题下也清晰可见。

## 给按键换图标

选中按键，展开 **按键设置 → 外观**，或聚焦按键后按 `F2`。在 **图标库** 中点击缩略图即可应用。对有多个状态的动作，先选择要编辑的状态，例如给「开启」和「关闭」分别配图。要恢复插件原图，点击 **恢复默认图片**。

<img src=".github/readme/zh-CN/icon-library-light.png" width="324" alt="浅色图标库，示例中已为当前按键状态选中绿色勾号" />

自定义图标包就是一个只含 PNG 图片的单层文件夹。点击 **导入 PNG 文件夹** 后，文件夹名称会出现在图标包列表中。每包最多 100 张图片，总计不超过 20 MiB，单张长宽均不超过 2048 像素。

### 从 Mirabox Space 安装

在 Windows 上安装本版 OpenDeck 后，可以在 [Mirabox 示例商品页](https://space.mirabox.net/product/1794243538353270802?lang=zh) 领取公开免费的 Stream Dock 图标包。点击网页的「打开软件」或「下载」，在浏览器提示中打开 OpenDeck，再核对商品信息并点击「安装图标包」。安装完成后，在 **按键设置 → 外观 → 图标库** 的图标包下拉列表中选择 **Mirabox Space** 分组下的包，即可翻页选图。

如果要替代官方客户端，先卸载 Stream Dock，再安装本版 OpenDeck。若 Windows 仍打开其他应用，可在 **设置 → 应用 → 默认应用** 中按链接类型为 `STREAMDOCK` 选择 OpenDeck。该协议同时用于商城的其他商品；本版只处理公开免费的控制台图标包，不处理插件、场景和付费下载。网页可能要求登录；OpenDeck 仅使用商品 ID 查询公开下载信息。重复安装同一商品会复用已安装的副本。

## 按前台软件切换配置

先在顶部配置下拉菜单中创建所需的方案，再点击旁边的 **自动切换**。选择最近用过的软件，或直接输入进程文件名，选好配置后点击 **保存**。规则按设备保存，同一个应用可以在两台控制台上使用不同的布局。

![浅色自动切换面板：Code.exe 对应开发，obs64.exe 对应直播，其他软件使用日常配置](.github/readme/zh-CN/profile-rules-light.png)

图中演示了三种用法：切到 VS Code 时显示开发按键，切到 OBS 时显示直播按键，其他软件使用「日常」。如果希望离开应用后继续使用当前布局，把 **切换到未关联的软件时** 设为 **保留当前配置** 即可。以上配图均取自本分支实际界面，使用示例设备和配置。

## 安装与构建

本仓库的安装包可在 [Releases](https://github.com/aquamoedev/OpenDeck/releases) 中查看。若尚无发布包，可以从本仓库源码构建，获得上述界面和功能。

先安装 Git、Deno 2、Rust 稳定版，以及当前平台所需的 [Tauri 2 构建依赖](https://v2.tauri.app/start/prerequisites/)。Windows 构建需要 Microsoft C++ 构建工具和 Windows SDK。然后执行：

```sh
git clone https://github.com/aquamoedev/OpenDeck.git
cd OpenDeck
deno install
deno task tauri dev
```

生成当前平台的发行包，运行 `deno task tauri build`。在 Windows x64 上只生成 `.exe` 安装包，可运行：

```sh
deno task tauri build --target x86_64-pc-windows-msvc --bundles nsis
```

完成后，在 `src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/` 中找到 `*-setup.exe`。Linux 的 udev 规则、macOS 安装步骤，以及通过 Wine 使用 Windows 插件的说明见[英文安装指南](README.en.md#installation)。

## 设备、插件与支持

OpenDeck 原生支持 Elgato Stream Deck，其他厂商的设备可通过对应插件接入。动作插件可使用 Stream Deck SDK 或 [OpenAction API](https://openaction.amankhanna.me/)。第三方插件的属性面板由插件自身提供，显示语言和配色取决于插件。

使用本分支时遇到问题，可以在 [Issues](https://github.com/aquamoedev/OpenDeck/issues) 中说明系统、设备型号、插件版本和复现步骤。项目采用 [GPL-3.0-or-later](LICENSE.md) 许可证。
