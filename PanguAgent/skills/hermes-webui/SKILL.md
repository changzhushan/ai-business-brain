---
name: hermes-webui
description: "Hermes Agent 的 Web UI 界面技能 — 提供启动/停止/状态检查 Hermes Web UI 服务、配置端口、管理会话的功能。基于 React/Vue + FastAPI 技术方案。当用户需要图形化界面操作 Hermes Agent 时触发。"
version: "1.0.0"
author: "Nous Research"
license: "MIT-0"
keywords:
  - "webui"
  - "web-ui"
  - "dashboard"
  - "frontend"
  - "FastAPI"
tags:
  - "web"
  - "ui"
  - "hermes"
  - "infrastructure"
metadata:
  openclaw:
    emoji: "🌐"
    requires:
      bins: ["python3", "node"]
    install:
      - kind: "pip"
        pkg: "fastapi uvicorn"
      - kind: "npm"
        pkg: "react vue vite"
    capabilities:
      - "web-server"
      - "session-management"
      - "port-configuration"
    categories: ["infrastructure", "tools"]
    platforms: ["linux", "darwin", "windows"]
  hermes:
    triggers:
      - "webui"
      - "web ui"
      - "启动界面"
      - "dashboard"
      - "图形化"
    toolsets:
      - "delegate"
      - "file"
      - "terminal"
  claude-code:
    triggers:
      - "webui"
      - "web-ui"
      - "/webui"
      - "start dashboard"
      - "hermes ui"
---

# 🌐 Hermes Web UI

Hermes Agent 的 Web UI 界面技能，提供基于 React/Vue + FastAPI 的图形化操作界面。通过本技能可快速启动、配置和管理 Hermes Web UI 服务。

## 🤖 三Agent兼容

| Agent | 使用方式 | 触发词 |
|:-----:|:--------|:-------|
| 🔵 **Hermes** | `skill_view('hermes-webui')` | webui / 启动界面 / 图形化 |
| 🦞 **OpenClaw** | `clawhub install hermes-webui` | web ui / dashboard |
| 🧠 **Claude Code** | 自动发现 SKILL.md | /webui |

## 📋 功能概述

| 功能 | 说明 |
|:----|:-----|
| 🚀 服务启动 | 一键启动 Hermes Web UI 服务，支持自定义端口和主机 |
| ⏹️ 服务停止 | 安全停止运行的 Web UI 服务，保留会话状态 |
| 🔍 状态检查 | 检查服务运行状态、端口占用、进程健康度 |
| ⚙️ 配置管理 | 修改端口、主题、默认 Agent 等配置项 |
| 💬 会话管理 | 查看、切换、删除 Agent 对话会话 |
| 📊 监控面板 | 实时查看 API 调用量、token 消耗、响应时间 |

## 🏗️ 技术方案

### 前端 (React / Vue 均可)

```
hermes-webui-frontend/
├── src/
│   ├── components/       # 可复用 UI 组件
│   ├── pages/            # 页面：Dashboard, Chat, Config, Logs
│   ├── hooks/            # 自定义 Hooks (useSSE, useSession)
│   ├── stores/           # 状态管理 (Zustand / Pinia)
│   ├── services/         # API 调用封装
│   └── App.tsx
├── package.json
└── vite.config.ts
```

### 后端 (FastAPI)

```
hermes-webui-backend/
├── main.py               # FastAPI 入口 + CORS
├── routers/
│   ├── sessions.py       # 会话 CRUD
│   ├── config.py         # 配置读写
│   ├── monitor.py        # 监控端点
│   └── chat.py           # SSE 流式对话
├── services/
│   ├── agent_bridge.py   # Hermes Agent 连接桥
│   └── session_store.py  # 会话持久化
└── requirements.txt
```

### 架构要点

```
┌──────────────┐     SSE/WebSocket     ┌──────────────┐
│   React/Vue  │ ◄──────────────────►  │   FastAPI    │
│   Frontend   │                       │   Backend    │
│   :5173      │     REST API         │   :8000      │
└──────────────┘                       └──────┬───────┘
                                              │
                                              ▼
                                     ┌──────────────┐
                                     │  Hermes Agent │
                                     │  Python SDK   │
                                     └──────────────┘
```

