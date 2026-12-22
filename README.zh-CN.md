# HJson

[English](README.md)

HJson 是一个用 Rust 和 Native Shell（NSH） 构建的原生 JSON 查看与结构对比工具。它适合快速打开来自文件、剪贴板、手动输入、URL 或会话历史的 JSON，并以格式化文本和可导航结构树的方式检查内容。

所有解析、格式化、对比和历史状态都保留在本机应用内。

## 功能

- 从剪贴板、文件、URL、手动输入、示例数据或会话历史打开 JSON。
- 从文件管理器打开 `.json` 文件；macOS 上应用已运行时也能继续打开，多份文件分别进入标签页。
- 以格式化文本、结构树，或左右并排的方式查看文档。
- 在全局「设置 → 递归展开 JSON 字符串」中控制 doc 和 diff 的解析（默认开启，重启后保留）。开启后解析根节点及嵌套字符串中的有效 JSON 并按结构对比；关闭则保留字符串类型，切换应用于已打开内容。解析失败保留字符串；包括 `"123"`、`"true"`、`"null"` 等 JSON 标量。历史保留原始输入；编辑时不改写输入，锁定编辑后应用最新设置。复制/导出使用展示文本。额外解析有深度、层数和工作量上限。
- 在文档工具栏中切换三种展示模式：左右分栏、仅文本、仅结构树。
- 按 key 或 value 过滤结构树，展开/收起节点，并把树节点选择联动到原文行。
- 从结构树右键菜单复制 key、标量值、子树、JSONPath / JSON Pointer / jq 路径，或完整文档。
- 在新标签页打开任意树节点子树，也支持把可解析的 JSON 字符串打开为独立文档。
- 对 `created_time`、`updated_at`、`epoch`、`timestamp` 等时间语义字段展示时间戳提示。
- 按 JSONPath 对比两份 JSON：对象 key 顺序无关，数组按下标对齐。
- 在设置中调整语言、外观、JSON 字体、自动换行、行号、key 排序和语法主题。
- 通过 tag release 产出 macOS、Linux 和 Windows 安装包或压缩包。

## 双击打开 JSON

首次使用时，将 HJson 设置为 `.json` 文件的默认打开应用：

- **macOS：** 将打包后的 `HJson.app` 放入「应用程序」。在 Finder 中选中一个 `.json` 文件，打开「显示简介 → 打开方式 → HJson → 全部更改」。
- **Linux：** 安装 `.deb` 后，在文件管理器的文件属性中，将 JSON 的默认打开应用设为 HJson。
- **Windows：** 将 zip 解压到固定目录。右键一个 `.json` 文件，选择「打开方式 → 选择其他应用」，选中 `hjson.exe`，并设置为始终使用此应用打开 `.json` 文件。

macOS 和 Linux 安装包仅声明 JSON 关联。其他类型文件保持原来的双击行为，包括 `.jsonc` 和 `.json5`。
也可以直接传入一份或多份 `.json` 文件路径，例如 `cargo run -- "path to/data.json" other.json`。

## 快捷键

非 macOS 平台使用 `Ctrl` 替代下表中的 `Cmd`。

| 快捷键 | 操作 |
| --- | --- |
| `Cmd+T` | 新建导入标签页 |
| `Cmd+D` | 新建对比标签页 |
| `Cmd+O` | 打开文件 |
| `Cmd+Shift+V` | 从剪贴板粘贴 JSON |
| `Cmd+W` | 关闭标签页 |
| `Cmd+Shift+H` | 切换历史侧栏 |
| `Cmd+1` ... `Cmd+9` | 选择标签页 |
| `Cmd+F` | 聚焦文档结构树过滤框 |
| `Cmd+Shift+E` | 展开结构树 |
| `Cmd+Shift+C` | 收起结构树 |
| `Cmd+[` / `Cmd+]` | 在差异间跳转 |
| `Cmd+=` / `Cmd+-` / `Cmd+0` | 放大、缩小、重置缩放 |
| `Cmd+Ctrl+F` | macOS 切换全屏 |
| `F11` | 非 macOS 平台切换全屏 |

