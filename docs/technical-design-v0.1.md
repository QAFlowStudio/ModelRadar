# ModelRadar V0.1 技术设计与实施规范

> 状态：已确认的 V0.1 实施基线；后续版本：V0.2 Local Model Gateway；更新日期：2026-12-27。

## 1. 已确认的产品与技术决策

| 决策项 | 结论 |
|---|---|
| 核心载体 | Windows 桌面软件 |
| 桌面框架 | Tauri 2 |
| 前端 | React + TypeScript + Vite + i18next |
| 后端 | Rust |
| 本地数据 | SQLite |
| 资源数据 | Hybrid：在线公开目录 + 本地缓存 |
| License | Custom；个人免费，企业商业使用按正式授权条款执行 |
| 模型使用目标 | ModelRadar 内部使用 + 后续外部 Agent 接入 |

ModelRadar 是免费及可试用 AI 模型资源发现、分类、验证、管理与统一切换工具。资源准确性、证据可追溯性和实际可用性优先于目录规模。

核心原则：
- 公开资源目录与用户私有配置分离。
- 免费类型、服务状态、用户资格和额度状态分别表达。
- 网页免费不等于免费 API；本地开放模型不等于零算力成本。
- 未经明确同意，不使用用户凭据执行后台探测。
- 不绕过供应商访问控制、地区限制、速率限制或服务条款。
- API Key 不进入公开目录、源码、日志或普通数据库字段。

## 2. 版本边界

### 2.1 V0.1 — Desktop Model Manager

V0.1 交付一个可安装的 Windows 桌面应用，用户可以发现和筛选资源、查看证据、收藏资源、配置 API、测试连接、在软件内对话并手动切换模型。

| 功能 | V0.1 |
|---|---|
| 模型资源目录、六类免费状态、来源证据 | 必须 |
| 搜索、筛选、详情、收藏和备注 | 必须 |
| SQLite 本地缓存 | 必须 |
| 在线目录版本检查、更新和离线读取 | 必须 |
| API 配置和凭据保护 | 必须 |
| OpenAI Chat Completions 兼容接入 | 首批实现 |
| 连接测试、内部对话、流式输出和手动切换 | 必须 |
| 本地 HTTP Gateway | 不实现 |
| Codex / Claude Code 兼容承诺 | 不作承诺 |
| 大规模自动爬虫、网页自动登录 | 不实现 |
| 本地模型下载和运行管理 | 暂缓 |
| 云端账户、跨设备同步 | 不实现 |
| 自动路由和自动回退 | 不实现 |

网页免费、本地开放模型和试用资源可以进入目录，但暂不支持直接调用的资源只提供准确说明和官方入口。

### 2.2 V0.2 — Local Model Gateway

V0.2 增加本机 HTTP API Gateway，让兼容的外部 Agent 连接 ModelRadar。Gateway 必须复用 V0.1 的 Model Runtime、Provider Adapter 和 Credential Manager，不得复制供应商调用逻辑。

V0.2 范围：
- 默认只绑定 127.0.0.1。
- 使用本地访问令牌认证。
- 首先实现 OpenAI Chat Completions 入口。
- 根据兼容性测试增加 OpenAI Responses、Anthropic Messages。
- 提供模型列表、模型 ID 映射、启停和端口状态。
- 对 Codex、Claude Code 等客户端分别进行真实兼容性验证。

V0.2 不提供公网监听、远程访问、云端转发、多人共享或无认证代理。

### 2.3 版本演进原则

V0.1 不实现 Gateway，但必须先实现可被桌面 UI 调用的统一模型服务接口。V0.2 只能增加 HTTP 入口和协议适配，不应复制一套供应商调用逻辑。

## 3. 总体架构

### V0.1 调用链

React UI → Tauri IPC → Rust Application Services → Catalog / Sync / User Library / Credential Manager / Model Runtime → SQLite、Windows Credential Manager、Provider API。

