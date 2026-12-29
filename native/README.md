# 案序 R 原生工程

0.6.0 使用 Rust、Slint 1.19.1、Winit、软件渲染及内置 SQLite。原有 Vue 与 Tauri 工程保留，便于查阅旧版行为。Windows 运行时不依赖浏览器。用户操作见 [使用说明](使用说明.md)。

## 构建和测试

在仓库根目录使用 Windows x64 Rust MSVC 工具链和 Windows SDK。图标取自项目根目录及 src-tauri/icons。已签入生成的农历数据，常规构建无需 Node。

```powershell
cargo build --manifest-path native/Cargo.toml --locked --release
cargo test --manifest-path native/Cargo.toml --locked --release -- --test-threads=1
```

默认产物是 `native/target/release/anxur.exe`。设置 CARGO_TARGET_DIR 时输出到该目录的 release 子目录。配置 ANXUR_SCREENSHOTS 目录后运行测试可导出示例工作区的窗口截图。测试会使用临时目录和虚构数据。

- `src/storage.rs`、`src/db.rs` 和 `src/library.rs` 处理 SQLite、文件副本和路径校验。
- `src/model.rs` 和 `src/actions.rs` 负责日程校验、关联、编辑、撤销和版本冲突保护。写入前保留旧的 JSON 字段。提交成功后才替换内存中的数据。
- `src/view.rs` 将当前视图需要的数据传给 Slint。界面位于 `ui/`，窗口快捷键、拖放与异步文件复制见 `src/window.rs`。
- `node native/calendar.cjs` 可用仓库中锁定的 lunar-typescript 重新生成 1990 至 2060 年的农历标签。调休标识以该依赖已收录的公告为准。超出日期范围只显示公历。
- `python native/snapshot.py release/0.5.0 release/0.6.0` 将工作区备份到新目录，验证 SQLite、版本、文件哈希和相对路径。目标已有 data 或 library 时停止。
- `python native/notices.py` 汇总本机 Cargo 缓存中的依赖许可和 native/licenses。生成安装程序前，将发布版程序、第三方声明和说明文件放入 release/0.6.0。用 NSIS 的 `makensis -INPUTCHARSET UTF8 native/setup.nsi` 构建安装程序。便携版只打包 AnxuR.exe、使用说明.md、THIRD-PARTY-NOTICES.txt。

## 内存验证

`AnxuR.exe --measure` 用正常的 Slint 软件渲染器和程序目录工作区启动非激活窗口，窗口放在屏幕之外，65 秒后自动退出。它不会修改工作集限制或主动清理内存。默认窗口为 1380 × 806 逻辑像素，本机 200% 缩放。按进程 ID 查询 Win32_PerfFormattedData_PerfProc_Process 的 WorkingSetPrivate，同时检查子进程。若有子进程应计入总量。

2026-12-29 在本机 0.5.0 工作区副本上测量，0.6.0 发布版仅有主进程。启动后约 7、14、21、28、34、41 秒的私有工作集分别为 23.50、23.50、23.74、23.74、23.76、23.76 MiB。总工作集为 44.26 至 44.56 MiB。0.5.0 此前同一私有工作集指标约为 219.6 MiB，包含 WebView2。两次采样的窗口状态与时间不同，供本机参考。空闲内存不能代表图片解码、大量导入、最大化或长时间运行时的峰值。
