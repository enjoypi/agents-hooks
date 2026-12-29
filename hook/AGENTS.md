# hook

## 职责

- 纯逻辑：协议解析与输出（`client`）、拒绝规则（`deny`）、命令包装（`wrap`）、决策（`policy`）；不读文件、不碰进程环境

## 协议

- 协议差异只写在 `client.rs`；codex 委托给 claude，只是不回传 cwd（每条命令独立进程）
- claude/codex 改写时返回 `permissionDecision: "allow"`（codex 只接受 allow 搭配 updatedInput），因此跳过授权提示（plan 模式除外）；权限规则按改写后的命令匹配，settings 中按原命令写的 allow/ask/deny 均不可靠；antigravity 一律 allow
- 工具名缺失、shell 工具的命令缺失或不是字符串时 `parse` 返回 `None`，由 cli 拒绝；放行会让护栏在客户端改字段名后静默失效
- 改写保留 `tool_input` 其余字段；`serde_json` 未开 `preserve_order`，键序会变，客户端不依赖键序

## 正则

- 按 UTF-8 字符匹配（Unicode 模式）：非 ASCII 字面量、字符类、`.` 均按字符；`\w`、`\b` 为 Unicode 语义，中文等算词字符，与旧 JS 实现（ASCII）仅在命令名紧贴非 ASCII 字母时不同
- 性能：Unicode 的 `\w`、`\b` 让每次编译多约 0.6ms；规则里写 `[0-9A-Za-z_]` 与 `(?-u:\b)`，同时与旧 JS 的 ASCII 语义一致
- 不支持 lookaround 与反向引用；字符类内 `&&`、`--`、`~~` 是集合运算，字面量须转义
- 只在命令非空时编译

## cwd 回传

- 内层 bash 退出时仅在目录变化时写 cwd 文件，内容是一行 `builtin cd ${ZSH_VERSION:+-q} -- <%q 路径>`；外层仅在文件属于本人且不是软链接时 `.` 执行并 `rm`（共享 `/tmp` 下他人可从 `ps` 看到路径并抢先写入），不 cd 的命令零额外进程
- 写 cwd 文件失败须静默且不影响退出码：沙箱中 TMPDIR 可能不可写，`set -e` 下 trap 失败会改写退出码
- 外层包成自删除函数 `__ce`，退出码存 `$1`，不留变量与函数；不用 `read <f`：命令含 `<` 时 Claude Code 不再置空 stdin
- 外层避免 fork：不用 `$(<f)` 与 `(exit n)`
- 不用 fd 回传：后台进程继承 fd，外层 `$(…)` 会等到它退出；不让 clean-bash 常驻中转：多一级进程
- 命令自设 `trap … EXIT` 会覆盖回写
