# the-omega-institute/trureturing-live-template 工具入口

组件的用途、开发仓库和示例见 [Chrono Harness 用户与开发者入口](https://github.com/chrono-harness/chrono-harness-main)。

开发分支为 `main`，正式分支为 `main`。本仓选装 `cache`、`ci`、`diagnostics`、`distribution`、`harness`、`host-bootstrap`、`host-release`、`inputs`、`instructions`、`judge-ci`、`judge-cost`、`judge-filemap`、`judge-mixed`、`judge-projects`、`registration`、`judge-routes`、`judge-workflow`、`pr`、`test-git`、`worktree`、`verus`。

[组织协作规范](https://github.com/chrono-harness/chrono-harness-instructions/blob/dev/docs/contributing.md)

首次检出运行 `mise trust` 和 `mise run harness-setup`。本仓默认安装策略为 `stable`。固定配方读取 [.config/mise/conf.d/chrono-harness.toml](../.config/mise/conf.d/chrono-harness.toml)。模板答案 `tool_versions` 可以为每个工具选择 stable、preview 或精确标签。临时运行 `CHRONO_TOOL_CHANNEL=preview mise run harness-setup` 会为已选组织工具安装各自最新测试版，也可以把 `preview` 换成 `stable` 或精确的 `v` 标签。再次运行普通安装即可恢复本仓选择。CI 使用 `sh .chrono-harness/install-tools.sh`，支持相同设置。各分支、标签和 detached HEAD 使用相同规则。

刷新根指南使用 `mise run harness-setup`。`.chrono-harness/rules.json` 可用 `all` 配合 `exclude`，或 `only` 配合 `include` 逐项选择规则 ID，`off` 关闭继承。

本仓安装器使用正式版 `chrono-host-release` v0.1.15 解析版本，并为下载请求生成新跳转。选中的版本及两个平台的摘要保存在 `.chrono-harness/state/tool-selection/versions.toml`。安装器验证当前平台的命令文件后才发布回执。Runner、CI 判官、FILEMAP 判官和登记判官固定到本仓验收的正式标签，供首次设置和原生 CI 使用同一组版本。

### 保存各工具的版本选择

首次准备完成后，在干净的 Git 工作区运行 Copier 更新。下面的命令把仓库默认值设为最新测试版，让 `chrono-pr` 跟随最新正式版，并把 `chrono-diagnostics` 固定到 `v0.1.0`。其余已选工具跟随仓库默认值。

```sh
uvx --from copier==9.19.1 copier update --defaults --vcs-ref :current: \
  --answers-file .chrono-harness/template-answers.yml \
  -d tool_install_channels=preview \
  -d 'tool_versions={"chrono-pr":"stable","chrono-diagnostics":"v0.1.0"}'
mise run harness-setup
```

把 Copier 更新的答案和生成文件一并提交，其他检出和 CI 就会使用相同的选择。`tool_versions` 的键是工具命令名，每个值都可以是 `stable`、`preview` 或精确的发行标签。`tool_install_channels` 还支持 `pinned`，用来读取仓库的固定配方。[固定配方](../.config/mise/conf.d/chrono-harness.toml)

要临时让全部已选组织工具跟随最新测试版，在仓库根目录运行 `CHRONO_TOOL_CHANNEL=preview mise run harness-setup`。下次运行普通的 `mise run harness-setup` 会再次采用保存的逐工具选择和仓库默认值。`CHRONO_TOOL_CHANNEL` 也接受 `stable` 或完整标签；每个已选工具都须提供对应发行。用 `mise current` 查看实际安装的版本。

在 mise 配置的 `[settings]` 中设置 `disable_tools = ["http:chrono-cache"]` 可停用对应工具，再次运行安装即生效。

首次准备宿主使用 Git、mise 和系统命令。模板会从 origin 识别 GitHub 仓库及其默认分支，再用本次核验过的 `chrono-host-bootstrap` 执行 `prepare-template`。若用户禁用该工具，首次准备仍会从随附配方临时安装一份，校验摘要并在用完后删除。

本仓默认接纳全部上游规则，可在 `.chrono-harness/rules.json` 按 ID 选择。安装后即可从根 [CLAUDE.md](../CLAUDE.md) 阅读本仓选中的规则与追加说明。

用 `mise exec -- chrono-pr pr-reminders` 查看本地提醒，再运行 `mise exec -- chrono-pr pr-status --pr NUMBER --head-sha SHA` 查询 GitHub。

chrono-pr 的仓库和目标分支来自 origin。平台提供的事件或 Git 远端 HEAD 决定默认分支。PR 查询的必需检查与时限可在 `.chrono-harness/pr-policy.json` 配置。

新建 GitHub Issue 即可使用随仓路线图。默认的 Issue 和里程碑工作流跟随本仓默认分支；登记 `.chrono-harness/release.json` 的 `version` 后，路线图可按该版本归集事项。

本地检查使用 runner 保管原件的仓库，可在首次 setup 并提交宿主配置后，从仓库根目录运行以下命令。选装后再次运行 `mise run harness-setup`，将生成的宿主保留策略提交到仓库。

```sh
uvx --from copier==9.19.1 copier update --defaults --vcs-ref :current: --answers-file .chrono-harness/template-answers.yml -d local_check_retention=true
```

若最后一次成功的本地完整检查报告也应到期，在同一条命令加上 `-d 'expire_local_check_slots=[".chrono-harness/state/collection/check.json"]'`，将示例路径换成本仓登记的实际报告路径。默认列表为空。需要长期使用的结果应在窗口内转入持久存储。

## 添加业务文件

宿主的 [config.json](config.json) 在 `registries.filemap` 选定 [FILEMAP.json](FILEMAP.json)。路径从仓库根目录算起。登记随对应的源码和测试一并提交。

1. 在 FILEMAP 的 `files` 添加实际路径、`owner`、`surface`、`cost` 和 `edges`。成本未测时可以引用 `unmeasured`。已有测试覆盖该文件时，写一条 `test-execution` 边并指向该测试的 ID。
2. 新测试的命令、实现语言、负责方及相应的被测项目或脚本登记在 [projects.json](projects.json)。在 FILEMAP 的 `execution_plans` 填入该测试要执行的操作 ID。模板中的 `test:setup-proof` 对应首次设置脚本、Verus 源码和生成文件的逐字比较。
3. 对需要证明的程序，在 `verification.roots` 填入会编译该文件的证明根及其操作。普通文档可以按 README 的数据登记作例子。

从仓库根目录运行 `mise exec -- chrono-harness check` 执行登记的检查。GitHub 上的 `check` 作业使用 PR 的合并提交，或 push 事件的前后提交。若文件漏登，打开该次运行的检查报告，按报错的路径补全登记。首次安装与宿主绑定的结果单独显示在 `Linux setup` 和 `macOS setup` 作业。

在已经包含登记的两次提交间，维护者可以查询应执行的测试。以下命令读取当前提交和它的第一父提交。

```bash
set -o pipefail
jq -n --arg base "$(git rev-parse HEAD^1)" --arg candidate "$(git rev-parse HEAD)" \
  '{config: ".chrono-harness/config.json", base: $base, candidate: $candidate}' | \
  mise exec -- chrono-judge-filemap endpoint-tests
```

输出的 `tests` 是本次选中的测试。查看 `findings` 中每个 `level: error` 的路径并修正登记。首次设置的现有文件及其使用方见[验证说明](verification/README.md)。

## 依赖更新

从绿色按钮新建的仓库每天检查 GitHub Actions，并将更新目标设为仓库当前的默认分支。在 GitHub 仓库设置中开启 **Allow auto-merge**，并为该分支指定实际 PR 状态检查为必需，Dependabot PR 便会在检查通过后自动合并。

CI 使用提交 SHA 固定的安装 Action 准备宿主并读取 PR 提醒。Dependabot 为 `chrono-host-bootstrap` 和 `chrono-pr` 分别提交升级 PR。每条 PR 在 Linux x86_64 和 macOS arm64 验证该次提交配方指定的二进制。其他选装工具在 setup 作业中继续验证所声明的安装通道。

在新仓运行首次 `mise run harness-setup`，提交生成的仓库和分支设置，再调整依赖更新。Copier 的 `dependabot_updates` 接受原生 v2 更新列表。每项使用 `package-ecosystem`、`directory` 或 `directories` 和 `schedule`；例如将现有 `schedule.interval` 从 `daily` 改为 `weekly`。将你要采用的完整列表写入一个 YAML 数据文件，顶层字段为 `dependabot_updates`，然后运行：

```sh
uvx --from copier==9.19.1 copier update --defaults --vcs-ref :current: --answers-file .chrono-harness/template-answers.yml --data-file updates.yml
```

要保留依赖更新 PR 并手动合并，在数据文件中设置 `dependabot_auto_merge: false`。要停用定期版本更新，设置 `dependabot_updates: []`。检查并提交生成的 `.github/dependabot.yml`、`.github/workflows/dependabot-auto-merge.yml` 和模板答案的变更。GitHub 的安全更新可在仓库设置中单独管理。
