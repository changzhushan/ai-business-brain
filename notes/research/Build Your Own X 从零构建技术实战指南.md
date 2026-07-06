---
tags: [#编程学习, #开源项目]
---

# Build Your Own X —— 从零构建一切技术的实战指南

> **来源**: [codecrafters-io/build-your-own-x](https://github.com/codecrafters-io/build-your-own-x)
> **Stars**: 300k+
> **标签**: #编程学习 #开源项目 #底层原理 #技术实践
---
## 核心理念
**"What I cannot create, I do not understand." —— Richard Feynman**
这个项目收集了大量"从零开始构建某项技术"的教程，涵盖3D渲染器、AI模型、区块链、数据库、操作系统、编程语言、Web服务器、游戏引擎等数十个类别。
核心价值：
- **深度理解**：通过亲手实现，真正掌握技术的本质
- **面试准备**：构建过程本身就是最好的学习材料
- **技术选型**：了解底层原理后，能更好地选择和使用现有工具
---
## 分类概览
### 🐳 容器与虚拟化
| 教程 | 语言 | 简介 |
|------|------|------|
| Docker from scratch | C | 500行实现Linux容器 |
| Rubber-Docker | Python | 用Python实现Docker核心功能 |
| Container from 100 lines | Go | 100行Go代码实现容器 |
### 🗄️ 数据库
| 教程 | 语言 | 简介 |
|------|------|------|
| Write your own Database | C++/Go | 从零构建Redis-like数据库 |
| Simple DB | C | 极简数据库实现 |
| KV Store | Ruby | 键值存储系统 |
### 🧠 AI 与机器学习
| 教程 | 语言 | 简介 |
|------|------|------|
| 11-line Neural Network | Python | 11行代码实现神经网络 |
| SlowTorch | Python | 纯Python实现PyTorch |
| ConvNets from scratch | Python | 从零实现卷积神经网络 |
| LLM from scratch | Python | 从零构建大语言模型 |
| Diffusion Models | HuggingFace | 扩散模型实现指南 |
| RAG from scratch | Python | 检索增强生成系统实现 |
### 💻 操作系统
| 教程 | 语言 | 简介 |
|------|------|------|
| OS from 0 to 1 | C | 从零构建操作系统 |
| Writing an OS in Rust | Rust | 用Rust编写操作系统 |
| Linux from scratch | Various | Linux内核构建指南 |
### 🔤 编程语言
| 教程 | 语言 | 简介 |
|------|------|------|
| Build Your Own Lisp | C | 从零实现Lisp解释器 |
| Crafting Interpreters | Java | 经典的双语言解释器教程 |
| mal | Any | 迷你语言实现 |
| Write You a Haskell | Haskell | 从零构建Haskell编译器 |
### 🌐 Web 开发
| 教程 | 语言 | 简介 |
|------|------|------|
| HTTP Server | Python | 从零实现HTTP服务器 |
| Express Clone | Node.js | 实现Express-like框架 |
| RESTful API | Flask | 从零构建REST API |
### 🎮 游戏开发
| 教程 | 语言 | 简介 |
|------|------|------|
| Handmade Hero | C | 从零构建完整游戏 |
| NES Game | C | 实现红白机游戏引擎 |
| Pygame Tutorials | Python | Python游戏开发教程集 |
| Roguelike Tutorial | Various | 地牢冒险游戏实现 |
### 🖥️ 前端框架
| 教程 | 语言 | 简介 |
|------|------|------|
| DIY React | JavaScript | 从零实现React-like框架 |
| Build Redux | JavaScript | 实现状态管理库 |
| Virtual DOM | JavaScript | 虚拟DOM实现指南 |
| Mini AngularJS | JavaScript | 迷你AngularJS实现 |
### 🕹️ 模拟器与虚拟机
| 教程 | 语言 | 简介 |
|------|------|------|
| CHIP-8 | C++/Python | 经典虚拟机实现 |
| Game Boy Emulator | C/Rust | Game Boy模拟器 |
| NES Emulator | Various | 红白机模拟器 |
### 📝 开发工具
| 教程 | 语言 | 简介 |
|------|------|------|
| Git Clone | JavaScript | 从零实现Git核心功能 |
| Kilo Editor | C | 极简文本编辑器 |
| Hecto Editor | Rust | Rust实现的文本编辑器 |
| Regex Engine | Python | 正则表达式引擎实现 |
| Shell Implementation | C/Go/Rust | 命令行Shell实现 |
### 🔍 搜索与信息检索
| 教程 | 语言 | 简介 |
|------|------|------|
| Redis-based Search | Python | 基于Redis的搜索引擎 |
| Vector Space Indexing | Python | 向量空间索引实现 |
| TF-IDF Implementation | Python | TF-IDF算法实现 |
### 📡 网络与协议
| 教程 | 语言 | 简介 |
|------|------|------|
| BitTorrent Client | C#/Go/Python | BT客户端实现 |
| Network Stack | Various | 网络协议栈实现 |
### 🪙 区块链与加密货币
| 教程 | 语言 | 简介 |
|------|------|------|
| Blockchain in Go | Go | 从零构建区块链 |
| Python Blockchain | Python | Python实现区块链 |
| TypeScript Naivecoin | TypeScript | 简易加密货币实现 |
### 🎨 图形学
| 教程 | 语言 | 简介 |
|------|------|------|
| Ray Tracing | C++ | 光线追踪渲染器 |
| TinyRenderer | C++ | 极简3D渲染器 |
| Computer Graphics from Scratch | Various | 计算机图形学教程集 |
### 🤖 机器人
| 教程 | 语言 | 简介 |
|------|------|------|
| Discord Bot | Node.js | Discord机器人实现 |
| Telegram Bot | Python | Telegram机器人实现 |
| Slack Bot | Python | Slack机器人实现 |
| IRC Bot | Haskell | IRC机器人实现 |
### 📱 增强现实
| 教程 | 语言 | 简介 |
|------|------|------|
| Unity AR Tutorials | C# | Unity AR开发教程 |
| AR with OpenCV | Python | Python+OpenCV实现AR |
---
## 学习路径建议
### 初级学习者
1. **从简单工具开始**：文本编辑器(Kilo)、正则表达式引擎
2. **理解基础概念**：HTTP服务器、Shell实现
3. **实践项目**：CLI工具、简单数据库
### 中级学习者
1. **深入理解框架**：DIY React、构建Redux
2. **掌握算法核心**：神经网络、搜索引擎
3. **系统编程**：Git实现、操作系统基础
### 高级学习者
1. **全栈构建**：操作系统、编程语言编译器
2. **分布式系统**：区块链、分布式数据库
3. **图形学**：3D渲染器、光线追踪
---
## 使用建议
1. **选择一个你感兴趣的技术领域**
2. **阅读教程，理解核心概念**
3. **亲手实现，不要复制粘贴**
4. **测试你的实现，确保功能正确**
5. **优化性能，理解 trade-offs**
6. **分享你的实现，获得反馈**
---
## 相关资源
- [Crafting Interpreters](https://craftinginterpreters.com/) - 经典的双语言解释器教程
- [Write Your Own Toy Framework](https://github.com/raysan5/raylib) - 游戏引擎开发
- [Build Your Own Database](https://github.com/dillionmegida/sqlite-from-scratch) - 数据库实现
---
*最后更新：2026-06-25*
