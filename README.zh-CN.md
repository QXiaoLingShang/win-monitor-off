<h1 align="center">win-monitor-off</h1>

<p align="center">
  <a href="README.md">English</a> · 简体中文
</p>

你是否遇到过这样的情况：笔记本外接显示器运行着耗时任务，你想关掉屏幕避免光线打扰他人，却发现合上笔记本盖可能让电脑进入睡眠，而只关闭外接显示器又会让笔记本内屏继续亮着？

用 `win-monitor-off`，你可以让笔记本和外接显示器一起熄屏。熄屏期间，程序会请求 Windows 暂缓自动睡眠，让下载、渲染等后台任务继续运行。想用电脑时，动一下鼠标或按任意键，屏幕就会亮起，程序也会自动退出。

## 使用

[下载 monitor_off.exe](https://github.com/QXiaoLingShang/win-monitor-off/releases/download/v2.0.0-alpha.1/monitor_off.exe) · [v2.0.0-alpha.1 预览版](https://github.com/QXiaoLingShang/win-monitor-off/releases/tag/v2.0.0-alpha.1) · Windows 10 / 11（x64）

只需下载这一个文件，无需安装，也不依赖 PowerShell。

1. 双击 `monitor_off.exe`。程序会在后台运行，不会弹出窗口。
2. 等几秒钟，让 Windows 关闭屏幕。如果这时动了鼠标或按了键，程序会取消熄屏并退出。
3. 想继续用电脑时，移动鼠标或按任意键即可。

如果你想用[稳定版 v1.0.2](https://github.com/QXiaoLingShang/win-monitor-off/releases/tag/v1.0.2)，请下载完整压缩包，解压后双击 `monitor_off.bat`。这个版本需要 PowerShell，请把解压出来的文件放在一起。

## 常见问题

- **屏幕一直亮着？** 播放视频或共享屏幕时，应用可能会阻止自动熄屏。可以先暂停播放或结束共享，再试一次。程序也需要有权限修改当前电源方案。
- **熄屏后能合上笔记本吗？** 如果你在 Windows 里设置了合盖后睡眠，就让盖子开着。电脑一旦睡眠，后台任务也会暂停。
- **能让电脑跑一整晚吗？** 建议接上电源。支持现代待机（Modern Standby）的笔记本如果只用电池供电，Windows 可能只允许程序把自动睡眠推迟 5 分钟。

## 如何恢复原来的熄屏时间？

正常情况下不用手动恢复。程序会暂时把自动熄屏时间调到 1 秒，收到 Windows 的熄屏通知后就改回原值。如果等了 10 秒仍没收到通知，程序会恢复设置并提示你。

如果程序意外退出，另一个进程会尝试恢复设置。要是屏幕仍然每隔几秒就熄灭，可以在 `monitor_off.exe` 所在的文件夹里打开终端，运行下面的命令。它只恢复设置，不会再次熄屏。

```powershell
.\monitor_off.exe -Restore
```

## 参与开发

v2 用 Rust 编写。想了解熄屏原理或自己编译，可以看[开发说明](docs/DEVELOPMENT.md)。测试步骤和版本变化分别见[参与开发指南](docs/CONTRIBUTING.md)和[更新记录](docs/CHANGELOG.md)。

## 许可证

本项目采用 [MIT 许可证](LICENSE)。
