# 技能知识库索引

> 最后更新: 2026-06-28
> 用途: 快速检索所有已安装技能，后续可按需从各来源补充

## 一、本地工作区技能 (E:\Business woark\Ai business brain\skills\)

| 技能名 | 来源/替代 | 说明 |
|--------|----------|------|
| aihot | clawhub | AI热点追踪 |
| Build-Your-Own-X | 本地替换 | 基于 presentation-builder 替代 |
| cocod | clawhub | 替代 Cocolndex |
| deep-research-prime | clawhub | 替代 deep-research-skills |
| gpt-image-2-toolkit | clawhub | 替代 awesome-gpt-image-2 |
| LLaMA-Factory | 本地说明 | 开源框架，非标准技能 |
| llama-llama3 | clawhub | 替代 LLaMA-Factory |
| locateanything | clawhub | 替代 LocateAnything-3B |
| marketing-analytics | clawhub | 替代 marketingskills |
| notebooklm-integration | clawhub | 替代 anything-to-notebooklm |
| oh-story-claudecode | 本地已有 | story-setup 的原始来源 |
| prd-skill | clawhub | 替代 PRD Skill |
| story | clawhub | 通用故事技能 |
| terminal-session-replay | clawhub | 替代 Record and Replay |
| UI-TARS-desktop | 本地替换 | 基于 windows-desktop-e2e 替代 |
| youtube-downloader-clipper | clawhub | 替代 youtube-clipper-skill |

## 二、全局 .skillshub 技能 (567个)
路径: C:\Users\Administrator\.skillshub\

主要技能包括:
- **办公类**: powerpoint, docx, xlsx, pdf, guizang-ppt-skill, guizang-social-card-skill
- **写作类**: writing-plans, humanizer, humanizer-zh, wewrite, research-paper-writing
- **设计类**: claude-design, frontend-design, design-md
- **研究类**: arxiv, deep-research, deep-research-pro, deep-research-agent
- **开发类**: python-patterns, react-patterns, fastapi-patterns, docker-patterns
- **AI/ML类**: llama-llama3, comfyui, agentic-engineering
- **社交媒体**: discord, slack, youtube-content, crosspost
- **其他**: 共567个技能目录

## 三、全局 .agents/skills 技能 (575个)
路径: C:\Users\Administrator\.agents\skills\

与 .skillshub 互补，包含更多专业领域技能如:
- 3rdparty 系列 (15+ 第三方集成)
- agent-* 系列 (20+ 代理模式)
- cloudflare 系列 (6+ 云技能)
- figma 系列 (7+ 设计技能)
- github 系列 (10+ 开发技能)
- 以及大量编程、测试、部署相关技能

## 四、检索指南

### 快速查找技能
`powershell
# 按名称搜索所有技能源
Get-ChildItem "C:\Users\Administrator\.skillshub" -Directory -Filter "*关键词*"
Get-ChildItem "C:\Users\Administrator\.agents\skills" -Directory -Filter "*关键词*"

# 查看技能详情
Get-Content "C:\Users\Administrator\.skillshub\[技能名]\SKILL.md" -Head 20
`

### 安装新技能
`powershell
# 从 ClawHub 安装
clawhub install [技能名]

# 搜索 ClawHub 技能
clawhub search [关键词]
`

### 已安装但不在列表中的本地技能
以下技能在 .agents/skills 中有，但未复制到本地 skills 目录:
- arxiv, creative-ideation (ideation), popular-web-designs (popular-web)
- jupyter-live-kernel, andrej-karpathy-skills, fireworks-tech-graph
- 等等... 共约 575 个全局技能可用

