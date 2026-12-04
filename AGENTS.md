# AGENTS.md

## 仓库与推送规则

本项目配置了两个远端：

| 远端 | 地址 | 角色 |
| --- | --- | --- |
| `origin` | https://git.iswxl.cn/aipno/mchose-linux.git | 内网主仓库，日常提交优先推送到这里 |
| `github` | https://github.com/aipno/mchose-linux.git | 外部镜像，仅对外发布时使用 |

规则：

1. 日常提交一律先推送到 `origin`，例如 `git push origin main`。
2. `github` 只在必要的版本推进（发版、里程碑，或维护者明确要求对外同步）时推送。
3. 禁止向 `github` 推送 `origin` 中不存在的提交：GitHub 上的提交必须是内网仓库的子集。
4. 需要同步 GitHub 时，先确认相关提交已推送到 `origin`，再执行 `git push github main`。
5. `.githooks/pre-push` 会拦截违反第 3 条的推送；新克隆的仓库需执行 `git config core.hooksPath .githooks` 启用。
