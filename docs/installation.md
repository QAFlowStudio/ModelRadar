# 安装、升级与卸载说明

> 本说明描述当前分支的构建产物。CI 已产出可安装 NSIS 包，但干净 Windows 环境的安装、升级、卸载与重装尚未实机验收；安装包**未签名**。参见 [已知问题](known-issues.md) 与 [Windows 发布验证清单](windows-release-checklist.md)。

## 1. 环境与依赖

- 目标平台：Windows 10/11 x64（实机验证待完成）。
- WebView2 Runtime：Tauri 2 桌面应用依赖 WebView2。当前 `tauri.conf.json` 未显式覆盖 `bundle.windows.webviewInstallMode`，采用 Tauri NSIS 默认的引导安装方式；缺失或安装失败时的提示行为仍需在干净 Windows 环境验证。
- 不需要云端账号、远程业务服务器或常驻后台服务；ModelRadar 是本地单机应用。

## 2. 获取与校验安装包

首选 CI Artifact `modelradar-windows-x64-nsis-installer-unsigned`，包含：

- `ModelRadar_0.1.0_x64-setup.exe`
- `installer.sha256`

校验示例（PowerShell）：

```powershell
Get-FileHash -Algorithm SHA256 .\ModelRadar_0.1.0_x64-setup.exe
Get-Content .\installer.sha256
```

对比两段十六进制值一致后再安装。哈希随每次构建变化，例如 [PR CI 构建 #52319332732](https://github.com/QAFlowStudio/ModelRadar/actions/runs/52319332732) 曾记录 `fadf2c87c946aad546cb673c2baadfaeca70d8abb86d09ddd63d7f59e5fd5328`；**必须以所下载 Artifact 内的 `installer.sha256` 为准**，不得沿用历史哈希。

## 3. 安装

1. 运行 `ModelRadar_0.1.0_x64-setup.exe`。
2. 由于安装包未签名，Windows SmartScreen 可能提示"未知发布者"；此提示不得被描述为已签名或被抑制。
3. 按安装向导完成安装后从开始菜单或桌面快捷方式启动。

标准权限用户、中文用户名/中文路径、含空格路径等场景尚未实机验证，若失败请保留错误文案并反馈。

## 4. 本地数据与凭据位置

| 内容 | 位置 |
| --- | --- |
| 应用数据目录 | Tauri `app_data_dir()`，位于当前 Windows 用户的 AppData 下 |
| SQLite 数据库 | 应用数据目录下的 `modelradar.sqlite`（含公共目录缓存、收藏/备注/标签、Provider 配置元数据、同步状态） |
| Provider API Key | 仅保存在 Windows Credential Manager，目标名前缀 `modelradar/provider/` |
| SQLite 中的凭据字段 | 只有 `credential_ref` 引用，不含明文密钥 |

详见 [Foundation 审查与决策记录 §5](foundation-review.md#5-credential-lifecycle-policy-v1-04)。

## 5. 升级与离线使用

- 目录首次启动时会导入随应用打包的种子目录；后续可通过"同步"页手动触发公共目录同步。
- 同步会校验 Manifest、SHA-256、Schema 和领域规则，通过校验后才在事务中替换公共目录；失败时保留上一个可用版本。
- 断网时仍可读取本地缓存的目录与个人收藏（离线行为待实机验证）。
- 升级时 SQLite migrations 按事务逐个应用，个人数据、Provider 配置与凭据引用不被公共目录刷新覆盖。**覆盖升级与数据库恢复尚未实机验证**。

## 6. 卸载、重装与凭据清理

- 卸载默认**不会静默删除**用户数据或操作系统凭据，与已公开的数据保留策略一致。
- 卸载后，Windows Credential Manager 中以 `modelradar/provider/` 开头的条目仍保留，需要用户主动清理。
- 在应用内删除单个 Provider 配置会同时删除其 SQLite 元数据与匹配的凭据；凭据删除失败时界面会明确报错，不会假报成功。
- 重装且保留应用数据目录时，原有 `credential_ref` 可对应回保留的凭据，无需重新录入密钥。若已手动删除应用数据目录，残留的凭据条目会成为孤儿项。
- 手动清理：打开 Windows **凭据管理器 → Windows 凭据**，删除目标名以 `modelradar/provider/` 开头的普通凭据条目。V1.0 不提供"一键清除所有本地数据与凭据"功能。

## 7. 已知阻断项

以下项目未完成前不得声称可正式发布：代码签名与时间戳、干净 Windows 安装/升级/卸载/重装验证、WebView2 缺失提示验证、真实 Windows 凭据存储验证、真实 Provider 联调、MSI 格式评估。请见 [路线图](roadmap.md) 与 [已知问题](known-issues.md)。