前端不直接请求模型供应商 API，不读取 API Key，不直接访问 SQLite。网络请求、凭据读取、数据校验和本地文件操作由 Rust 后端执行。

### V0.2 调用链

External Agent → HTTP（127.0.0.1 + 本地 Bearer Token）→ Local API Gateway → Shared Model Runtime → Provider Adapter → Provider API。

桌面 UI 和 Gateway 是两个入口，底层共用同一个模型调用引擎。

### 技术选型

| 层 | 技术 | 约束 |
|---|---|---|
| 桌面容器 | Tauri 2 | 最小化插件和 Capability |
| UI | React + TypeScript | 展示、交互和状态 |
| 构建 | Vite | 前端构建 |
| 后端 | Rust | 应用服务、网络、凭据和数据库 |
| 数据库 | SQLite | 通过 Rust 数据访问层访问 |
| HTTP | Rust HTTP client，优先 reqwest | TLS、超时、重定向和错误分类 |
| 在线目录 | HTTPS + 版本化 JSON | 仅承载公开数据 |
| CI | GitHub Actions | Schema、Rust、前端和 Windows 构建 |

具体 crate 和插件版本在工程初始化阶段通过小型技术验证确定，并锁定依赖版本。

## 4. 模块职责

| 模块 | 职责 |
|---|---|
| Catalog Domain | Provider、Model、AccessOption、分类和能力 |
| Catalog Repository | 本地目录查询和持久化 |
| Catalog Sync | manifest 检查、下载、校验和事务更新 |
| Evidence Domain | 来源、证据、核验状态和时间 |
| User Library | 收藏、备注和个人标签 |
| Credential Manager | 凭据保存、读取、删除和轮换 |
| Provider Registry | 注册 Provider Adapter |
| Protocol Adapter | 请求、响应、流式事件和错误转换 |
| Model Runtime | 根据用户选择调用模型 |
| Desktop IPC | 前端与 Rust 应用服务之间的受控命令 |
| Diagnostics | 安全诊断和脱敏错误 |

Provider Adapter 不保存密钥、不选择默认模型、不操作 UI。前端不依赖具体 Provider 实现。

## 5. 领域数据模型

### 5.1 实体关系

Provider 1:N Model；Model 1:N AccessOption；AccessOption 1:N EvidenceRecord；ProviderConfig N:1 Provider；UserLibrary 关联 Model 或 AccessOption。

Model 与 AccessOption 必须分离：同一模型可以由多个 Provider 提供，也可以同时有 API、网页、本地等多个访问入口。

### 5.2 免费访问分类

| 枚举 | 定义 | 展示 |
|---|---|---|
| free_tier | 提供商明确提供的持续性免费额度 | 持续免费额度，仍展示限制 |
| free_limited | 有严格请求数、速率、日/月额度限制 | 限额免费 |
| trial | 新用户赠送、限时或一次性额度 | 免费试用，不能标为永久免费 |
| local_open_model | 开放权重，可在本地运行 | 本地模型，算力成本由用户承担 |
| free_web_only | 网页端免费，无已确认的免费 API | 网页免费，不可标为免费 API |
| unknown | 证据缺失、过期或冲突 | 待核验，不暗示免费已确认 |

### 5.3 访问方式

access_type 枚举：api、web、local_runtime、desktop_app、third_party_hosted_api。访问方式与免费分类独立。例如同一模型可同时有网页免费入口和试用 API 入口。

### 5.4 状态维度

不得用一个 status 表达所有状态：
- verification_status：verified、provider_stated、unverified、stale、disputed。
- service_status：available、degraded、unavailable、not_checked、unknown。
- eligibility_status：eligible、ineligible、conditional、unknown。
- quota_status：available、near_limit、exhausted、unknown。

用户真实剩余额度只有在获得明确授权且存在可靠数据来源时才能展示。

### 5.5 Provider 字段

provider_id（稳定 ID）、name、official_url、docs_url（可空）、pricing_url（可空）、status（active / deprecated / unknown）、updated_at。

