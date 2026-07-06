---
name: micro-agent
description: "Test-Driven AI Code Agent — writes tests, then iterates code until all tests pass. TDD workflow for AI-generated code."
origin: GitHub (BuilderIO/micro-agent)
---

# Micro Agent Skill — AI 测试驱动的代码生成

> **来源**：[BuilderIO/micro-agent](https://github.com/BuilderIO/micro-agent)  
> **版本**：v1.0 | **适用系统**：OpenClaw / Claude Code / Hermes Agent  
> **核心思想**：AI 生成代码 → 测试验证 → 迭代修复 → 通过为止

---

## 概述

Micro Agent 是一种**极小、聚焦**的 AI Agent 模式。它不是通用的全栈开发工具，而是专注于一个单一任务：

> **写一个测试 → 生成代码 → 迭代直到测试全部通过**

这让 AI 生成的代码从"看起来对"变成"真正能用"。

### 核心理念

```
传统 AI 编程: 提示词 → 生成代码 → 你可能发现bug → 手动修复 → 再生成
Micro Agent:  提示词 → 生成代码 + 测试 → 自动运行测试 → 不通过则自动修复 → 全部通过 ✅
```

### 适用场景

| 场景 | 推荐度 | 说明 |
|:----|:-----:|------|
| 纯函数/算法实现 | ⭐⭐⭐⭐⭐ | 测试边界清晰，最适合 |
| API 端点开发 | ⭐⭐⭐⭐ | 请求/响应可测 |
| 数据转换/清洗 | ⭐⭐⭐⭐ | 输入输出可验证 |
| UI 组件开发 | ⭐⭐⭐ | 视觉匹配模式（需 Claude） |
| 大型系统集成 | ⭐⭐ | 需配合其他工具使用 |

---

## 安装

```bash
pnpm add -g @builder.io/micro-agent
# 或 npm
npm install -g @builder.io/micro-agent
```

### 配置

```bash
# 使用 Claude（推荐，尤其视觉匹配）
micro-agent config set ANTHROPIC_KEY=<your_key>
micro-agent config set MODEL=claude

# 或使用 OpenAI
micro-agent config set OPENAI_KEY=<your_key>
micro-agent config set MODEL=gpt-4o
```

---

## 工作流

### 基础模式：测试驱动

```
1. 准备文件结构
   some-folder/
   ├── file-to-edit.ts          ← 待编辑的代码
   ├── file-to-edit.test.ts     ← 测试文件（Micro Agent 会写）
   └── file-to-edit.prompt.md   ← 可选：提示指引

2. 运行 Micro Agent
   micro-agent ./file-to-edit.ts -t "npm test"

3. Micro Agent 自动：
   a. 读取 prompt.md（如有）
   b. 生成测试用例
   c. 生成初始代码
   d. 运行 `npm test`
   e. 如果测试失败 → 分析错误 → 修改代码
   f. 重复直到全部通过（默认最多10轮）
```

### 视觉匹配模式（需 Claude）

```bash
# 提供设计稿截图 + 本地运行地址
micro-agent ./app/about/page.tsx --visual localhost:3000/about
# 截图文件: ./app/about/page.png
# 可选提示: ./app/about/page.prompt.md
```

### Figma 集成模式

通过 [Visual Copilot](https://www.builder.io/c/docs/visual-copilot) 连接 Figma，自动提取设计 Token 和组件映射，精确度最高。

---

## 核心参数

| 参数 | 作用 | 默认值 |
|:----|:----|:-----:|
| `-t <command>` | 测试命令 | — |
| `-f <file>` | 测试文件路径 | `<同名>.test.ts` |
| `-p <file>` | 提示文件路径 | `<同名>.prompt.md` |
| `-m <number>` | 最大迭代次数 | 10 |
| `--visual <url>` | 视觉匹配模式 | — |
| `MODEL` | 模型选择 | gpt-4o |
| `OPENAI_KEY` | OpenAI API Key | — |
| `ANTHROPIC_KEY` | Anthropic API Key | — |
| `OPENAI_API_ENDPOINT` | 自定义API端点 | — |

---

## 在 Agent 中集成

### OpenClaw 使用示例

```python
# 在 Agent 中调用 Micro Agent 的 TDD 模式
import subprocess

def tdd_generate_code(prompt: str, target_file: str, test_cmd: str):
    """用 Micro Agent 做测试驱动代码生成"""
    # 1. 写入 prompt 文件
    with open(f"{target_file}.prompt.md", "w") as f:
        f.write(prompt)
    
    # 2. 执行 Micro Agent
    result = subprocess.run(
        ["micro-agent", target_file, "-t", test_cmd],
        capture_output=True, text=True
    )
    
    return {
        "success": result.returncode == 0,
        "output": result.stdout,
        "errors": result.stderr
    }
```

### 在 Agent 中作为子流程调用

```bash
# 在 shell 中直接使用
micro-agent ./path/to/code.py -t "python -m pytest tests/" -m 15
```

---

## 最佳实践

| 实践 | 说明 |
|:----|:-----|
| **写清晰的 prompt** | .prompt.md 越详细，生成质量越高 |
| **小步迭代** | 一次只改一个函数/组件，不要整个文件 |
| **先写测试边界** | 在 prompt 中描述测试条件 |
| **控制在10轮以内** | 超过10轮还没通过说明方向可能有误 |
| **配合类型检查** | TypeScript 项目效果最好（类型就是测试） |
| **视觉+代码结合** | 先用 Claude 视觉匹配，再用测试验证 |

---

## 参考链接

- [GitHub 仓库](https://github.com/BuilderIO/micro-agent)
- [设计哲学博客](https://www.builder.io/blog/micro-agent)
- [npm 包](https://www.npmjs.com/package/@builder.io/micro-agent)
- [Visual Copilot (Figma)](https://www.builder.io/c/docs/visual-copilot)
