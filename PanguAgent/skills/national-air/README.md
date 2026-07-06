# National Air ✈️

**全能 AI Agent ── 自动安装、配置、集成 AI 能力**

National Air 是一个跨操作系统的一站式 AI 安装与配置代理，融合 **Claude**、**Hermes**、**OpenClaw** 的全部能力，并支持国内外最新大模型。

## 功能

- 🖥️ **多系统支持** — Windows / Linux / macOS / HarmonyOS
- 🔧 **自动环境检测** — 自动识别操作系统、架构、已安装的工具链
- 📦 **一键安装 OpenClaw** — 标准流程：克隆 → 虚拟环境 → 依赖 → 配置
- 🔐 **安全密钥管理** — 加密存储、权限 600、定期轮换
- 🌐 **多模型支持** — OpenAI / Anthropic / DeepSeek / GLM / 通义千问 / 文心一言
- 🔌 **Hermes + Claude 集成** — 技能驱动的 Agent 引擎 + Anthropic 生态
- 🧪 **带验证的安装** — 每一步都有状态报告，最终全链路测试
- 🔄 **完全可逆** — 提供卸载脚本和恢复路径

## 快速开始

```bash
# 交互模式
python3 install.py

# 仅检测环境
python3 install.py --detect
```

Windows 用户请使用:
```powershell
.\install-windows.ps1
```

## 卸载

```bash
# Linux/macOS
./uninstall.sh
```

## 配置

API 密钥存储在 `~/.openclaw/.env`（权限 600）：

```
OPENAI_API_KEY=sk-xxxx
ANTHROPIC_API_KEY=sk-ant-xxxx
DEEPSEEK_API_KEY=sk-xxxx
ZHIPU_API_KEY=xxxx
```

## 验证

安装完成后，运行:

```bash
openclaw gateway status
```

## License

MIT