### 5.6 Model 字段

model_id（稳定 ID）、name、provider_id、description（可空）、capabilities、context_window（可空）、input_modalities、output_modalities、lifecycle_status、updated_at。能力字段必须有证据或来源说明，不得仅根据模型名称推测。

### 5.7 AccessOption 字段

access_option_id、model_id、provider_id、access_type、free_type、official_url、api_protocol（可空）、base_url（可空，仅公开且官方确认的 API 地址）、quota（可空）、regions、account_requirement、verification_status、service_status、last_verified_at（可空）、evidence_ids、confidence、updated_at。

api_protocol 枚举：openai_chat、openai_responses、anthropic_messages、custom。regions 空数组表示未知，不代表全球可用。

### 5.8 EvidenceRecord 字段

evidence_id、subject_type、subject_id、source_url、source_type、claim、evidence_status、checked_at、region、notes。

source_type 可包括 official_pricing、official_docs、official_announcement、community、other_public_source。社区信息可以作为发现线索；确认免费政策优先采用官方来源。来源冲突时标记 disputed，不自动采用更乐观的结论。

### 5.9 配额结构

~~~json
{
  "period": "daily",
  "requests": null,
  "tokens": null,
  "rpm": null,
  "tpm": null,
  "reset_timezone": null,
  "notes": "Only values explicitly supported by evidence"
}
~~~

未知值使用 null，不用 0 代表未知。必须记录额度适用对象和重置周期，不能把试用总额度误写成每日额度。

### 5.10 用户私有数据

ProviderConfig：用户配置的 Provider 名称、Base URL、协议和凭据引用。ModelEndpoint：用户实际使用的模型 ID、ProviderConfig ID 和能力覆盖。UserLibrary：收藏、备注和标签。AppSettings：默认模型、目录同步设置和后续 Gateway 设置。

API Key 不进入普通数据库字段，只保存 credential_ref。密钥实际值存放在 Windows Credential Manager 或经安全评审确认的等效 OS 凭据存储中。

## 6. 在线目录和本地同步

### 6.1 目录布局

catalog/manifest.json、providers.json、models.json、access-options.json、evidence.json、changelog.json。

所有公开目录文件必须通过 JSON Schema 校验。目录版本与 Schema 版本分开管理。

### 6.2 Manifest 示例

~~~json
{
  "catalog_version": 1,
  "schema_version": "1.0.0",
  "generated_at": "2026-12-27T00:00:00Z",
  "files": [
    {
      "path": "providers.json",
      "sha256": "<64-character-hex-digest>",
      "size_bytes": 1234
    }
  ]
}
~~~

示例中的摘要和文件大小必须由发布流水线真实生成。

### 6.3 同步流程

1. 启动后优先读取本地最近一次成功同步的目录。
2. 按设置检查在线 manifest。
3. 通过 HTTPS 获取 manifest 和目录文件。
4. 校验 Schema 版本、路径白名单、文件大小、SHA-256 和 JSON Schema。
5. 将新目录写入暂存区，不覆盖当前目录。
6. 全部通过后在 SQLite 事务中切换目录版本。
7. 成功后更新 last_successful_sync。
8. 失败则保留旧目录，显示可理解的错误。
9. 离线时继续使用缓存，并显示缓存版本和最后成功同步时间。

SHA-256 用于完整性校验，不等同于发布者身份认证。V0.1 使用 HTTPS 和受控发布流程；后续应增加 Ed25519 等数字签名验证，并将公钥固定在应用中。

目录解析必须拒绝绝对路径、路径穿越、未知文件名和超限响应体。在线目录是非可信数据，不得作为指令执行。

### 6.4 数据保留

当前目录和上一份成功目录可短期保留用于回滚。用户收藏和备注不因目录更新而删除。资源失效或删除应保留可解释状态，避免静默丢失收藏。同步不得上传 API Key、提示词、收藏或个人备注。

## 7. Rust 服务接口