## 🚀 快速开始

### 1. 安装依赖

```bash
# 后端
pip install fastapi uvicorn websockets sse-starlette

# 前端 (二选一)
# React
npm create vite@latest hermes-webui -- --template react-ts
# Vue
npm create vite@latest hermes-webui -- --template vue-ts
```

### 2. 启动服务

```bash
# 基本启动 (默认端口 8000)
hermes-webui start

# 指定端口
hermes-webui start --port 8080

# 指定主机和端口
hermes-webui start --host 0.0.0.0 --port 3000 --backend-only

# 开发模式 (热重载)
hermes-webui start --dev
```

### 3. 停止服务

```bash
# 安全停止 (保存所有会话)
hermes-webui stop

# 强制停止
hermes-webui stop --force
```

### 4. 状态检查

```bash
# 查看服务状态
hermes-webui status

# 查看详细状态 (进程 PID, 端口, 内存占用)
hermes-webui status --verbose

# 仅检查端口可用性
hermes-webui status --check-port 8000
```

## ⚙️ 配置管理

```bash
# 查看当前配置
hermes-webui config show

# 修改默认端口
hermes-webui config set port 8080

# 切换主题 (light/dark/auto)
hermes-webui config set theme dark

# 设置最大会话数
hermes-webui config set max_sessions 50

# 配置持久化
hermes-webui config save ~/.hermes/webui-config.yaml
```

## 💬 会话管理

```bash
# 列出所有会话
hermes-webui sessions list

# 查看特定会话
hermes-webui sessions show <session-id>

# 删除会话
hermes-webui sessions delete <session-id>

# 清空所有会话
hermes-webui sessions clear

# 导出会话为 Markdown
hermes-webui sessions export <session-id> --format md
```

## 📝 使用示例

### 示例 1: 快速启动开发环境

```bash
# 一键启动前后端
hermes-webui start --dev --host localhost --port 8000

# 输出示例:
# ✅ Hermes Web UI 启动成功!
#   前端: http://localhost:5173
#   后端: http://localhost:8000
#   API 文档: http://localhost:8000/docs
#   会话存储: ~/.hermes/webui/sessions/
```

### 示例 2: 生产部署

```bash
# 仅启动后端 (配合 Nginx 反向代理)
hermes-webui start \
  --host 0.0.0.0 \
  --port 8000 \
  --backend-only \
  --workers 4 \
  --log-level info

# 检查是否就绪
hermes-webui status --verbose
```

### 示例 3: 故障排查

```bash
# 端口被占用 → 自动分配备用端口
hermes-webui start --port 8000 --auto-fallback

# 查看日志
hermes-webui logs --tail 50

# 重启服务
hermes-webui restart
```

## 🔌 REST API 端点

| 方法 | 端点 | 说明 |
|:----|:-----|:-----|
| GET | `/api/health` | 健康检查 |
| GET | `/api/sessions` | 会话列表 |
| POST | `/api/sessions` | 创建会话 |
| GET | `/api/sessions/{id}` | 会话详情 |
| DELETE | `/api/sessions/{id}` | 删除会话 |
| POST | `/api/chat/{id}` | 发送消息 (SSE) |
| GET | `/api/config` | 获取配置 |
| PUT | `/api/config` | 更新配置 |
| GET | `/api/monitor/stats` | 监控统计 |

## ⚠️ 注意事项

1. **端口冲突**：启动前自动检测端口占用，默认使用 8000 (后端) / 5173 (前端)
2. **会话持久化**：会话数据存储在 `~/.hermes/webui/sessions/`，停止服务不会丢失
3. **生产部署**：建议使用 `--workers 4` 和反向代理 (Nginx/Caddy)
4. **CORS 配置**：开发模式允许所有来源，生产模式需配置白名单
5. **安全注意**：`--host 0.0.0.0` 会暴露服务到网络，生产环境需加认证
6. **日志轮转**：日志文件在 `~/.hermes/webui/logs/`，自动按天轮转
7. **内存管理**：每个会话约占用 10-50MB，建议设置 `max_sessions`