在文档页内，`Tab` 会在文本区和结构树之间切换焦点。结构树中可以用方向键和 `Enter` 导航、展开节点。原文文本区中可以用方向键、Page、Home 和 End 滚动。

## 开发

前置条件：

- Rust stable 工具链。
- NSH 原生构建依赖：macOS 14+、Linux GTK 4.14+、Windows 10 1809+。

运行应用：

```sh
cargo run
# With the NSH CLI: nsh run
```

国际化使用 NSH 内置 `t!` 和 `set_locale`。词典仍放在 `locales/*.toml`；
`build.rs` 为 Cargo 启动和测试嵌入词典，NSH CLI 加载同一份词条。
语言配置继续使用 `auto`、`en`、`zh`，默认英语；`auto` 跟随设备首选语言。

液态玻璃只需在“设置 → 外观”中统一开关（`liquid_glass`，默认关闭）。
公共工具栏、侧边栏和提示浮层在 macOS 上使用 NSH 原生玻璃与模糊回退，
其他桌面后端保留实色。JSON 编辑器、结构树和设置表单保持不透明。
设置窗口自身保持不透明，导航区使用高遮蔽度玻璃，避免后方文档文字透出。
材质策略集中在公共 chrome 模块，不给每个按钮单独设置；切换不会重建已打开窗口。

### 组件规范

- 独立页面、面板和表单使用 `#[component]`，输入通过 `#[derive(Props)]` 声明。
  可变化的输入使用 `Prop<T>`；固定标签页 ID、初始草稿值使用普通字段。
- 可复用展示组件通过 `Scope` 发出事件，不接收整个 `HJsonApp`。
  首页、首页操作项、导入表单、字段选择器遵循这一约定；设置行通过 slot 接收控件。
- 应用容器从根 context 获取 `HJsonApp`；每个按 ID 管理的标签页提供自己的
  `DocState` 或 `DiffState`。模型、异步任务和编辑器引用仍归标签页所有，
  组件管理视图 effect 和局部控件。非活动页保持挂载，保留编辑器实例与撤销历史。
- 布局辅助和底层控件配置保留普通函数，例如 `chrome::icon_button` 和
  `json_text::editor`，避免包装后丢失底层 NSH 控件的完整 builder 接口。

### Rust 格式化

`rustfmt.toml` 固定 Rust 2024 风格、4 空格缩进、100 列行宽和 Unix 换行。
使用项目统一命令格式化：

```sh
python3 scripts/format-rust.py
```

脚本只在 Rust 条目之间补空行（函数、类型、impl/trait 成员、use 与后续条目），
再调用稳定版 rustfmt。属性、文档注释紧贴定义；函数体内的语句及相邻 use/mod
声明保持紧凑，不处理自动生成的 `.nsh` 工作区。需要 Python 3、rustup 和
stable 的 rustfmt 组件，无需安装 Python 依赖。直接运行 `cargo fmt` 会保留
空行，但不会主动补缺失的条目分隔。不要设置 `blank_lines_lower_bound = 1`，
它还会给语句和属性之间添加空行。CI 在 push 和 PR 时检查统一格式。

检查项目：

```sh
python3 scripts/test-format-rust.py
python3 scripts/format-rust.py --check
cargo check
cargo test
git diff --check
```

构建 release 二进制：

```sh
cargo build --release
```

## 发布

推送 `v*` tag 会触发 GitHub Actions release workflow，并发布以下平台的安装包或压缩包：

- macOS arm64 和 x86_64
- Linux arm64 和 x86_64
- Windows arm64 和 x86_64

手动运行 workflow 只会构建并上传 artifacts，不会发布 GitHub Release。