以下为契约示意，最终类型需结合所选异步运行时和流式库确定。

~~~rust
pub struct ProviderConfig {
    pub id: String,
    pub provider_id: String,
    pub display_name: String,
    pub base_url: String,
    pub protocol: ApiProtocol,
    pub credential_ref: String,
}

pub struct ModelRef {
    pub provider_config_id: String,
    pub model_id: String,
}

pub struct ChatRequest {
    pub model: ModelRef,
    pub messages: Vec<ChatMessage>,
    pub temperature: Option<f32>,
    pub max_output_tokens: Option<u32>,
}

#[async_trait::async_trait]
pub trait ModelProvider: Send + Sync {
    fn provider_id(&self) -> &'static str;
    fn supported_protocols(&self) -> Vec<ApiProtocol>;
    fn capabilities(&self) -> ProviderCapabilities;
    async fn validate_config(&self, config: &ProviderConfig) -> Result<ConnectionStatus, ProviderError>;
    async fn chat(&self, config: &ProviderConfig, request: ChatRequest) -> Result<ChatResponse, ProviderError>;
    async fn stream_chat(&self, config: &ProviderConfig, request: ChatRequest) -> Result<ModelStream, ProviderError>;
}
~~~

ProviderCapabilities 至少声明 streaming、tool_calling、json_mode、image_input、audio_input、audio_output、usage_reporting。能力值使用 supported、unsupported、unknown 或 provider_specific。只有经过契约测试的能力才标记 supported。

### 7.1 首批协议

V0.1 首批实现 OpenAI Chat Completions 兼容协议。允许用户配置 Base URL 和 Model ID。供应商特有字段必须显式处理，不能静默丢弃关键参数。OpenAI Responses 和 Anthropic Messages 不在 V0.1 宣称支持。“OpenAI Compatible”只代表通过明确列出的测试，不代表完整兼容所有能力。

### 7.2 Tauri IPC 命令

| 命令 | 用途 |
|---|---|
| catalog_list | 分页查询本地资源 |
| catalog_get_detail | 查询模型和访问入口详情 |
| catalog_sync_status | 查询同步状态 |
| catalog_sync_now | 用户主动触发同步 |
| library_add / library_remove | 收藏增删 |
| library_update_note | 更新备注 |
| provider_config_list | 列出脱敏配置 |
| provider_config_save | 保存配置元数据和凭据引用 |
| provider_config_delete | 删除配置并清理凭据 |
| provider_test_connection | 用户主动测试连接 |
| model_chat | 发起内部模型调用 |
| model_chat_cancel | 取消指定调用 |
| model_set_active | 设置当前模型 |

命令必须执行参数校验、权限检查、错误归一化和日志脱敏。禁止暴露通用 Shell、任意文件读取、任意 URL 请求或任意 SQL 命令。

### 7.3 流式响应

通过 Tauri Channel 或经评审的事件通道发送 started、delta、usage、completed、failed、cancelled 事件，每个事件携带 request_id。取消操作必须传递到 Rust HTTP 请求。事件不得携带凭据或不必要的原始响应头。

## 8. 前后端职责

React 前端负责资源库、分类、搜索、详情、收藏、备注、Provider 配置表单、连接测试结果、内置对话、流式内容、取消操作和同步状态展示。

前端不负责保存 API Key、直接请求 Provider、直接读写 SQLite、任意文件访问或执行系统命令。

Rust 后端负责领域规则、IPC、SQLite、迁移和事务、目录下载校验、凭据存取、Provider Adapter、HTTP 请求、流式生命周期、超时、取消和错误映射。

状态边界：
- 当前模型、对话和筛选状态可保存在前端。
- 收藏、备注和 Provider 配置元数据保存在 SQLite。
- 凭据值只存在 OS 凭据存储。
- 同步状态以 Rust 后端结果为准。
- UI 不得在后端确认前宣称操作成功。

