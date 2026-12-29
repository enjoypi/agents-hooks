# scripts

## 通用

- 只用 Bun 内置 API 与 `node:` 标准库；`package.json` 只放类型检查所需的 devDependencies
- 从仓库根运行（`bun scripts/<x>.ts`），路径相对根；报错与提示用中文
- 脚本不进覆盖率门禁；除 e2e 外不依赖特定 AI agent 工具（钩子、技能等）
- `replace` 不用替换串（`$\`` 等会被展开），改用函数或 `split`/`join`

## e2e

- 用 4 个客户端真实调用模型（约 1 分钟、消耗额度），不进 check.ts；参数见 `e2e/config.yaml`，输出存 `workDir/results/`；`-t '^codex '` 只跑单个客户端
- python、npx、pip 共用一条拒绝原因，断言只能确认其中至少一条被拒；逐条由 `cli/tests/it/deny.rs` 保证
- 测的是已注册的钩子，即 PATH 中已安装的 `guard-bash` 与 `clean-bash`；改代码后先按 README 安装再跑
- 模型在 `workDir` 下执行命令，脚本路径用 `import.meta.dir` 拼绝对路径，不相对仓库根
- 环境检查覆盖命令链尾（脚本放在 `;` 链最后，防链尾逃逸）与 subagent；客户端不支持 subagent 时把其 `subagent` 设为 false
- 环境白名单只从 `cli/config.yaml` 的 `env.allow`、`env.forced` 读，另加 `checkEnv.shellVars` 中 bash 自带变量
- 前提：本机没有自定义配置，或其 `env`、`deny` 与 `cli/config.yaml` 一致；7899 代理可用；Codex 已信任当前 `hooks.json`；agy 读 `~/.gemini/config/hooks.json`；Qoder 有余额
- `env.allow` 须含 `USER`、`LOGNAME`：macOS 上无 `USER` 时 `claude` 读不到钥匙串凭证而认证失败，Bun 的 `os.userInfo()` 返回 `unknown`；e2e 仍用 `id -un` 显式传入，防调用方环境缺失

## check.ts

- 新检查加进 `steps`（各步并发执行）

## lints.ts

- rustc lint 只保留 nightly 与 stable 都认识的，否则 release 报 unknown_lints
- 解析出的 lint 数量低于下限即报错，防止 `-W help` 格式变化后静默删光 lint
- 名字按码位比较排序，不用 `localeCompare`（结果随 locale 变，`--check` 会误报）

## forbid.ts

- 读文件只放过 ENOENT（已跟踪但工作区已删），其他错误抛出
- 扫描清单为空即失败，防止列文件失效时静默通过；禁用项检查豁免自身（正则里本就含禁用项）

## cov.ts

- 一次编译完成 clippy 与测试：`RUSTC_WORKSPACE_WRAPPER=clippy-driver` 让工作区 crate 编译时顺带 lint，违规即编译失败；不要拆成 clippy 与 cov 两次编译
- 带 `--no-cfg-coverage --no-cfg-coverage-nightly`，插桩代码与 release 一致；保留 `CARGO_INCREMENTAL=0`（开增量不更快）
- `cargo llvm-cov test` 用 `.nothrow()` 并原样透传退出码，避免 Bun 的 ShellError 把输出再打印一遍
- 不可并发运行：共用 `target/llvm-cov-target`，会互删 profraw，导致误报失败
- release（stable 工具链与 profile 不同）、rust-analyzer（只出 rmeta，并入会抢锁并互相作废）不共用 `target/llvm-cov-target`
- 始终 `--no-clean`，清理只由 stamp 决定：
  - 硬哈希（工具链与 cargo-llvm-cov 版本、各成员的包名与 target 名）变则 `cargo llvm-cov clean` 全清：成员增删改名后，同名测试 target（都叫 `it`）的旧产物会混入报告
  - 软哈希（其余影响编译或 lint 的输入）变则 `cargo llvm-cov clean --workspace`，只删成员产物、保留依赖；都未变只删 profraw
- 两个哈希合起来须覆盖所有影响编译或 lint 的输入，坑：
  - 环境变量用白名单，前缀匹配会被 `CARGO_TERM_COLOR` 等无关变量搅得 stamp 抖动
  - `clippy.toml` 改动不触发重编，不进 stamp 就不会重新 lint
  - 不用 `cargo config get`（需 `-Z`）
