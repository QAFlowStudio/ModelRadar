# ModelRadar 产品路线图与 V1 交付清单

> 本文是 ModelRadar 的版本实施基线。ModelRadar 定位为无远程业务服务器的本地单机桌面应用：核心逻辑和用户数据均在本机，联网时由本机直接访问 Provider API 和静态公共目录文件。清单用于跟踪范围、开发、验证和发布状态；未完成验收的项目不得标记为完成。阶段工期为单人全职粗略估算，不构成发布日期承诺。

## 1. 产品版本目标

### V1.0 — Windows 桌面模型管理器

让用户在 Windows 桌面端发现、核验、管理并手动使用 AI 模型资源。V1.0 的核心价值是**可信资源目录 + 本地安全配置 + 可验证的模型调用体验**，而不是自动路由或复杂 AI 推荐。

V1.0 发布时，用户应能够：

- 浏览带有来源、证据、地区、账号要求、额度和核验时间的模型资源。
- 明确区分免费 API、受限免费 API、试用、本地开源模型、仅网页免费和未知状态。
- 搜索、筛选、查看 Provider 与 Model 详情。
- 收藏模型，维护个人备注、标签和默认选择。
- 配置受支持的 Provider，并将 API Key 安全保存在 Windows Credential Manager。
- 使用首个 OpenAI Chat Completions Compatible Adapter 进行连接测试和模型对话。
- 查看流式输出、取消请求，并手动切换模型。
- 同步版本化的公共目录；断网时仍可使用本地缓存。

### 非 V1.0 目标

- 自动模型路由、自动故障切换和复杂策略引擎。
- 大规模无审核自动爬取或自动宣称服务“免费”。
- 首发即支持大量 Provider 私有协议。
- 云端账号体系、跨设备同步或托管用户凭据。
- 将免费网页访问、试用额度或本地算力描述为免费 API。

## 2. 版本路线总览

| 版本 | 目标 | 主要交付 |
| --- | --- | --- |
| Foundation | 工程基础 | 文档、CI、依赖锁定、质量门禁 |
| V1.0 | Windows 桌面模型管理器 | 目录、核验、个人资源库、凭据、模型对话、安装包 |
| V1.1 | 资源数据增强 | 更多经过核验的 Provider、证据历史、数据质量工具 |
| V1.2 | 本地可用性观察 | 由用户设备按需执行的可用性观察、变化记录和本地通知；不依赖远程监控服务 |
| V1.3 | 可解释推荐 | 基于能力、质量、延迟、额度和用户偏好的推荐 |
| V2.0 | Local Model Gateway | 本地鉴权网关，兼容 OpenAI Chat Completions API |
| V2.1 | Agent 客户端接入 | Codex、Claude Code 等客户端逐个完成兼容性验证 |
| V3.0 | 智能模型路由 | 用户策略、模型选择、受控回退和决策解释 |

## 3. Foundation — 工程基础与质量门禁

**估算：2–4 个工作日。优先级：P0。**

### 实施清单

