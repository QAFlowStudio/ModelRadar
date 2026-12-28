# 已知问题与限制

> 本文按 [路线图](roadmap.md) 的"状态真实"原则记录当前未验收范围。已通过 CI 的项目不代表已在真实 Windows 环境验收；未完成项目不计入 V1.0 发布门槛。

## 1. 安装包与发布

- CI 产出的 NSIS 安装包**未签名**，也没有 Authenticode 时间戳；Windows SmartScreen 可能提示未知发布者。
- 仅构建并验证了 NSIS `.exe` 格式；MSI 格式尚未评估或验证，不列为正式支持。
- 尚无 Release Tag、Release Notes、正式许可证文本或第三方依赖声明；V1.0 尚未发布。
- CI Artifact 为短期产物，不能当作正式 Release 资产。

## 2. 尚未完成的 Windows 实机验收

- 干净 Windows 10/11 x64 的安装、启动、升级、卸载与重装。
- 标准权限用户、新建 Windows 用户、中文用户名/中文路径、含空格路径。
- WebView2 Runtime 缺失或安装失败时的提示行为。
- 断网、代理、超时、限流和服务端错误的真实环境验证。
- SQLite 数据迁移中断恢复、损坏恢复、备份恢复与版本回退。
- API Key 在真实 Windows Credential Manager 中的保存、读取、更新、删除、权限失败与卸载策略验证，以及日志/诊断的密钥扫描。

## 3. 功能范围限制

- 真实 Provider 联调尚未进行；当前只有 Mock 服务契约测试证明 OpenAI Chat Completions Compatible Adapter 的请求格式、响应解析、流式事件、取消和 HTTP 错误映射。
- 仅支持 `openai_chat` 协议；未实现自动路由、自动故障切换、批量 Provider 私有协议、Gateway 或监控服务。
- 目录种子数据规模小，且所有访问选项均为 `unknown` / `unverified`，不提供任何"免费 API"结论。
- 默认模型依赖 Provider 配置；"一键清除所有本地数据与凭据"尚未实现，凭据清理需按 [安装说明](installation.md) 手动进行。
- 完整端到端 E2E 测试尚未补齐；当前有前端单元测试、App 组件交互测试、Rust 领域/持久化/适配器契约测试与 Python 目录校验器。

## 4. 工程状态

- 文档/目录校验、前端构建与测试（22 项 Vitest）、Rust fmt/test/check（39 项）、NSIS 构建与 SHA-256 生成已在 [Windows Desktop CI #52323479035](https://github.com/QAFlowStudio/ModelRadar/actions/runs/52323479035) 与 [Validate #52323479066](https://github.com/QAFlowStudio/ModelRadar/actions/runs/52323479066) 通过 PR 必需检查实跑通过。
- `main` 分支保护与实际生效验证记录在 [Foundation 审查与决策记录](foundation-review.md)；PR 合并仍需至少一个批准且必需状态检查通过。
- 每次阶段验收后更新 [路线图](roadmap.md)，未通过的验收标准保持未勾选。