## 9. 国际化与本地化\n\nV0.1 必须同时支持简体中文（`zh-CN`）和英文（`en`）。首次启动优先识别操作系统语言：中文环境使用简体中文，其他语言环境默认英文；用户手动选择后保存偏好，并在后续启动时优先使用该选择。\n\n- 使用 i18next + react-i18next 管理 UI 文案，翻译资源按语言独立维护。\n- 所有导航、按钮、表单、校验提示、错误信息、空状态、设置和帮助文案必须进入翻译资源，不在组件中硬编码面向用户的文本。\n- Provider 官方名称、模型 ID、协议字段、API 参数和代码标识保持原样；模型介绍、分类说明等目录内容允许提供双语字段。\n- 日期、时间、数字和单位按当前语言环境格式化，避免手工拼接本地化字符串。\n- 语言切换不得重置当前页面状态、用户配置或正在进行的非语言相关操作。\n- CI 校验中英文资源键集合一致且翻译值非空；Windows E2E 覆盖首次语言识别、手动切换、重启后偏好保持和长文本布局。\n\n## 10. 配置和调用流程

### 添加配置

1. 用户选择 Provider 模板或自定义兼容配置。
2. 输入 Base URL、协议、API Key 和 Model ID。
3. 前端通过受控 IPC 传递表单值。
4. Rust 校验 URL、协议和字段。
5. Rust 将 API Key 写入 Windows Credential Manager。
6. SQLite 保存配置元数据和 credential_ref。
7. UI 只显示已配置状态和脱敏信息。

### 连接测试

只能由用户主动触发；只使用对应配置凭据；优先使用供应商支持的轻量验证方式。若测试会产生费用或消耗免费额度，必须提前提示。默认只记录时间、错误类别和耗时，不保存请求和响应正文。

### 内部调用

用户选择模型 → UI 调用 model_chat → Rust 校验配置和参数 → Credential Manager 读取凭据 → Adapter 发起请求 → Rust 返回响应或流式事件 → UI 展示结果。

V0.1 只提供手动选择。不得自动切换到其他 Provider，也不得将 API 失败直接解释为免费额度耗尽。

## 11. 安全与隐私要求

### 凭据保护

- API Key 不得写入公开目录、源码、日志、崩溃报告或普通 SQLite 字段。
- Windows 首选 Windows Credential Manager；实现前验证 API 和生命周期。
- SQLite 只保存 credential_ref。
- 凭据只由 Rust 后端在请求时读取。
- UI 不回显完整密钥；替换密钥要求重新输入。
- 删除配置时同步删除凭据，删除失败必须提示。
- 不默认复制密钥到剪贴板。

### 网络安全

- Provider 请求默认要求 HTTPS。
- 仅用户明确配置的本地模型地址允许 HTTP，并标识为本地连接。
- 设置连接、读取和整体超时。
- 限制响应体和流式缓冲大小。
- 处理重定向时重新验证目标，不向非预期主机转发凭据。
- 自定义 Base URL 需防范 SSRF 和 DNS 重绑定；拒绝非预期私网、链路本地和元数据服务地址。明确授权的 localhost 本地模型为例外。
- 目录同步只访问配置的可信目录源，不执行远端脚本或指令。

### Tauri 权限

使用最小 Capability，只启用实际需要的插件和权限。不向前端开放通用 Shell、任意文件系统或命令执行能力。IPC 对路径、URL、ID 和状态进行校验。不使用未经审查的远程页面作为应用主窗口内容。

### 日志与诊断

允许记录 request_id、provider_id、model_id、时间、耗时、状态码和错误类别。禁止记录 API Key、Authorization Header、Cookie、完整提示词、模型响应和未脱敏请求头。诊断导出必须先脱敏并允许用户预览。

### 资源发现合法性

优先使用官方公开网页、文档、价格页和公告。其他渠道只能作为发现线索。遵守服务条款、访问限制、robots 规则和适用法律。不绕过登录、付费墙、地区限制、验证码或速率限制。不自动创建账号或代替用户获取 API Key。

## 12. 失败处理

