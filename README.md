# 圣诞精灵 · Christmas Desktop Pet 1.0.1

Windows 10 / 11 x64。从源码运行可执行 `cargo run --locked --release`。使用下方打包命令生成 dist 目录后，直接双击 dist/ChristmasElf.exe 即可运行。原始 PNG 已编译进程序，可以只复制这一个文件。也可选择 dist/ChristmasElf-1.0.1.msi 安装到当前用户目录，再从开始菜单打开 Christmas Elf。两个版本共享配置，请先退出正在运行的版本。

![十种状态的实际渲染效果](preview.png)

## 操作

- 首次启动出现在主屏右下角。单击跳跃，睡着时点击唤醒。按住轻移可抚摸，移动超过 14 像素开始拖拽。双击拆礼物，祝福通过 Windows 通知显示，可能受免打扰设置影响。
- 右键精灵或托盘图标可投喂糖果、姜饼人和热可可，或选择跳舞、睡觉、暂停、飘雪、鼠标穿透、设置和退出。单击托盘图标可切换显隐。
- Ctrl + Alt + H 显隐，Ctrl + Alt + P 暂停或继续，Ctrl + Alt + S 设置。快捷键冲突时可使用托盘。退出后在 %APPDATA%\ChristmasDesktopPet\config.toml 中修改 keys 的三个大写字母即可更换组合键。
- 设置支持大小、速度、雪花数量、不透明度、音量、音效、全屏自动隐藏和登录启动。登录启动默认关闭，如需移动程序或卸载，请先关闭该选项并退出。安装版可通过 Windows 已安装应用卸载。配置会保留。
- 无互动约 5 分钟后入睡。飘雪仅覆盖精灵所在显示器的工作区。暂停时主动互动会恢复播放。

## 开发和验证

使用 Rust stable x86_64-pc-windows-msvc、Visual Studio C++ 构建工具和 Windows SDK。在项目根目录运行以下 PowerShell 命令。

~~~powershell
cargo test --locked --release
cargo build --locked --release
Start-Process .\target\release\christmas-elf.exe -ArgumentList '--smoke' -Wait -PassThru
.\package.ps1
~~~

运行冒烟测试前请退出桌宠。测试会短暂显示精灵和设置窗口，退出码 0 表示通过，不写个人配置。打包使用release 构建目录、makecab 和 Windows Installer COM 接口。

src/sprites.rs 根据透明度和连通区域读取项目原图。当前版本依赖原图尺寸和贴纸顺序，替换图集时需重新核对 src/pet.rs 中的姿势编号。src/render.rs 使用 Win32 分层窗口及预乘 Alpha 位图，按需重绘，雪花使用独立的鼠标穿透窗口。src/ui.rs 提供原生控件和本地合成铃音。配置由 serde 和 TOML 读写。

尚需人工验证的场景包括长时间资源占用、跨屏拖拽、混合 DPI、独占全屏游戏、实际听感与登录启动。

## 开源协议

本项目采用 [The Unlicense](LICENSE)，允许自由使用、修改、分发和商用，无需署名。第三方依赖各自遵循其原有许可证。
