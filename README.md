# 圣诞精灵 · Christmas Desktop Pet 1.0.2

Windows 10 / 11 x64。从源码运行可执行 `cargo run --locked --release`。使用下方打包命令生成 dist 目录后，直接双击 dist/1.0.2/ChristmasElf.exe 即可运行。原始 PNG 已编译进程序，可以只复制这一个文件。也可选择 dist/1.0.2/ChristmasElf-1.0.2.msi 安装到当前用户目录，再从开始菜单打开 Christmas Elf。两个版本共享配置，请先退出正在运行的版本。

![十种状态的实际渲染效果](preview.png)

## 体验圣诞夜

右键精灵或托盘，打开 **圣诞场景 → 预览圣诞夜**。15 秒内可以看到厚雪、堆雪人和驯鹿送礼。再次选择可取消。预览结束会恢复原来的积雪和精灵状态。

- **装饰圣诞树** 依次挂上彩球、灯串和树顶星星。首次点亮顶星后，精灵空闲时会摇铃召唤雪橇。也可手动召唤，间隔 30 秒。礼盒落地后 30 秒内双击精灵拆礼物。
- **积雪设置** 选择任务栏上沿积雪，厚雪时间可选 15、30、60、120 分钟。只使用工作区底边，不读取桌面图标或分区信息。任务栏在顶部或侧边时仍沿工作区下沿积雪。打开其他应用时隐藏地面装饰，飘雪可继续累计。
- **玩雪** 在默认密度下，约 15 分钟可以扫雪，30 分钟可以推雪球，1 小时左右可以堆雪人。实际可用动作由局部雪量决定。可关闭自动玩雪或一键清雪。
- **头顶祝福** 可选正常、低频或关闭。入睡、拖拽、暂停时不弹出。睡眠不影响积雪。隐藏或锁屏时停计，关闭飘雪后原有积雪在 5 分钟内融化，退出清空临时场景。

## 操作

- 首次启动出现在主屏右下角。单击跳跃，睡着时点击唤醒。按住轻移可抚摸，移动超过 14 像素开始拖拽。双击拆礼物，默认在头顶显示祝福，同一分钟内最多出现一条。关闭头顶祝福后，拆礼物改用 Windows 通知。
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

src/sprites.rs 根据透明度和连通区域读取项目原图。当前版本依赖原图尺寸和贴纸顺序，替换图集时需重新核对 src/pet.rs 中的姿势编号。src/render.rs 使用 Win32 分层窗口及预乘 Alpha 位图，按需重绘，雪花、雪面与道具共用可复用的鼠标穿透画布。assets 目录的透明 PNG 由 src/props.rs 中的绘制程序生成，编译时内嵌。src/ui.rs 提供原生控件和本地合成铃音。配置由 serde 和 TOML 读写。

本次发布在 Windows 10 单屏环境验证。Windows 11、混合 DPI 多屏拖拽、任务栏自动隐藏和独占全屏切换仍待实机验证。

按需执行以下独立验收命令。录制文件和持续测试日志位于 target 目录。

~~~powershell
cargo test --release --locked recordings -- --ignored
cargo test --release --locked soak::soak -- --ignored --nocapture
cargo clippy --release --locked --all-targets -- -D warnings
~~~

## 开源协议

本项目采用 [The Unlicense](LICENSE)，允许自由使用、修改、分发和商用，无需署名。第三方依赖各自遵循其原有许可证。