| 场景 | 处理 |
|---|---|
| 在线目录不可用 | 使用本地最后成功版本并显示离线状态 |
| Manifest 校验失败 | 丢弃本次更新，保留旧版本 |
| Schema 不兼容 | 拒绝更新并报告版本 |
| Provider 超时 | 归类 timeout，不误报额度耗尽 |
| 401 / 403 | 提示凭据或访问权限问题，不输出密钥 |
| 429 | 展示限流信息，不自动重试放大额度消耗 |
| 5xx | 显示供应商错误，不自动切换模型 |
| 用户取消 | 取消请求并停止后续流事件 |
| 数据库迁移失败 | 回滚或恢复备份，不破坏用户数据 |
| 凭据读取失败 | 阻止调用并提示修复 |

错误对象至少包含 category、retryable、user_message 和 safe_diagnostic。供应商原始错误不得未经处理直接写入日志。

## 13. 测试与质量门禁

### 单元测试
- 免费分类和访问方式枚举。
- Model 与 AccessOption 关系。
- 配额未知值处理。
- 证据过期和冲突。
- Provider 路由映射。
- 请求参数和能力校验。
- 错误分类、日志脱敏。
- URL 和重定向目标验证。

### 集成测试
- SQLite migration。
- 目录导入、更新、回滚和版本切换。
- 事务失败恢复。
- Windows 凭据存取和删除。
- Mock Provider 连接测试。
- OpenAI Chat Completions 请求和响应适配。
- 流式事件顺序、取消和异常中断。
- 超时、429、401、403、5xx 映射。

### Windows E2E
- Windows 10/11 安装和首次启动。
- 无网络启动和离线浏览。
- 同步成功、失败和恢复。
- Provider 配置增删改。
- API Key 不出现在 SQLite、日志和诊断导出。
- 内部对话、流式输出和取消。
- 两组 Provider 配置间手动切换。
- 升级后收藏和配置元数据保留。
- 卸载行为符合用户数据保留说明。

### Mock 与真实服务

CI 默认使用 Mock Provider，不依赖真实 API、不消耗免费额度、不需要真实 Key。真实 Provider 验收由测试人员明确配置测试账号和凭据，并确认潜在费用或额度消耗。测试报告记录 Provider、协议、日期和覆盖能力，不记录密钥。

### 发布门禁

Windows 10/11 可安装、启动和卸载；免费分类准确；可变声明有证据和核验时间；离线缓存可读；更新失败不破坏旧数据；至少一个明确范围的 OpenAI Chat Completions 兼容 Provider 通过 Mock 集成测试和真实环境验收；内部模型调用和手动切换回归通过；API Key 不出现在普通数据库、日志、诊断导出和前端状态；CI 通过。未验证的兼容性不得写入支持列表。

## 14. 建议仓库结构

~~~text
ModelRadar/
  apps/desktop/
    src/                         # React UI
    src-tauri/
      src/
        commands/
        application/
        domain/
        infrastructure/
          database/
          credentials/
          network/
          providers/
      capabilities/
      migrations/
      tauri.conf.json
  crates/
    catalog-schema/
    model-runtime/
    provider-openai-compatible/
  catalog/
    manifest.json
    providers.json
    models.json
    access-options.json
    evidence.json
    changelog.json
  docs/
    technical-design-v0.1.md
  website/
  .github/workflows/
~~~

初期如 workspace 拆分增加维护成本，可先在 src-tauri 内按模块组织。只有 crate 具有独立测试、复用或版本管理价值时再拆分。该结构是目标边界，不要求首个提交创建所有空目录。

## 15. PR 实施拆分

每个 PR 聚焦一个可独立审查的任务，不一次性堆成超大 PR。

