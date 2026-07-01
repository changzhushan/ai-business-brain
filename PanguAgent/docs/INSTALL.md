# PanguAgent 安装指南

## 系统要求

### Windows
- 操作系统：Windows 10 或更高版本
- 内存：至少 4GB RAM
- 磁盘空间：至少 2GB 可用空间
- WebView2 Runtime (Windows)

### macOS
- 操作系统：macOS 12 (Monterey) 或更高版本
- 内存：至少 4GB RAM
- 磁盘空间：至少 2GB 可用空间
- Apple Silicon 或 Intel 处理器

### Linux
- 操作系统：Ubuntu 20.04+, Fedora 36+, Debian 11+
- 内存：至少 4GB RAM
- 磁盘空间：至少 2GB 可用空间
- 图形界面（可选，用于 Desktop 模式）

### HarmonyOS
- 操作系统：HarmonyOS 4.0 或更高版本
- 内存：至少 4GB RAM
- 磁盘空间：至少 2GB 可用空间

## 安装方式

### 方式一：一键安装脚本

#### Windows (PowerShell)
```````powershell
# 以管理员身份运行 PowerShell
Set-ExecutionPolicy RemoteSigned -Scope CurrentUser

# 运行安装脚本
irm https://pangu-agent.dev/install.ps1 | iex
`

#### macOS/Linux (Bash)
`ash
# 运行安装脚本
curl -fsSL https://pangu-agent.dev/install.sh | bash
`

### 方式二：预编译安装包

从 [GitHub Releases](https://github.com/pangu-agent/pangu-agent/releases) 下载对应平台的安装包：

#### Windows
- MSI 安装包：pangu-agent-x64.msi
- 可执行文件：pangu-agent-x64.exe

#### macOS
- DMG 安装包（Intel）：pangu-agent-x64.dmg
- DMG 安装包（Apple Silicon）：pangu-agent-arm64.dmg

#### Linux
- AppImage：pangu-agent-x86_64.AppImage
- DEB 包：pangu-agent_x64.deb
- RPM 包：pangu-agent_x86_64.rpm

#### HarmonyOS
- HAP 包：pangu-agent-release.hap

### 方式三：Cargo 安装

`ash
# 安装 Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 安装 PanguAgent
cargo install pangu-agent
`

### 方式四：源码编译

`ash
# 克隆仓库
git clone https://github.com/pangu-agent/pangu-agent.git
cd pangu-agent

# 构建
cargo build --release

# 安装
cargo install --path .
`

## 配置

### 初始化配置

`ash
# 运行初始化命令
pangu init

# 这将创建配置文件 ~/.pangu/config.yaml
`

### 模型配置

编辑 ~/.pangu/config.yaml 配置 AI 模型：

```````yaml
models:
  primary: gpt-4
  fallback: claude-3.5-sonnet
  
providers:
  openai:
    api_key: your-openai-api-key
  anthropic:
    api_key: your-anthropic-api-key
  ollama:
    base_url: http://localhost:11434
`

### 通讯平台配置

配置要连接的聊天平台：

```````yaml
messenger:
  wechat:
    enabled: false
    # 需要扫描二维码登录
  telegram:
    enabled: false
    bot_token: your-telegram-bot-token
  discord:
    enabled: false
    bot_token: your-discord-bot-token
`

## 验证安装

`ash
# 检查版本
pangu --version

# 运行健康检查
pangu health-check

# 测试基本功能
pangu run \"echo hello\"
`

## 常见问题

### 1. 安装失败

确保满足系统要求，并以管理员权限运行安装程序。

### 2. 模型连接失败

检查 API 密钥是否正确配置，网络连接是否正常。

### 3. 通讯平台无法连接

确保已正确配置平台凭证，并授予必要的权限。

### 4. 性能问题

尝试使用更小的模型或增加系统资源分配。

## 卸载

### Windows
`ash
# 通过控制面板卸载
# 或删除安装目录
`

### macOS
`ash
# 删除应用程序
rm -rf /Applications/PanguAgent.app

# 删除配置
rm -rf ~/.pangu
`

### Linux
`ash
# 删除应用程序
sudo rm /usr/local/bin/pangu

# 删除配置
rm -rf ~/.pangu
`

### HarmonyOS
`ash
# 通过设置中的应用管理卸载
`

## 获取帮助

- 查看文档：https://docs.pangu-agent.dev
- 提交 Issue：https://github.com/pangu-agent/pangu-agent/issues
- 联系支持：support@pangu-agent.dev



