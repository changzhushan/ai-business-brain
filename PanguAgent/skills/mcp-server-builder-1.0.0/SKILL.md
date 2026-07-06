---
name: mcp-server-builder
description: "Build and deploy MCP servers using fastmcp pattern — the fast, Pythonic way to create Model Context Protocol servers and tools"
origin: hermes-sync
tags: [mcp, server, python, tool-building]
---

# MCP Server Builder

Build and deploy MCP (Model Context Protocol) servers using the [fastmcp](https://github.com/PrefectHQ/fastmcp) pattern (24k⭐).

## 核心模式

```python
from fastmcp import FastMCP

# 创建一个 MCP 服务器
mcp = FastMCP("My Tool Server")

# 定义一个工具（自动生成 JSON Schema）
@mcp.tool()
def search_database(query: str, limit: int = 10) -> str:
    """Search the database for relevant records"""
    # ... 实现逻辑
    return results

# 定义一个资源
@mcp.resource("config://app/{section}")
def get_config(section: str) -> str:
    """Get application configuration"""
    return config_data

# 运行服务
if __name__ == "__main__":
    mcp.run()
```

## 支持的传输层

| 传输方式 | 使用场景 |
|---------|---------|
| **stdio** | 本地 CLI 工具，子进程通信 |
| **SSE** | HTTP 服务，远程访问 |
| **WebSocket** | 实时双向通信 |

## 最佳实践

1. **Pydantic 模型** — 用 Pydantic 定义复杂输入参数，自动生成 JSON Schema
2. **异步优先** — IO 密集型工具用 async/await
3. **错误处理** — 返回结构化错误信息而非抛异常
4. **资源命名** — 使用 `protocol://path` 的 URI 命名规范

## 使用场景

- 将内部 API 暴露为 MCP 工具
- 构建数据库查询代理
- 创建文件操作工具集
- 封装 3rd-party 服务接口

## 注意事项

- 安全：MCP 工具可以执行任意代码，注意权限控制
- 超时：长时间运行的任务需要设置超时
- 状态：MCP 默认无状态，需要状态管理的服务要自行实现
