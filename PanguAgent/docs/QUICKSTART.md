# PanguAgent 快速入门指南

> 5分钟上手盘古Agent

---

## 第1步：安装 (1分钟)

`ash
# 选择您的平台

# Windows
irm https://pangu-agent.dev/install.ps1 | iex

# macOS
curl -fsSL https://pangu-agent.dev/install.sh | bash

# Linux
curl -fsSL https://pangu-agent.dev/install.sh | bash

# 或通过 Cargo
cargo install pangu-agent
`

## 第2步：初始化 (1分钟)

`ash
# 运行初始化向导
pangu init

# 按提示完成：
# 1. 选择默认模型（推荐 GPT-4）
# 2. 输入 API 密钥
# 3. 选择语言（中文/English）
`

## 第3步：首次对话 (1分钟)

`ash
# 启动 CLI
pangu

# 输入您的第一个请求
> 你好，帮我写一个 Python 函数，计算斐波那契数列

# Agent 会回复代码，您可以：
> 把这个函数保存到 fibonacci.py
`

## 第4步：探索功能 (2分钟)

### 执行代码任务

`ash
# 创建 Web 应用
pangu run \"创建一个 Flask 待办事项应用\"

# 分析数据
pangu run \"分析 data.csv 并生成可视化图表\"

# 搜索信息
pangu run \"搜索最新的 Rust 异步编程教程\"
`

### 绑定通讯平台

`ash
# 绑定微信（扫码登录）
pangu messenger bind wechat --qr

# 绑定 Telegram
pangu messenger bind telegram --bot-token YOUR_BOT_TOKEN
`

### 安装插件

`ash
# 浏览插件市场
pangu plugin browse

# 安装实用工具
pangu plugin install code-review
pangu plugin install image-generator
`

## 接下来

- 📖 完整文档：[USAGE_GUIDE.md](USAGE_GUIDE.md)
- 🏗️ 架构设计：[ARCHITECTURE.md](ARCHITECTURE.md)
- 💻 开发指南：[DEVELOPER_GUIDE.md](DEVELOPER_GUIDE.md)
- ❓ 常见问题：见 USAGE_GUIDE.md 故障排除章节

## 获取帮助

- GitHub Issues：https://github.com/pangu-agent/pangu-agent/issues
- Discord：https://discord.gg/pangu-agent
- 邮箱：support@pangu-agent.dev

---

**恭喜！您已经完成了 PanguAgent 的快速入门！**
**现在可以自由探索 Agent 的强大功能了。**


