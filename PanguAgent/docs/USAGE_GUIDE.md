# PanguAgent 使用说明文档

## 目录

- [快速入门](#快速入门)
- [CLI 使用说明](#cli-使用说明)
- [Desktop 使用说明](#desktop-使用说明)
- [模型配置](#模型配置)
- [通讯平台配置](#通讯平台配置)
- [工具使用](#工具使用)
- [记忆系统](#记忆系统)
- [插件系统](#插件系统)
- [多Agent协作](#多agent协作)
- [API 使用](#api-使用)
- [高级功能](#高级功能)
- [故障排除](#故障排除)
- [常见问题](#常见问题)

---

## 快速入门

### 1. 安装 PanguAgent

`ash
# Windows (PowerShell)
irm https://pangu-agent.dev/install.ps1 | iex

# macOS/Linux
curl -fsSL https://pangu-agent.dev/install.sh | bash

# 或通过 Cargo
cargo install pangu-agent
`

### 2. 初始化配置

`ash
# 运行初始化向导
pangu init

# 这将引导您完成：
# - 选择默认 AI 模型
# - 配置 API 密钥
# - 设置记忆存储路径
# - 选择语言偏好
`

### 3. 开始使用

`ash
# 启动 CLI 模式
pangu

# 或直接执行任务
pangu run \"帮我写一个 Python 爬虫脚本\"

# 启动 Desktop 模式
pangu desktop
`

---

## CLI 使用说明

### 基本命令

`ash
# 查看帮助
pangu --help

# 查看版本
pangu --version

# 健康检查
pangu health-check

# 初始化配置
pangu init
`

### 任务执行

`ash
# 执行简单任务
pangu run \"列出当前目录的文件\"

# 执行代码任务
pangu run \"创建一个 Flask Web 应用\"

# 执行数据分析
pangu run \"分析这份 CSV 数据并生成图表\"

# 执行网络搜索
pangu run \"搜索最新的 AI 新闻\"

# 多轮对话
pangu chat
> 你好，帮我写一段代码
> 优化这段代码的性能
> 添加错误处理
`

### 模型管理

`ash
# 查看支持的模型
pangu model list

# 设置默认模型
pangu model set gpt-4

# 切换模型提供商
pangu model provider openai
pangu model provider anthropic
pangu model provider ollama

# 查看模型信息
pangu model info gpt-4

# 测试模型连接
pangu model test gpt-4
`

### 记忆管理

`ash
# 查看记忆
pangu memory list

# 搜索记忆
pangu memory search \"之前的代码任务\"

# 清除记忆
pangu memory clear --type short-term
pangu memory clear --all

# 导出记忆
pangu memory export --format json
pangu memory export --format markdown
`

### 插件管理

`ash
# 浏览插件市场
pangu plugin browse

# 安装插件
pangu plugin install file-manager
pangu plugin install code-executor
pangu plugin install web-search

# 列出已安装插件
pangu plugin list

# 更新插件
pangu plugin update
pangu plugin update file-manager

# 卸载插件
pangu plugin uninstall web-search

# 开发插件
pangu plugin create my-plugin
`

### 通讯平台管理

`ash
# 绑定微信
pangu messenger bind wechat --qr

# 绑定钉钉
pangu messenger bind dingtalk --app-key xxx --app-secret xxx

# 绑定 Telegram
pangu messenger bind telegram --bot-token xxx

# 绑定 Discord
pangu messenger bind discord --bot-token xxx

# 查看已绑定平台
pangu messenger list

# 解绑平台
pangu messenger unbind wechat
`

---

## Desktop 使用说明

### 界面介绍

Desktop 界面包含以下主要区域：

1. **侧边栏导航**
   - 聊天：与 Agent 对话
   - 工具：管理和执行工具
   - 记忆：查看和管理记忆
   - 设置：配置系统和模型

2. **主内容区**
   - 显示对话历史
   - 展示工具执行结果
   - 显示任务进度

3. **状态栏**
   - 模型状态
   - 网络连接
   - 资源使用

### 聊天功能

1. **发送消息**
   - 在输入框中输入消息
   - 按 Enter 发送
   - 按 Shift+Enter 换行

2. **消息类型**
   - 文本消息：直接输入
   - 文件上传：拖拽文件或点击上传按钮
   - 代码块：使用 ` 标记

3. **快捷命令**
   - /model - 切换模型
   - /memory - 查看记忆
   - /tools - 查看可用工具
   - /clear - 清除对话

### 工具使用

1. **浏览工具**
   - 点击侧边栏「工具」
   - 浏览可用工具列表
   - 点击工具查看详情

2. **执行工具**
   - 选择工具
   - 填写参数
   - 点击「执行」

3. **常用工具**
   - 文件管理：读写文件
   - 代码执行：运行代码
   - 网络搜索：搜索互联网
   - 数据分析：处理数据
   - 图片生成：创建图片

### 记忆管理

1. **查看记忆**
   - 点击侧边栏「记忆」
   - 选择记忆类型：
     - 短期记忆：当前会话
     - 长期记忆：历史任务
     - 经验记忆：最佳实践

2. **搜索记忆**
   - 使用搜索框输入关键词
   - 支持语义搜索

3. **管理记忆**
   - 手动添加重要信息
   - 删除不再需要的记忆
   - 导出记忆数据

### 设置

1. **模型设置**
   - 选择默认模型
   - 配置 API 密钥
   - 设置温度参数
   - 配置最大令牌数

2. **通讯设置**
   - 绑定聊天平台
   - 配置消息转发
   - 设置通知偏好

3. **外观设置**
   - 切换主题（暗色/亮色）
   - 调整字体大小
   - 设置语言

---

## 模型配置

### 支持的模型

#### 国际模型

| 提供商 | 模型 | 用途 |
|--------|------|------|
| OpenAI | GPT-4o | 通用任务 |
| OpenAI | GPT-4 Turbo | 复杂推理 |
| OpenAI | GPT-3.5 Turbo | 快速响应 |
| Anthropic | Claude 3.5 Sonnet | 代码生成 |
| Anthropic | Claude 3 Opus | 复杂任务 |
| Google | Gemini Pro | 多模态 |
| Google | Gemini Ultra | 高端任务 |
| Mistral | Mistral Large | 欧洲市场 |
| Cohere | Command R+ | 企业应用 |

#### 国内模型

| 提供商 | 模型 | 用途 |
|--------|------|------|
| 阿里云 | 通义千问 Plus | 通用任务 |
| 阿里云 | 通义千问 Max | 复杂任务 |
| 百度 | 文心一言 4.0 | 中文理解 |
| 智谱AI | ChatGLM3 | 代码生成 |
| Moonshot | Kimi | 长上下文 |
| DeepSeek | DeepSeek Chat | 编程任务 |
| 零一万物 | Yi Large | 多语言 |
| 阶跃星辰 | Step 2 | 中文理解 |

#### 本地模型

| 工具 | 模型 | 特点 |
|------|------|------|
| Ollama | Llama 3 | 开源通用 |
| Ollama | Mistral | 高效推理 |
| Ollama | CodeLlama | 代码生成 |
| vLLM | 自定义 | 高吞吐 |
| TGI | 自定义 | 生产部署 |

### 配置模型

#### CLI 配置

`ash
# 设置 OpenAI
pangu model set openai:gpt-4 --api-key xxx

# 设置 Anthropic
pangu model set anthropic:claude-3.5-sonnet --api-key xxx

# 设置本地 Ollama
pangu model set ollama:llama3

# 设置阿里云通义千问
pangu model set qwen:plus --api-key xxx

# 设置百度文心一言
pangu model set ernie:4.0 --api-key xxx --secret-key xxx
`

#### 配置文件

编辑 ~/.pangu/config.yaml：

```yaml
models:
  primary: gpt-4
  fallback: claude-3.5-sonnet
  local: llama3
  
  providers:
    openai:
      api_key: your-openai-key
      base_url: https://api.openai.com/v1
      
    anthropic:
      api_key: your-anthropic-key
      
    ollama:
      base_url: http://localhost:11434
      
    qwen:
      api_key: your-qwen-key
      
    ernie:
      api_key: your-ernie-key
      secret_key: your-secret-key
`

### 模型路由

PanguAgent 支持智能模型路由：

```yaml
# 自动选择最合适的模型
routing:
  simple_tasks: gpt-3.5-turbo      # 简单任务用小模型
  complex_tasks: gpt-4-turbo       # 复杂任务用大模型
  code_tasks: claude-3.5-sonnet    # 代码任务用 Claude
  chinese_tasks: qwen-plus         # 中文任务用通义千问
  
  fallback:
    - ollama:llama3                # 第一备用
    - gpt-3.5-turbo                # 第二备用
`

---

## 通讯平台配置

### 微信配置

`ash
# 绑定个人微信
pangu messenger bind wechat --qr

# 扫描二维码登录
# 绑定成功后，微信消息将转发到 PanguAgent
`

配置文件：
```yaml
messenger:
  wechat:
    enabled: true
    mode: personal  # personal | work | official
    qr_refresh: 300  # 二维码刷新间隔(秒)
`

### 钉钉配置

`ash
# 绑定钉钉机器人
pangu messenger bind dingtalk \
  --app-key your-app-key \
  --app-secret your-app-secret
`

配置文件：
```yaml
messenger:
  dingtalk:
    enabled: true
    app_key: your-app-key
    app_secret: your-app-secret
    webhook_url: https://oapi.dingtalk.com/robot/send
`

### 飞书配置

`ash
# 绑定飞书机器人
pangu messenger bind feishu \
  --app-id your-app-id \
  --app-secret your-app-secret
`

### Telegram 配置

`ash
# 创建 Telegram Bot
# 1. 在 Telegram 中搜索 @BotFather
# 2. 发送 /newbot 创建机器人
# 3. 获取 Bot Token

# 绑定到 PanguAgent
pangu messenger bind telegram --bot-token your-bot-token
`

### Discord 配置

`ash
# 创建 Discord Bot
# 1. 前往 Discord Developer Portal
# 2. 创建新应用和 Bot
# 3. 获取 Bot Token

# 绑定到 PanguAgent
pangu messenger bind discord --bot-token your-bot-token
`

### 其他平台

`ash
# WhatsApp (需要 Business API)
pangu messenger bind whatsapp --business-id xxx --token xxx

# Slack
pangu messenger bind slack --bot-token xxx --app-token xxx

# Microsoft Teams
pangu messenger bind teams --client-id xxx --client-secret xxx --tenant-id xxx

# Signal
pangu messenger bind signal --phone-number xxx --registration-key xxx

# Line
pangu messenger bind line --channel-id xxx --channel-secret xxx --channel-token xxx
`

---

## 工具使用

### 内置工具

#### 文件管理

`ash
# 读取文件
pangu tool file-read --path ./config.yaml

# 写入文件
pangu tool file-write --path ./output.txt --content \"Hello World\"

# 列出目录
pangu tool file-list --path ./src

# 搜索文件
pangu tool file-search --pattern \"*.rs\" --path ./src
`

#### 代码执行

`ash
# 执行 Python 代码
pangu tool code-exec --lang python --code \"print('Hello')\"

# 执行 JavaScript 代码
pangu tool code-exec --lang javascript --code \"console.log('Hello')\"

# 执行 Rust 代码
pangu tool code-exec --lang rust --code \"fn main() { println!(\\\"Hello\\\"); }\"

# 执行 Shell 命令
pangu tool code-exec --lang bash --code \"ls -la\"
`

#### 网络搜索

`ash
# 搜索信息
pangu tool web-search --query \"最新的 AI 技术\"

# 搜索代码
pangu tool web-search --query \"Rust async 教程\" --engine github

# 搜索新闻
pangu tool web-search --query \"AI 新闻\" --category news
`

#### 数据分析

`ash
# 分析 CSV 文件
pangu tool data-analyze --file data.csv

# 生成图表
pangu tool data-plot --file data.csv --type bar --output chart.png

# 统计信息
pangu tool data-stats --file data.csv
`

### 插件工具

`ash
# 安装工具插件
pangu plugin install code-review
pangu plugin install image-generation
pangu plugin install database-query

# 使用工具插件
pangu tool code-review --file src/main.rs
pangu tool generate-image --prompt \"一只猫\" --size 512x512
pangu tool db-query --db mysql --query \"SELECT * FROM users\"
`

---

## 记忆系统

### 记忆类型

#### 短期记忆 (L1)

- 存储当前会话的上下文
- 自动管理，会话结束后清除
- 容量：约 100 条消息

`ash
# 查看短期记忆
pangu memory list --type short-term

# 查看上下文窗口使用情况
pangu memory usage
`

#### 长期记忆 (L2)

- 存储历史任务结果
- 使用向量数据库进行语义搜索
- 持久化存储

`ash
# 保存重要信息
pangu memory save --key \"project-setup\" --value \"使用 Rust + Tauri\"

# 搜索记忆
pangu memory search \"项目配置\"

# 查看记忆统计
pangu memory stats
`

#### 经验记忆 (L3)

- 存储最佳实践和模板
- 手动维护的知识库
- 可用于新项目

`ash
# 保存经验
pangu experience save --title \"Flask 最佳实践\" --content \"...\"

# 浏览经验
pangu experience list

# 使用经验
pangu experience use \"Flask 最佳实践\"
`

### 记忆配置

```yaml
# ~/.pangu/memory.yaml
memory:
  short_term:
    max_messages: 100
    auto_clear: true
    
  long_term:
    storage: sqlite
    path: ~/.pangu/memory.db
    vector_db: chroma
    embedding_model: bge-m3
    
  experience:
    path: ~/.pangu/experience
    format: markdown
`

---

## 插件系统

### 插件市场

`ash
# 浏览插件
pangu plugin browse

# 搜索插件
pangu plugin search \"code\"
pangu plugin search \"database\"

# 分类浏览
pangu plugin category tools
pangu plugin category skills
pangu plugin category integrations
`

### 安装插件

`ash
# 从市场安装
pangu plugin install file-manager
pangu plugin install code-executor
pangu plugin install web-browser
pangu plugin install image-generator

# 从本地安装
pangu plugin install --path ./my-plugin

# 从 GitHub 安装
pangu plugin install --github user/plugin-repo
`

### 开发插件

`ash
# 创建插件模板
pangu plugin create my-plugin --type tool
pangu plugin create my-plugin --type skill

# 插件目录结构
my-plugin/
├── Cargo.toml
├── src/
│   └── lib.rs
├── manifest.json
└── README.md
`

插件代码示例：

`
ust
use pangu_core::tools::{Tool, ToolContext};
use serde_json::Value;

pub struct MyTool {
    name: String,
    description: String,
}

impl Tool for MyTool {
    fn name(&self) -> &str {
        &self.name
    }
    
    fn description(&self) -> &str {
        &self.description
    }
    
    fn execute(&self, input: Value, ctx: &ToolContext) -> Result<Value> {
        // 实现工具逻辑
        Ok(json!({\"result\": \"success\"}))
    }
}
`

---

## 多Agent协作

### 创建 Agent 团队

`ash
# 创建协调者 Agent
pangu agent create orchestrator --role coordinator

# 创建规划者 Agent
pangu agent create planner --role planner

# 创建执行者 Agent
pangu agent create coder --role coder

# 创建审查者 Agent
pangu agent create reviewer --role reviewer
`

### 协作任务

`ash
# 启动多Agent协作
pangu collaborate --team software-team

# 团队组成：
# - 产品经理：定义需求
# - 架构师：设计架构
# - 开发者：编写代码
# - 测试工程师：编写测试
# - 审查者：代码审查

# 执行协作任务
> 开发一个用户管理系统
`

### Agent 通信

```yaml
# 配置 Agent 通信协议
communication:
  protocol: message_queue
  queue: redis
  topics:
    - task.assign
    - task.complete
    - task.fail
    - review.request
    - review.complete
`

---

## API 使用

### REST API

`ash
# 启动 API 服务
pangu api serve --port 8080

# API 端点
GET  /health          # 健康检查
POST /chat            # 发送消息
POST /tasks           # 创建任务
GET  /tasks/:id       # 获取任务状态
POST /models          # 切换模型
GET  /memory          # 获取记忆
`

### 使用 curl

`ash
# 发送聊天消息
curl -X POST http://localhost:8080/chat \
  -H \"Content-Type: application/json\" \
  -d '{\"message\": \"你好\", \"model\": \"gpt-4\"}'

# 创建任务
curl -X POST http://localhost:8080/tasks \
  -H \"Content-Type: application/json\" \
  -d '{\"description\": \"分析这份数据\", \"type\": \"analysis\"}'
`

### TypeScript SDK

`ash
npm install @pangu-agent/sdk
`

`	ypescript
import { Agent, ModelProvider } from '@pangu-agent/sdk';

// 创建 Agent
const agent = new Agent({
  model: ModelProvider.GPT4,
  apiKey: 'your-api-key'
});

// 发送消息
const response = await agent.chat('你好，帮我写一段代码');
console.log(response.content);

// 执行任务
const result = await agent.run('分析这份销售数据');
console.log(result);

// 多轮对话
await agent.setContext({
  memory: true,
  tools: ['file-manager', 'code-executor']
});
`

### Python SDK

`ash
pip install pangu-agent
`

```python
from pangu import Agent, ModelProvider

# 创建 Agent
agent = Agent(
    model=ModelProvider.GPT4,
    api_key='your-api-key'
)

# 发送消息
response = agent.chat('你好，帮我写一段代码')
print(response.content)

# 执行任务
result = agent.run('分析这份销售数据')
print(result)
`

---

## 高级功能

### 工作流编排

`ash
# 创建工作流
pangu workflow create deploy

# 编辑工作流
pangu workflow edit deploy

# 执行工作流
pangu workflow run deploy

# 工作流示例 (YAML)
\"\"\"
name: deploy
steps:
  - name: test
    tool: code-executor
    command: pytest
  
  - name: build
    tool: code-executor
    command: cargo build --release
  
  - name: deploy
    tool: ssh
    host: production
    command: ./deploy.sh
\"\"\"
`

### 定时任务

`ash
# 设置定时任务
pangu schedule create --name \"daily-report\" \
  --cron \"0 9 * * *\" \
  --task \"生成每日分析报告\"

# 查看定时任务
pangu schedule list

# 暂停/恢复任务
pangu schedule pause daily-report
pangu schedule resume daily-report
`

### 批量处理

`ash
# 批量执行任务
pangu batch run --file tasks.yaml

# tasks.yaml 示例
\"\"\"
tasks:
  - name: analyze-sales
    prompt: \"分析1月销售数据\"
    file: data/jan.csv
    
  - name: analyze-profit
    prompt: \"分析利润情况\"
    file: data/profit.csv
\"\"\"
`

---

## 故障排除

### 常见问题

#### 1. 模型连接失败

`ash
# 测试模型连接
pangu model test gpt-4

# 检查 API 密钥
pangu config get models.openai.api_key

# 查看日志
pangu logs --level debug
`

#### 2. 通讯平台无法连接

`ash
# 检查平台状态
pangu messenger status wechat

# 重新绑定
pangu messenger unbind wechat
pangu messenger bind wechat --qr

# 查看详细日志
pangu logs --filter messenger
`

#### 3. 内存占用过高

`ash
# 清除记忆
pangu memory clear --type short-term

# 查看内存使用
pangu memory usage

# 重启服务
pangu restart
`

#### 4. 插件加载失败

`ash
# 检查插件状态
pangu plugin status

# 重新安装插件
pangu plugin uninstall file-manager
pangu plugin install file-manager

# 查看插件日志
pangu logs --filter plugin
`

### 日志查看

`ash
# 查看所有日志
pangu logs

# 查看最近 100 行
pangu logs --tail 100

# 实时跟踪日志
pangu logs --follow

# 过滤特定级别的日志
pangu logs --level error

# 导出日志
pangu logs --export logs.json
`

### 配置重置

`ash
# 备份当前配置
pangu config backup

# 重置配置
pangu config reset

# 恢复配置
pangu config restore --file backup.yaml
`

---

## 常见问题

### Q: 如何切换语言？

A: 使用以下命令：
`ash
pangu config set language zh-CN
pangu config set language en-US
`

### Q: 如何备份数据？

A: 
`ash
# 备份所有数据
pangu backup create --output backup.tar.gz

# 恢复数据
pangu backup restore --input backup.tar.gz
`

### Q: 如何卸载 PanguAgent？

A:
`ash
# 卸载 CLI
cargo uninstall pangu-agent

# 删除配置和数据
rm -rf ~/.pangu

# Desktop 版
# macOS: 拖拽到废纸篓
# Windows: 控制面板卸载
# Linux: sudo apt remove pangu-agent
`

### Q: 如何贡献代码？

A: 查看 [CONTRIBUTING.md](CONTRIBUTING.md)

### Q: 如何获取技术支持？

A:
- 社区支持：https://github.com/pangu-agent/pangu-agent/issues
- 邮件支持：support@pangu-agent.dev
- Discord：https://discord.gg/pangu-agent

---

*本文档持续更新，最新版本请访问：https://docs.pangu-agent.dev*