- [x] 统一 README、路线图、文档校验器中的章节名称和链接。
- [x] 修复当前文档校验失败；确保 README 的产品分类、方向、技术和项目状态描述一致。
- [x] 为桌面应用生成并提交 npm lockfile。
- [x] 将 CI 安装命令切换为 `npm ci`，禁止依赖未锁定安装结果。
- [x] 检查 Node.js、Rust、Tauri CLI 版本策略，明确最低版本与 CI 版本。
- [x] 将文档校验、前端构建、Rust fmt、Rust test、Rust check 纳入明确的质量门禁。
- [x] 审查工作流触发路径，确保文档、脚本和应用配置变更能触发对应检查。
- [x] 明确当前 Windows CI 是可执行文件构建还是安装包构建，避免误导。
- [x] 建立测试目录和测试命名约定，为后续领域、持久化、适配器测试预留结构。
- [x] 审查 Dependabot PR，逐项验证兼容性，不批量合并大版本升级。
- [x] 确定主分支保护要求：PR、必要检查、代码审查和禁止直接推送（[审查记录 §3](foundation-review.md#3-branch-protection-requirements-f-07)；已由管理员配置并经 [PR #17](https://github.com/QAFlowStudio/ModelRadar/pull/17) 验证生效）。
- [x] 明确许可证决策与发布前责任人；许可证未确定前不对外承诺授权范围（发布负责人待定）。

### 验收标准

- [x] README 与文档校验器一致，文档校验通过。
- [x] CI 使用 lockfile 和 `npm ci`，可重复安装。
- [x] 前端构建、Rust 格式检查、Rust 测试和 Rust 检查均通过（[Windows Desktop CI #52135001872](https://github.com/QAFlowStudio/ModelRadar/actions/runs/52135001872)；22 项 Vitest + 39 项 Rust 单元测试）。
- [x] CI 状态准确区分“编译产物”和“可安装发布包”。
- [x] 主分支保护规则和必需检查已经配置并实际生效（PR #17 验证 `mergeable_state: blocked`，两个必需检查均在 PR 上触发）。

## 4. V1.0 — Windows 桌面模型管理器

**单人全职粗略估算：8–12 周。各阶段按验收结果推进，不以日历时间代替完成度。**

### V1-01：领域模型与 SQLite 持久化

**估算：5–7 个工作日。**

- [x] 定义 Provider、Model、AccessOption、Evidence 的领域模型。
- [x] 定义六类访问分类及其校验规则。
- [x] 定义地区、账号要求、额度、限制、来源、核验时间和置信度字段。
- [x] 明确一个 Model 可关联多个 Provider 和多个 AccessOption。
- [x] 定义数据 Schema、版本号和向前兼容策略。
- [x] 建立 SQLite 数据库及 Migration 机制。
- [x] 建立 Repository 层；SQLite 访问仅由 Rust 负责。
- [x] 准备少量真实、可追溯的种子数据。
- [x] 为领域规则、迁移、Repository 和异常回滚编写测试。

**验收标准**

- [x] 数据模型可表达一个模型的多种访问方式及各自证据。
- [x] 数据库可初始化、升级和重新打开（Rust 单元测试通过；[PR CI #52323479035](https://github.com/QAFlowStudio/ModelRadar/actions/runs/52323479035)）。
- [x] Migration 失败不会留下半更新数据库（事务/回滚测试通过）。
- [x] 核心领域规则和持久化测试通过（Python Schema/种子校验 + Rust 单元测试通过）。

### V1-02：模型资源目录 UI

**估算：5–7 个工作日。**

- [x] 建立首页和模型目录页面。
- [x] 建立 Provider 列表及详情页（详情侧栏展示关联 Provider）。
- [x] 建立 Model 详情页。
- [x] 支持按 Provider、访问分类、地区和能力筛选。
- [x] 支持模型名称、Provider 名称和标签搜索（标签搜索待 V1-03 加上个人标签筛选）。
- [x] 展示免费访问类型、额度、账号要求和限制。
- [x] 展示证据来源、核验时间、地区和信息可信状态。
- [x] 明确展示未知、过期、冲突和待核验状态。
- [x] 完成中英文界面及空状态、错误状态、加载状态。
- [x] 为关键页面建立组件和交互测试（`App.test.tsx` 覆盖目录渲染、搜索、详情选择、Provider URL 校验与流式对话；完整端到端 E2E 仍待补）。

**验收标准**

- [ ] 用户能从目录进入 Provider 和 Model 详情（待 Windows 运行验证）。
- [ ] 筛选、搜索和详情展示的数据与领域数据一致（前端过滤测试通过；IPC 联调待实跑）。
- [x] 不会将 free_web_only、trial 或 local_open_model 误显示为免费 API。
- [x] 中英文资源键一致且无空翻译。

### V1-03：公共目录同步与个人资源库

**估算：4–6 个工作日。**

- [x] 定义公共目录文件格式和 Schema 版本。
- [x] 定义目录 Manifest、版本号、发布时间和文件校验值。
- [x] 实现目录下载和 SHA-256 完整性校验。
- [x] 实现 Schema 校验和数据完整性检查。
- [x] 使用事务更新本地目录。
- [x] 同步失败时保留上一个可用版本。
- [x] 支持离线读取最近一次成功同步的数据。
- [x] 支持手动触发同步并展示同步结果。
- [ ] 建立收藏、个人备注、标签和默认模型功能（收藏/备注/标签已实现，默认模型依赖 Provider 配置）。
- [x] 公共目录数据与个人数据分离存储。
- [x] 覆盖文件损坏、版本不兼容和回滚测试（Rust 单元测试通过；网络失败待 Windows 运行验证）。

**验收标准**

- [x] 下载文件未经校验不得进入正式目录（Manifest/SHA-256/Schema 校验测试通过）。
- [x] 同步失败不会破坏已有可用数据（事务切换与 Repository 测试通过）。
- [ ] 离线状态下目录和个人收藏可正常读取（待 Windows 运行验证）。
- [x] 公共目录更新不会覆盖用户备注、收藏和本地配置（Repository 测试通过）。

### V1-04：Provider 配置与凭据安全

**估算：5–7 个工作日。**

- [x] 建立 Provider 配置页面。
- [x] 支持配置 Provider 名称、Base URL、API 协议和启用状态。
- [x] 校验 URL、协议和必填配置。
- [x] 使用 Windows Credential Manager 保存 API Key。
- [x] SQLite 和普通配置文件只保存凭据引用，不保存明文密钥。
- [x] 凭据读取和调用仅在 Rust 侧完成。
- [x] 提供用户主动发起的连接测试（含费用提示确认）。
- [x] 对日志、错误信息、诊断信息和崩溃信息进行密钥脱敏。
- [x] 处理密钥缺失、权限失败、更新和删除。
- [x] 明确卸载、重装和用户主动清理时的凭据生命周期（见 [Foundation 审查与决策记录 §5](foundation-review.md#5-credential-lifecycle-policy-v1-04)；实机验证待 V1-06）。
- [x] 建立凭据引用、脱敏和内存存储错误路径测试（Rust 单元测试通过；真实 Windows 凭据存储待实机验证）。

**验收标准**

- [ ] 明文 API Key 不进入 SQLite、普通配置文件或日志（代码边界已建立，待实机扫描验证）。
- [ ] 用户可以新增、更新、测试和删除 Provider 凭据（待 Windows 运行验证）。
- [x] 凭据访问失败时给出可理解错误，不泄露密钥。
- [x] 安全测试覆盖脱敏与错误文案路径（Rust 单元测试通过；真实权限失败路径待实机验证）。

### V1-05：模型调用与手动切换

**估算：7–10 个工作日。**

- [x] 定义 Provider Adapter 接口。
- [x] 建立 Provider Registry 和 Model Runtime。
- [x] 实现首个 OpenAI Chat Completions Compatible Adapter。
- [x] 统一消息、请求参数、响应和错误结构。
- [x] 支持普通响应和流式响应。
- [x] 支持取消正在执行的请求。
- [x] 正确处理 401、403、404、429、5xx、超时和网络中断。
- [x] 建立内置模型对话页面。
- [x] 展示当前 Provider、Model 和连接状态。
- [x] 支持用户手动切换模型。
- [x] 切换模型时明确提示上下文是否保留及其限制。
- [x] 为 Adapter 建立契约测试和模拟服务测试（Rust Mock 服务测试通过）。
- [ ] 使用真实服务完成受控联调；测试密钥不得进入仓库和日志。

**验收标准**

- [ ] 至少一个兼容 Provider 可完成连接测试和真实对话（需用户提供授权测试账号）。
- [x] 流式输出、取消和错误提示行为正确（Mock 服务契约测试通过；真实 UI 行为待实机验证）。
- [ ] 用户可以手动切换模型，界面状态与实际请求一致（待 Windows 运行验证）。
- [x] Adapter 契约测试通过且未在测试中暴露密钥（Rust 测试通过；真实日志扫描待实机验证）。

### V1-06：质量验证与 Windows 打包

**估算：5–8 个工作日。**

- [x] 完成单元测试、集成测试、Adapter 契约测试和前端交互测试（[PR CI #52323479035](https://github.com/QAFlowStudio/ModelRadar/actions/runs/52323479035) 全通过）。
- [x] 完成 Windows x64 构建（MSVC 工具链 Windows CI 实跑通过）。
- [x] 启用 Tauri bundler，产出首发 NSIS 安装包（未签名：`ModelRadar_0.1.0_x64-setup.exe`）。
- [ ] 评估并验证 MSI 包；不将尚未验证的格式列为正式支持。
- [ ] 验证 Windows 10/11 x64 安装、启动、升级、卸载和重装。
- [ ] 验证干净用户环境、非管理员用户和中文/空格路径。
- [ ] 验证 WebView2 运行时依赖及缺失时的提示。
- [ ] 验证断网、代理、超时、限流和服务端错误。
- [ ] 验证 SQLite 数据迁移、损坏恢复和备份恢复。
- [ ] 验证 API Key 保存、读取、更新、删除和卸载策略。
- [ ] 验证安装包签名、时间戳和 SHA-256 校验值。
- [x] 将安装包和 SHA-256 校验文件作为 CI Artifact 保存（`modelradar-windows-x64-nsis-installer-unsigned`；测试日志留存于 CI Run）。
- [ ] 完成 Windows 发布检查清单中的全部阻断项。

**验收标准**

- [ ] CI 可重复构建正式安装包。
- [ ] 在干净 Windows 环境完成安装和核心功能验证。
- [ ] 升级不会丢失用户数据，卸载行为符合已公开的数据保留策略。
- [ ] 安装包、签名状态和 SHA-256 均可核验。
- [ ] 所有 P0/P1 发布阻断问题关闭。

### V1-07：Beta、冻结与 V1.0 正式发布

**估算：3–5 个工作日，不含 Beta 观察周期。**

- [ ] 发布内部 Alpha，完成核心流程走查。
- [ ] 发布 Windows Beta，收集安装、运行和 Provider 联调反馈。
- [x] 建立缺陷分级、回归范围和发布阻断规则（见 [Windows 发布清单](windows-release-checklist.md#11-缺陷分级与阻断规则)）。
- [ ] 修复所有 P0/P1 缺陷并完成回归。
- [ ] 冻结 V1.0 功能范围；新增功能进入后续版本。
- [ ] 确定并发布正式许可证和第三方依赖声明。
- [x] 建立并更新 README 文档入口、[安装说明](installation.md)、[用户指南](user-guide.md)、[已知问题](known-issues.md) 和安全说明（发布前仍需按验收结果复核）。
- [ ] 生成 Release Notes、安装包、SHA-256 和签名信息。
- [ ] 创建 GitHub Release，并更新 GitHub Pages 下载入口。
- [ ] 保留构建记录、测试报告和发布审计信息。

**V1.0 发布门槛**

- [ ] V1.0 核心用户路径全部通过。
- [ ] 发布清单无未关闭 P0/P1。
- [ ] Windows 安装、升级、卸载和数据保留验证通过。
- [ ] 安全检查无未处置的高危凭据问题。
- [ ] 文档、许可证、第三方声明和 Release 资产齐全。
- [ ] 发布版本与 Git Tag、构建产物和 SHA-256 一一对应。

## 5. V1.0 之后的版本计划

### V1.1 — 资源数据增强

- [ ] 扩充经过人工或可靠证据核验的 Provider 和 Model。
- [ ] 建立证据变更历史和核验记录。
- [ ] 增加数据质量检查和过期数据提示。
- [ ] 增加数据贡献、审核和发布流程。
- [ ] 不降低证据标准来追求目录数量。

### V1.2 — 本地可用性观察与通知

- [ ] 定义不使用用户凭据的合规探测边界。
- [ ] 记录地区、可用性、延迟和错误趋势。
- [ ] 区分官方状态、公开探测和用户本地调用反馈。
- [ ] 建立变化检测、去重和通知订阅。
- [ ] 支持应用内通知，之后再评估邮件、Telegram 或 Webhook。
- [ ] 对探测频率、来源条款和地区限制进行约束。

### V1.3 — 可解释模型推荐

- [ ] 定义模型能力、上下文、工具调用和多模态等元数据。
- [ ] 收集经用户授权的本地调用质量信号。
- [ ] 允许用户设置成本、速度、能力和地区偏好。
- [ ] 建立可解释排序，展示推荐依据和数据新鲜度。
- [ ] 未知数据不得伪装成精确评分。

### V2.0 — Local Model Gateway

- [ ] 默认仅绑定 `127.0.0.1`。
- [ ] 提供本地 Bearer Token 鉴权和 Token 轮换。
- [ ] 实现 `/v1/models`。
- [ ] 实现 `/v1/chat/completions`。
- [ ] 复用 V1 的 Model Runtime 和 Provider Adapter。
- [ ] 对请求体大小、并发、超时和错误进行限制。
- [ ] 对日志进行脱敏，不记录上游密钥。
- [ ] 提供启动/停止、端口冲突和访问控制设置。
- [ ] 完成安全测试和 OpenAI 兼容性测试。

### V2.1 — Agent 客户端接入

- [ ] 建立客户端兼容性矩阵。
- [ ] 逐个验证 Codex、Claude Code 等目标客户端。
- [ ] 记录配置步骤、支持范围和已知限制。
- [ ] 未通过实际集成测试的客户端不得标记为已支持。

### V3.0 — 智能模型路由

- [ ] 定义用户可控的路由规则和优先级。
- [ ] 基于能力、成本、延迟、稳定性和额度做选择。
- [ ] 提供可解释的选择理由。
- [ ] 允许用户关闭自动路由并固定模型。
- [ ] 设计失败回退、重试上限和防止重复扣费机制。
- [ ] 通过可重复基准和真实场景验证收益后再发布。

## 6. 跨版本质量与安全门禁

- [ ] 所有变更通过独立任务分支和 Pull Request 交付。
- [ ] 不把路线图项目或 UI 占位内容描述为已实现功能。
- [ ] 每个功能必须同时具备实现、测试、文档和可验收标准。
- [ ] 关键业务规则优先在 Rust 领域层验证，UI 不作为唯一安全边界。
- [ ] SQLite 仅由 Rust 访问；密钥仅通过安全凭据存储访问。
- [ ] 所有外部数据均进行 Schema、完整性和来源验证。
- [ ] 所有网络调用均有超时、取消和明确错误处理。
- [ ] 不绕过服务商访问控制、地区限制、速率限制或服务条款。
- [ ] 不在日志、崩溃报告、Issue 或测试快照中暴露凭据。
- [ ] 发布前检查依赖漏洞、许可证和供应链风险。
- [ ] 对外公布的兼容性、免费额度和可用性结论必须有证据和验证时间。

## 7. 计划与实际进度记录

每次阶段验收后更新本表。状态只允许使用：`NOT STARTED`、`IN PROGRESS`、`BLOCKED`、`DONE`。

| 阶段 | 状态 | PR / 证据 | 验收日期 | 备注 |
| --- | --- | --- | --- | --- |
| Foundation | DONE | `fix/v1-foundation-quality-gates`; [审查记录](foundation-review.md); [PR CI #52323479035](https://github.com/QAFlowStudio/ModelRadar/actions/runs/52323479035), [PR CI #52319332732](https://github.com/QAFlowStudio/ModelRadar/actions/runs/52319332732), [Validate #52319332286](https://github.com/QAFlowStudio/ModelRadar/actions/runs/52319332286), [PR #17](https://github.com/QAFlowStudio/ModelRadar/pull/17) | 2026-12-28 | lockfile、`npm ci`、依赖审查、工作流加固、测试约定、Windows CI 门禁、main 分支保护配置及 PR 必需检查验证均已通过。|
| V1-01 数据模型与 SQLite | IN PROGRESS | `crates/modelradar-domain`, `crates/modelradar-storage`, `catalog/`; [PR CI #52323479035](https://github.com/QAFlowStudio/ModelRadar/actions/runs/52323479035) | — | 领域类型、Schema/种子/校验器、SQLite migrations/Repository 及 Rust 测试通过；Windows 实机数据库恢复待验证。|
| V1-02 资源目录 UI | IN PROGRESS | `apps/desktop/src/App.tsx`, `src/App.test.tsx`; [PR CI #52323479035](https://github.com/QAFlowStudio/ModelRadar/actions/runs/52323479035) | — | 目录、搜索/筛选、详情、证据、双语与状态提示已实现；22 项 Vitest（含组件交互测试）与前端构建通过；IPC 联调待 Windows 运行验证。|
| V1-03 目录同步与个人资源库 | IN PROGRESS | `crates/modelradar-catalog-sync`, `apps/desktop/src-tauri/src/sync.rs`; [PR CI #52323479035](https://github.com/QAFlowStudio/ModelRadar/actions/runs/52323479035) | — | Manifest/SHA-256/Schema 校验、事务切换、收藏/备注/标签及 Rust 单元测试通过；HTTP 同步与离线行为待 Windows 实机验证。|
| V1-04 Provider 与凭据 | IN PROGRESS | `crates/modelradar-credentials`, `crates/modelradar-domain/src/provider_config.rs`; [生命周期策略](foundation-review.md#5-credential-lifecycle-policy-v1-04) | — | Windows Credential Manager FFI、URL/SSRF 校验、脱敏、生命周期补偿、配置 UI 与 Rust 测试已实现；真实 Windows 凭据存储与实机日志扫描待验证。|
| V1-05 模型调用与手动切换 | IN PROGRESS | `crates/modelradar-runtime`, `apps/desktop/src/provider-utils.ts`; [PR CI #52323479035](https://github.com/QAFlowStudio/ModelRadar/actions/runs/52323479035) | — | 统一契约、OpenAI Chat Completions Adapter、流式/取消/错误映射、Mock 契约测试与对话 UI 已通过 CI；真实 Provider 联调待授权账号。|
| V1-06 Windows 验证与打包 | IN PROGRESS | `tauri.conf.json`, `.github/workflows/desktop-windows.yml`; [PR CI #52323479035](https://github.com/QAFlowStudio/ModelRadar/actions/runs/52323479035) | — | CI 已构建未签名 NSIS 安装包 `ModelRadar_0.1.0_x64-setup.exe` 与 SHA-256 Artifact；干净 Windows 安装/升级/卸载与签名仍需实机验收。|
| V1-07 Beta 与正式发布 | NOT STARTED | — | — | V1.0 发布门槛 |

## 8. 相关文档

- [开发实施计划](development-plan.md)
- [Foundation 审查与决策记录](foundation-review.md)
- [Windows 打包与发布验证清单](windows-release-checklist.md)
- [安装、升级与卸载说明](installation.md)
- [用户指南](user-guide.md)
- [已知问题与限制](known-issues.md)
- [产品范围](product-scope.md)
- [架构说明](architecture.md)
- [技术设计](technical-design-v0.1.md)
- [开发环境](development.md)