| 顺序 | PR 范围 | 交付 | 验收 |
|---|---|---|---|
| PR-01 | Tauri 工程基础 | Windows 可运行桌面壳、React、Rust、CI | 本地启动和 CI 构建成功 |
| PR-02 | Catalog Schema | Provider、Model、AccessOption、Evidence Schema 和校验器 | 合法样例通过，非法样例被拒绝 |
| PR-03 | 本地目录库 | SQLite migration、查询和详情 | 可导入、查询和升级 |
| PR-04 | 资源库 UI | 搜索、分类、详情、证据展示 | 六类分类可筛选 |
| PR-05 | Hybrid 同步 | manifest、下载、摘要校验、事务更新、离线缓存 | 更新失败保留旧版本 |
| PR-06 | 用户资源管理 | 收藏、备注、标签 | 重启后保留，目录更新不丢失 |
| PR-07 | 凭据管理 | Windows Credential Manager、配置元数据 | Key 不进入 SQLite 和日志 |
| PR-08 | 模型服务契约 | Provider Registry、统一请求响应和错误模型 | Mock Adapter 契约测试通过 |
| PR-09 | 首个 Provider Adapter | OpenAI Chat Completions 适配 | 普通和流式调用测试通过 |
| PR-10 | 内部对话与切换 | 对话 UI、取消、手动切换 | Windows E2E 通过 |
| PR-11 | MVP 发布 | 安装包、升级说明和用户文档 | 安装、升级、卸载回归通过 |

V0.2 另行拆分：
- PR-12 Gateway 基础：本地 HTTP 生命周期、127.0.0.1、认证；未授权请求必须被拒绝。
- PR-13 OpenAI Gateway：/v1/models、/v1/chat/completions；外部兼容客户端完成调用。
- PR-14 Responses 协议：请求和事件适配；协议测试通过。
- PR-15 Anthropic 协议：/v1/messages；完成真实客户端验证。
- PR-16 Agent 接入：Codex、Claude Code 等配置指引；按客户端完成兼容性测试。

每个 PR 必须提供范围、设计影响、测试结果、已知限制、脱敏证据和回滚方式。CI 通过不等于功能验收通过，也不代表可以自动合并。

## 16. Custom License 方向

- 个人使用免费。
- 企业商业使用需按正式商业授权条款取得许可。
- 修改、再分发、二次包装、商标使用和衍生产品边界必须在正式许可文本中明确。
- 不以“恶性竞争”等无法客观判定的模糊措辞作为唯一限制条件。
- ModelRadar 软件许可与第三方模型服务条款相互独立。

Custom License 不应宣传为 OSI-approved Open Source License。正式许可文本经法律审查并提交前，不创建虚构或不完整的 LICENSE 文件。

当前 README 若仍有“open-source”或“尚未选择 License”等旧表述，应在许可政策确定后统一修订。个人免费范围、企业主体、商业用途、内部评估、外包、集团关联公司、再分发和 SaaS 集成需要在正式许可中逐项明确。本文是产品和工程授权方向，不构成法律意见。

## 17. V0.1 暂缓事项

大规模自动爬虫和复杂 Agent 自动发现；自动创建提供商账户或获取密钥；使用用户凭据进行未授权探测；网页自动登录；本地模型下载、量化、推理引擎安装和 GPU 管理；云端账户、团队协作和跨设备同步；外部 Agent Gateway；自动模型路由、智能回退和模型排行榜；复杂通知系统和托管后端。

## 18. 完成定义

V0.1 完成必须同时满足：
1. Windows 桌面安装包可供测试人员安装。
2. 资源目录可搜索、筛选、查看证据和离线访问。
3. 目录同步具备校验、原子更新和失败回滚。
4. 用户可以安全保存自己的 API 配置。
5. 至少一个明确范围的 API 协议能在软件内部完成连接测试、对话和手动切换。
6. 关键安全、单元、集成和 Windows E2E 测试通过。
7. 用户文档、功能限制和授权文本状态清晰。
8. 未实现的 V0.2 能力没有被包装成当前已支持功能。

本规范是 V0.1 实施基线。若改变技术栈、数据契约、安全边界或版本范围，必须先提交设计变更说明，并同步更新本文和相关测试。
