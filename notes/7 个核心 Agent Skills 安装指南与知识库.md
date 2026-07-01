# 7 个核心 Agent Skills 安装指南与知识库

> **整理日期**: 2026-06-25
> **标签**: #AgentSkills #Codex #AI工具 #技能安装

---

## 安装概览

以下 7 个 Skill 已全部安装至 C:\Users\Administrator\.agents\skills\ 目录：

| # | Skill 名称 | GitHub | 已安装 | 用途 |
|---|-----------|--------|--------|------|
| 1 | web-access | [eze-is/web-access](https://github.com/eze-is/web-access) | ✅ | Agent 联网操作中枢 |
| 2 | agentreach | [gurberat13-collab/agentreach](https://github.com/gurberat13-collab/agentreach) | ✅ | 17 平台内容读取 |
| 3 | humanizer-zh | [ai-zixun/humanizer-zh](https://github.com/ai-zixun/humanizer-zh) | ✅ | 去除中文 AI 写作痕迹 |
| 4 | guizang-ppt-skill | [op7418/guizang-ppt-skill](https://github.com/op7418/guizang-ppt-skill) | ✅ | 杂志级网页 PPT |
| 5 | html-anything | [nexu-io/html-anything](https://github.com/nexu-io/html-anything) | ✅ | 75 模板 HTML 编辑器 |
| 6 | hyperframes | [heygen-com/hyperframes](https://github.com/heygen-com/hyperframes) | ✅ | HTML 转 MP4 视频 |
| 7 | skill-creator | [sandiiarov/skill-creator](https://github.com/sandiiarov/skill-creator) | ✅ | 技能创建与改进 |

---

## 1. web-access —— Agent 联网能力中枢

**GitHub**: [eze-is/web-access](https://github.com/eze-is/web-access)  
**作者**: 一泽Eze  
**版本**: 2.5.3  
**协议**: MIT

### 核心定位

给 AI Agent 装上完整的联网能力，补齐 WebSearch/WebFetch 之外的**调度策略 + CDP 浏览器自动化 + 站点经验积累**。

### 三大核心能力

**① 联网策略调度**

根据任务性质自动选择最优工具：

| 场景 | 工具 |
|------|------|
| 搜索摘要或发现信息来源 | WebSearch |
| 从已知 URL 定向提取信息 | WebFetch |
| 需要原始 HTML 源码 | curl |
| 反爬严格的平台（小红书、微信公众号等） | 浏览器 CDP |
| 需要登录态、交互操作 | 浏览器 CDP |

**② CDP 浏览器自动化**

- 直接操控真实浏览器，绕过静态反爬
- 支持登录态保持
- 像人一样边看边判断，自动调整策略

**③ 站点经验积累**

- 操作成功后自动记录平台特征、URL 模式、已知陷阱
- 经验文件存储在 
eferences/site-patterns/ 下
- 下次遇到相同网站直接应用先验知识

### 并行调研策略

支持子 Agent 分治并行：多个独立调研目标可同时分发，总耗时约等于单个子任务时长。

### 前置要求

- **Node.js 22+**（使用原生 WebSocket）
- **Chrome 远程调试**：在 Chrome 地址栏打开 chrome://inspect/#remote-debugging，勾选 "Allow remote debugging"

---

## 2. agentreach —— 给 Agent 装上 17 个平台的眼睛

**GitHub**: [gurberat13-collab/agentreach](https://github.com/gurberat13-collab/agentreach)

### 核心定位

让 AI Agent 能够搜索和读取 17 个平台的内容，无需逐个配置。

### 支持的 17 个平台

| 平台 | 类型 | 零配置 |
|------|------|--------|
| Twitter/X | 社交媒体 | ✅ |
| Reddit | 社区论坛 | ✅ |
| YouTube | 视频平台 | ✅ |
| GitHub | 代码托管 | ✅ |
| Bilibili | 视频平台 | ✅ |
| 小红书 | 社交平台 | ✅ |
| 抖音 | 短视频 | ✅ |
| 微博 | 社交媒体 | ✅ |
| 微信文章 | 公众号 | ✅ |
| 小宇宙 | 播客 | ✅ |
| LinkedIn | 职场社交 | ✅ |
| V2EX | 技术社区 | ✅ |
| 雪球 | 投资理财 | ✅ |
| RSS | 订阅源 | ✅ |
| Exa 搜索 | 语义搜索 | 需 API Key |
| 任意网页 | 通用抓取 | ✅ |

### 触发场景

- "搜推特"、"搜小红书"、"看视频"、"搜一下"
- "search twitter"、"youtube transcript"、"read this link"
- 分享任何平台 URL
- 任何需要上网搜索的场景

### 核心价值

> 真正的信息不在搜索引擎的首页，而在帖子的评论区里。

---

## 3. humanizer-zh —— 中文去 AI 味

**GitHub**: [ai-zixun/humanizer-zh](https://github.com/ai-zixun/humanizer-zh)

### 核心定位

去除中文文本中的 AI 生成痕迹，让文章读起来像母语者写的。

### 检测的 10+ 种 AI 写作特征

- 三段式结构
- 过多的连接词（"此外"、"综上所述"）
- 空洞的形容词
- 破折号滥用
- 否定式排比（"这不是 A，而是 B"）
- 翻译腔
- 口号式结尾
- 列表膨胀
- 标点误用
- 术语/大小写不一致
- 段落节奏像拼装的

### 适用场景

- 公众号文章
- 博客/随笔
- Newsletter
- 产品分析
- 长篇评论

### 使用方式

在对话中触发：「去 AI 味」、「润色成中文母语表达」、「改得像博客或书里写的」、「减少翻译腔」

---

## 4. guizang-ppt-skill —— 杂志级网页 PPT

**GitHub**: [op7418/guizang-ppt-skill](https://github.com/op7418/guizang-ppt-skill)

### 核心定位

生成横向翻页网页 PPT（单 HTML 文件），配图、封面、演示动效全带。

### 两种风格

**① 电子杂志 × 电子墨水**
- 衬线字体 + 流体背景 + 暖色调
- 适合文艺、设计类内容

**② 瑞士国际主义**
- 无衬线字体 + 网格点阵
- IKB / 柠檬黄 / 柠檬绿 / 安全橙高亮
- 适合科技、商业类内容

### 内置组件

- WebGL 背景
- 章节幕封
- 数据大字报
- 图片网格
- 横向翻页动画

### 适用场景

- 分享汇报
- 产品发布会
- 演讲演示
- 节省一晚的设计时间

---

## 5. html-anything —— 75 模板的 Agentic HTML 编辑器

**GitHub**: [nexu-io/html-anything](https://github.com/nexu-io/html-anything)  
**上游项目**: [nexu-io/open-design](https://github.com/nexu-io/open-design) (40k⭐)  
**协议**: Apache 2.0

### 核心理念

> Markdown 是草稿。HTML 是人类真正阅读的格式。

在 AI 代理时代，输出格式应该是读者真正想要的——HTML。本地优先，零 API Key，复用已有的 CLI 登录会话。

### 8 大编码 Agent 自动检测

Claude Code · Cursor Agent · Codex · Gemini CLI · GitHub Copilot CLI · OpenCode · Qwen Coder · Aider

### 75 个可组合技能模板，覆盖 9 大交付物类型

| 类型 | 数量 | 示例 |
|------|------|------|
| 网页原型 & 营销页 | 多 | SaaS Landing、移动端 App、定价页 |
| 演示文稿 (Deck) | 20 | 杂志风 PPT、瑞士风 PPT、Pitch Deck |
| 视频帧 & VFX & 设备模拟 | 12 | Hyperframes 视频、VFX 文字光标 |
| 社交分享卡片 | 多 | Twitter Card、小红书卡片 |
| 办公 & 运营文档 | 多 | 简历、发票、周报 |

### 六大核心设计理念

1. **不打包 Agent**——你的 Agent 已经够好了
2. **技能是文件夹，不是插件**——直接编辑即可
3. **硬约束阻止模型自由发挥**——输出可控
4. **流式渲染 = 看着 AI 画画**——实时预览
5. **一键导出 = 零二次排版**——微信/X/知乎/PNG
6. **沙箱 iframe = 安全隔离**——独立渲染

### 导出目标

- 微信公众号 / 知乎（排版兼容）
- X (Twitter)
- PNG 高清图片
- 直接下载 HTML

---

## 6. hyperframes —— HTML 转 MP4 视频框架

**GitHub**: [heygen-com/hyperframes](https://github.com/heygen-com/hyperframes)  
**作者**: HeyGen  
**协议**: Apache 2.0

### 核心理念

**写 HTML。渲染视频。为 Agent 而生。**

将 HTML、CSS、媒体和可寻址动画转换为确定性 MP4 视频。

### 可构建的内容类型

- 产品发布视频和功能公告
- PR Walkthrough（带动画代码差异、旁白和字幕）
- 数据可视化、图表竞赛、地图动画
- 带动态字幕、叠加层和音乐的社交视频
- 文档转视频、PDF 转视频、网站转视频解说
- 自动化内容管道的可复用动态图形

### 核心技术特点

| 特性 | 说明 |
|------|------|
| **确定性渲染** | 相同输入 = 相同帧 = 相同输出，适合 CI/回归测试 |
| **零构建步骤** | index.html 直接播放，浏览器预览 |
| **适配器动画** | 支持 GSAP、CSS 动画、Lottie、Three.js、Anime.js、WAAPI |
| **Frame.md** | 设计系统到视频的翻译层 |
| **Apache 2.0** | 无渲染费用，无商业使用门槛 |

### HyperFrames vs Remotion

| | HyperFrames | Remotion |
|--|------------|----------|
| 创作方式 | HTML + CSS + 可寻址动画 | React 组件 |
| 构建步骤 | 无 | 需要 Bundler |
| Agent 交接 | 纯 HTML 文件 | JSX / React 项目 |
| 许可证 | Apache 2.0 | 闭源许可 |

### 快速开始

`ash
# 安装技能
npx skills add heygen-com/hyperframes

# 或使用 CLI
npx hyperframes init my-video
cd my-video
npx hyperframes preview   # 浏览器预览
npx hyperframes render    # 渲染为 MP4
`

**要求**: Node.js 22+, FFmpeg

### 包结构

| 包 | 描述 |
|----|------|
| hyperframes | CLI：创建、预览、检查、渲染 |
| @hyperframes/core | 类型、解析器、生成器、检查器、运行时 |
| @hyperframes/engine | Puppeteer + FFmpeg 视频捕获引擎 |
| @hyperframes/producer | 完整渲染管线 |
| @hyperframes/studio | 浏览器编辑器 UI |
| @hyperframes/player | 嵌入式 Web 组件 |
| @hyperframes/aws-lambda | AWS Lambda 分布式渲染 |

---

## 7. skill-creator —— 技能创建与改进

**GitHub**: [sandiiarov/skill-creator](https://github.com/sandiiarov/skill-creator)

### 核心定位

改进由 skill-creator 生成的技能，通过更新 SKILL.md 中的注意事项和已验证示例，沉淀可复用的实践经验。

### 使用场景

在使用生成的技能后，如果交互过程中发现了：

- 自定义字段
- 服务的特殊行为（quirks）
- 更快的workflow
- 修正的命令
- 更安全的使用模式

就使用此技能来更新 SKILL.md，让后续使用更加顺畅。

### 核心价值

将**单次经验**转化为**可复用知识**，避免每次使用都重新踩坑。

---

## 综合使用建议

### 内容创作者工作流

`
灵感记录 → web-search 调研 → agentreach 多平台抓取
    → guizang-ppt-skill / html-anything 制作内容
    → humanizer-zh 去 AI 味
    → hyperframes 制作视频
`

### 开发者工作流

`
web-access 联网调研 → agentreach 查看社区反馈
    → html-anything 生成文档/原型
    → skill-creator 沉淀经验
`

### 数据分析师工作流

`
agentreach 雪球/V2EX 数据讨论
    → web-access 抓取一手数据
    → html-anything 生成数据报告
    → hyperframes 制作数据视频
`

---

## 安装路径

所有技能安装在：
`
C:\Users\Administrator\.agents\skills\
├── web-access/
├── agentreach/
├── humanizer-zh/
├── guizang-ppt-skill/
├── html-anything/
├── hyperframes/
└── skill-creator/
`

---

*最后更新：2026-06-25*

---

## 8. ai-image-prompts-skill —— 万条精选 AI 绘画提示词库

**GitHub**: [YouMind-OpenLab/ai-image-prompts-skill](https://github.com/YouMind-OpenLab/ai-image-prompts-skill)  
**作者**: YouMind  
**协议**: MIT  
**提示词库规模**: 10,000+

### 核心定位

给 AI 助手装上搜索 10,000+ 精选图像生成提示词的能力，推荐最佳匹配并提供**样本图片**，适用于任何 AI 绘画模型。

### 兼容模型

- 🍌 Nano Banana Pro / Nano Banana 2（Google Gemini）
- 🎨 Seedream 5.0（字节跳动）
- 🖼️ GPT Image 1.5（OpenAI）
- ✨ Midjourney、DALL-E 3、Flux、Stable Diffusion 等

### 11 大分类（共 10,000+ 提示词）

| 分类 | 数量 | 适用场景 |
|------|------|---------|
| Social Media Post | 6,382 | Twitter/Instagram/LinkedIn 配图 |
| Product Marketing | 3,709 | 广告、促销横幅、营销物料 |
| Profile / Avatar | 1,785 | 头像、AI 肖像、职业照 |
| Poster / Flyer | 869 | 活动海报、传单 |
| Infographic / Edu Visual | 582 | 数据可视化、教育图表 |
| E-commerce Main Image | 544 | 商品主图、电商详情页 |
| Game Asset | 650 | 游戏精灵、角色、场景 |
| Comic / Storyboard | 578 | 漫画、分镜、视觉叙事 |
| YouTube Thumbnail | 212 | 视频缩略图、频道封面 |
| App / Web Design | 217 | UI 原型、APP 截图 |
| Others | 1,080 | 风景、抽象、实验性 |

### 两种使用模式

**模式 1：直接搜索**

描述需求即可，例如：
- "找个赛博朋克风格的头像提示词"
- "旅行博客文章封面需要的提示词"
- "白色背景的产品照片"

返回最多 3 个推荐，每个附带：
- 翻译后的标题和描述
- 提示词预览 + 完整链接
- **样本图片**（核心亮点）
- 一键定制选项

**模式 2：内容配图**

提供文章内容，AI 自动分析并匹配合适的视觉风格，然后根据你的具体内容定制提示词。

### 核心亮点

1. **每张提示词都附样本图片**——先看效果再选用，不是纯文字盲猜
2. **智能语义搜索**——用自然语言描述需求，AI 自动匹配
3. **内容混音模式**——粘贴文章/视频脚本，自动生成定制提示词
4. **每天更新两次**——始终反映社区最新热门提示词
5. **多语言支持**——用你的语言对话，提示词始终提供英文版用于生成

### 保持提示词最新

`ash
# 检查是否需要更新
node scripts/setup.js --check

# 强制同步最新提示词
pnpm run sync
# 或
node scripts/setup.js --force
`

---

---

## 9. find-skills —— Agent 技能发现与安装工具

**GitHub**: [vercel-labs/skills](https://github.com/vercel-labs/skills)  
**作者**: Vercel Labs  
**定位**: Agent 技能生态的"应用商店"

### 核心定位

帮助 Agent 发现并安装技能，当用户询问"怎么做 X"、"有没有能做 X 的技能"时使用。

### Skills CLI 命令

| 命令 | 说明 |
|------|------|
| 
px skills find [query] | 按关键词搜索技能 |
| 
px skills add <package> | 安装技能 |
| 
px skills check | 检查技能更新 |
| 
px skills update | 更新所有已安装技能 |

### 浏览技能

在线浏览：https://skills.sh/

### 使用流程

1. **理解需求** — 识别领域和具体任务
2. **搜索技能** — 
px skills find react performance
3. **展示选项** — 给出技能说明和安装命令
4. **一键安装** — 
px skills add <owner/repo@skill> -g -y

### 常见技能分类

| 分类 | 搜索关键词 |
|------|-----------|
| Web 开发 | react, nextjs, typescript, tailwind |
| 测试 | testing, jest, playwright, e2e |
| DevOps | deploy, docker, kubernetes, ci-cd |
| 文档 | docs, readme, changelog |
| 代码质量 | review, lint, refactor |
| 设计 | ui, ux, design-system |
| 效率 | workflow, automation, git |

### 技能来源

- ercel-labs/agent-skills — Vercel 官方技能
- ComposioHQ/awesome-claude-skills — 社区精选技能
- 其他 GitHub 仓库

---
