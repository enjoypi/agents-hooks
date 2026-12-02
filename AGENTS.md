# Harness of Rust

## 全局优先原则

- 精简无歧义、人工可维护
- 简体中文、全角标点；文件名用英文
- 待确认问题逐项提问，说明前因后果；选项编号，*推荐*选项在第 1 项
- 新建文档先征得同意
- 脚本用 Bun + TypeScript，不用 Perl、Python、Bash
- SOLID：类/模块/函数单一职责；拆分胖接口；有两个及以上实现时用 Interface/Trait，不用继承
- DRY：同一逻辑只留一份，抽成函数/模块
- YAGNI：只写当前所需；依次复用仓内代码、stdlib、平台原生能力、已装依赖，都不行才写最小可用实现
- 文件（含测试）≤ 512 行，函数 ≤ 64 行，超限即拆
- 不写注释或 docstring；删除改动代码中的注释
- timestamp 用 timeUnixNano + RFC 9557（进程时区）
- 配置用 yaml；默认值、数值常量、业务字符串常量从配置读取
- secrets 用 sops 管理，yaml 不设默认值，写法 *db_password: "${DB_PASSWORD}"*
- 输出 OpenTelemetry 日志供 AI 分析，日志禁含 secrets
- 相互独立的任务与逻辑并发执行；有共享状态时比较同步方案再选，并说明理由
- 版本号按 Semantic Versioning 2.0.0 自动更新
- 测试先行：先写失败的测试再实现；测试与业务代码拆分文件
- 覆盖率先达 branch 100%，再达 region 100%
- Web 前端测试断言 DOM 与计算样式，不截图、不比像素
- 后端 API 遵循 RESTful：资源路径、HTTP Method 语义、状态码、返回体
- 前端用后端生成的 OpenAPI 通信并做强类型检查，不猜测接口
- 前端可独立部署到 CDN
- 不自行新建 git branch 或 worktree
- git commit message 单行、≤ 128 个 UTF-8 字符、无 Co-Authored-By 等签名，格式 "[TASK-ID ]type: 业务描述"，type ∈ build/chore/ci/docs/feat/fix/perf/refactor/revert/style/test；TASK-ID 由用户提供，无则省略
- Plan 用至少 3 个 subagent 从不同角度推敲（含 1 个批判角度）；定稿后将 <plan> 移至项目目录，无需确认；执行完毕后删除
- 后台长任务设约 20 分钟一次的兜底检查确认进展
- 跨会话适用的规则、原则、坑写入对应领域的 AGENTS.md（去重合并，单文件 < 256 行），不写入 TODO.md 或 MEMORY；一次性规则丢弃
- TODO.md 仅作任务清单，任务完成即删除

## 文档分工

- AGENTS.md 给 AI：只写规则、约束、同步清单、非显然的原因与坑，不复述能从代码或配置直接读出的事实；改动 `cli/`、`hook/`、`scripts/` 前先读该目录的 AGENTS.md
- `docs/requirements.md` 给人：只写业务需求，不写命令、路径、字段名、退出码等技术细节；新功能按“用途、输入、输出、规则、异常”加一节
- `README.md` 只写使用方法
- 同一内容只写一处，别处用“节名”引用；改节名时同步各引用处

## 日常命令

- 开发环境：README“从源码构建”所需之外，另需 cargo-llvm-cov（`cargo install cargo-llvm-cov`）与 Bun；nightly 由 rust-toolchain.toml 自动安装；lints.ts 也用 stable
- e2e：`bun test ./scripts/e2e/tools.e2e.ts`，用法与前提见 scripts/AGENTS.md“e2e”
- 检查只跑 `bun scripts/check.ts`，不单独 build、test、clippy、tsc；提交前须全绿
- release 只用 stable：构建前先跑 `cargo +stable test --release --locked`，构建命令见 README“从源码构建”

## 测试与覆盖率

- 覆盖率门禁：branches、regions 均须 covered == count，不看 percent；regions 的 count 为 0 视为插桩失效，branches 为 0/0 视为满；不足时先按缺失 branch 补测试，branch 满了再按缺失行补 region
- 依赖不插桩（cargo-llvm-cov 默认）；禁止 `#[coverage(off)]`，禁止靠排除文件凑 100%
- 泛型函数与 `#[inline]` 函数按实例（含跨 crate）各插一份桩，llvm-cov 取单个实例最大值而非并集，故每个实例都要测全；pub API 不用泛型、不加 `#[inline]`
- 计入方式：`if`、`&&`、`||` 计 branch；`?` 的错误返回、`match` 每个分支、每个闭包体各计 1 个 region；derive、`tracing` 宏不产生 region
- 每个能失败的 `?` 都要有一条让它失败的测试
- 组合子（`.map(f)`、`.and_then(f)`）只在写法自然时用，不用来躲覆盖

## Rust 工程

- Cargo workspace，crate 放根目录 `<name>/`，`members` 显式列出；成员的 package 字段与 `[lints]` 均继承 workspace
- 依赖版本与 features 只写在根 `[workspace.dependencies]`，外部依赖版本写 `*`，由 Cargo.lock 锁定；成员与 dev-dependencies 只写 `x.workspace = true`
- 日常用不锁日期的 nightly（rust-toolchain.toml），随 `rustup update` 升级；不用任何 unstable 功能（scripts/forbid.ts 把关）
- clippy.toml 的 `msrv` 取当前 stable 版本，stable 升级后同步；`incompatible_msrv` 借它拦住 stable 编不过的新 API
- lib 设 `test = false`、`bench = false`、`doctest = false`；bin 设 `test = false`、`bench = false`；保证 RA 默认 `--all-targets` 检查通过
- 每个 crate 只有一个集成测试入口 `tests/it/main.rs`，其余为按被测模块命名的子模块
- 非测试代码禁 unwrap、expect；clippy.toml 只对测试函数放开，测试 helper 不在豁免内，须返回 `Result`。唯一例外是不可能失败的调用：
  - 放进不返回 `Result`、`Option` 的私有函数，标 `#[expect(clippy::expect_used, reason = "…")]` 后用 `.expect("…")`（不产生 region，真出错时 panic）
  - 不为它写 `?` 或 `map_err` 闭包，也不用 `unwrap_or_default()`、`.ok()` 吞错

## Lint

### 配置

- 根 Cargo.toml `[workspace.lints]` 逐条列出全部 lint；组级 all、cargo、nursery、pedantic 为 deny，不设组级 `restriction`，restriction lint 逐条 deny，故 `blanket_clippy_restriction_lints` 为 deny；`unsafe_code` 为 forbid
- 改级别、`rustup update` 后 check 变红或报 lint 不同步时，先跑 `bun scripts/lints.ts`，再修代码或按白名单补 allow；工具链升级引起的修正单独一个 commit
- 不开 clippy.toml 的 `check-private-items`（测试函数会被要求写 `# Panics` 文档，与无注释规则冲突）

### allow 白名单

allow 只限下列各项，新增须归入其一并写进本节：

- 互斥（每对前者 allow）：`implicit_return`/`needless_return`、`question_mark_used`/`question_mark`、`self_named_module_files`/`mod_module_files`、`pub_with_shorthand`/`pub_without_shorthand`、`redundant_pub_crate`/`unreachable_pub`；由此结尾不写 `return`、用 `?`、模块用 `x.rs` + `x/` 不用 `mod.rs`、crate 内可见用 `pub(crate)`
- 与无注释规则冲突：`missing_docs`、`missing_docs_in_private_items`、`missing_errors_doc`
- 局部 `#[expect]` 只用于 `clippy::expect_used`，用法见本文件“Rust 工程”
- 与其他规则冲突：`single_call_fn`（64 行拆分）、`tests_outside_test_module`（测试分文件）、`missing_trait_methods`（部分默认方法 unstable）、`missing_inline_in_public_items`（见本文件“测试与覆盖率”）、`unused_crate_dependencies`（cargo test 时 bin 与集成测试误报）、`wildcard_dependencies`（版本写 `*`）、`non_ascii_literal`（字符串一律 UTF-8，可直接写中文）

### deny 带来的写法

- `semicolon_*_block` 两条：不写 `{ …; };`
- `*separated_literal_suffix` 两条：不写字面量类型后缀，用类型标注
- `pattern_type_mismatch`、`ref_patterns`：对引用 match 改用组合子
- `field_scoped_visibility_modifiers`：字段私有，加访问方法
- `std_instead_of_core`、`std_instead_of_alloc`、`alloc_instead_of_core`：`core::`、`alloc::` 优先于 `std::`
- `absolute_paths`（阈值 1）：多段路径一律 `use` 导入具体项；与本地项重名时改名或用 `as` 别名
- `too_many_arguments`（阈值 3，含 `self`）、`fn_params_excessive_bools`（阈值 0）：多参数打包为 `Copy` 结构体，字段私有；不传 bool 参数，用 `&io::Result<()>` 等替代
- `exhaustive_enums`、`missing_copy_implementations`、`trivially_copy_pass_by_ref`：pub 单元枚举加 `#[non_exhaustive]`、derive `Copy`，方法按值收 `self`；跨 crate 不 match 其变体（必需的 `_` 分支无法覆盖）
