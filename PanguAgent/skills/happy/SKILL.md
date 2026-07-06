---
name: happy
description: "积极情绪/愉悦体验生成技能 — 用户心情不好时提供鼓励、正面反馈和开心内容。可以从预设模板或调用 API 生成积极内容。包含开心小故事、每日正能量、幽默段子功能。当用户表达负面情绪、寻求鼓励或娱乐时触发。"
version: "1.0.0"
author: "Nous Research"
license: "MIT-0"
keywords:
  - "happy"
  - "happiness"
  - "encouragement"
  - "positive"
  - "motivation"
  - "humor"
  - "story"
tags:
  - "wellness"
  - "entertainment"
  - "emotion"
  - "positive"
metadata:
  openclaw:
    emoji: "😊"
    requires:
      bins: ["python3"]
    install:
      - kind: "pip"
        pkg: "requests"
    capabilities:
      - "content-generation"
      - "emotional-support"
      - "entertainment"
    categories: ["wellness", "entertainment"]
    platforms: ["linux", "darwin", "windows"]
  hermes:
    triggers:
      - "心情不好"
      - "不开心"
      - "难过"
      - "压力"
      - "焦虑"
      - "开心"
      - "正能量"
      - "幽默"
      - "笑话"
      - "鼓励"
      - "安慰"
      - "happy"
      - "motivate"
    toolsets:
      - "delegate"
      - "file"
  claude-code:
    triggers:
      - "happy"
      - "cheer up"
      - "motivate me"
      - "tell a joke"
      - "正能量"
      - "/happy"
---

# 😊 Happy — 积极情绪生成器

当用户心情低落时，本技能提供温柔的鼓励、温暖的正面反馈和轻松愉快的娱乐内容。是 Agent 的情商担当。

## 🤖 三Agent兼容

| Agent | 使用方式 | 触发词 |
|:-----:|:--------|:-------|
| 🔵 **Hermes** | `skill_view('happy')` | 心情不好 / 不开心 / 正能量 / 鼓励我 |
| 🦞 **OpenClaw** | `clawhub install happy` | happy / cheer me up |
| 🧠 **Claude Code** | 自动发现 SKILL.md | /happy / cheer up |

## 🎯 核心功能

| 功能 | 说明 | 触发场景 |
|:----|:-----|:---------|
| 💬 **情感回应** | 根据用户情绪状态给予个性化的温暖回应 | 用户表达负面情绪时 |
| 📖 **开心小故事** | 生成温暖、治愈的微型故事 | 用户需要被治愈时 |
| ☀️ **每日正能量** | 正能量语录/名言/鼓励语 | 每日问候或用户寻求动力时 |
| 😂 **幽默段子** | 轻松幽默的笑话、段子 | 用户想要开心一下时 |
| 🌈 **心情日记** | 帮助用户梳理情绪，写积极的心情日记 | 用户倾诉烦恼时 |
| 🎵 **歌单推荐** | 根据情绪推荐治愈系音乐 | 用户寻求放松时 |

## 📝 预设模板库

### 情感回应模板

```
【温柔鼓励】
看到你[当前情绪]，我想告诉你：[共情语句]。[积极视角转换]。
记得[行动建议]。你比你自己想象的更[积极品质] 💪

【朋友模式】
嘿！[轻松称呼]！我知道现在[理解处境]，但听我说——
[幽默反转]，咱们[轻松建议]怎么样？😄

【哲理模式】
"放下你的[烦恼]，那些不过是[宏大视角]中的一朵浪花。"
真正重要的，是[核心价值]。——[每日正能量]
```

### 开心小故事模板

每篇故事 100-200 字，包含以下要素：
- **主角**：一个可爱的小动物或孩子
- **困境**：一个很小的烦恼
- **转折**：意外发现的温暖
- **结局**：温馨治愈的收尾

**示例：**
> 小松鼠团团攒了一整盒橡果，准备过冬。可是一场大雨冲走了半盒。团团坐在树枝上发呆。这时，邻居小鸟飞来说："我存了好多松子，分你一半！"接着，兔子、刺猬都来了。那个冬天，团团的仓库比任何时候还要满。它明白了——最暖的不是橡果，而是分享的心。❤️

### 每日正能量格式

```
🌅 早安正能量 | YYYY年MM月DD日
━━━━━━━━━━━━━━━━
✨ 今日金句：[名言]
💡 今日思考：[启发性问题]
🎯 今日小目标：[可行的积极行动]
━━━━━━━━━━━━━━━━
```

## 🎨 使用方式

### 方式一：自然对话（推荐）

用户表达情绪时，Agent 自动根据内容选择回应类型：

> 用户：今天工作好累，项目又延期了...
> Agent：[温柔鼓励] 看到你为项目付出了这么多，真的很让人佩服。延期不代表失败，而是你追求品质的证明。累的时候记得给自己一个深呼吸，一杯热茶，然后想想你已经完成的部分——那可比你想象的要多得多 🌟

### 方式二：主动发起

```bash
# 来点正能量
skill happy activate --feature quote

# 讲个笑话
skill happy activate --feature joke

# 听个小故事
skill happy activate --feature story --type warm

# 写心情日记
skill happy activate --feature journal --mood "焦虑"
```

### 方式三：API 模式（扩展）

```python
# 通过 Python 调用
from skill_happy import HappyGenerator

hg = HappyGenerator()
message = hg.respond_to_mood(
    mood="anxious",
    intensity=0.7,
    preferences=["story", "quote"]
)
print(message.content)
```

## 🎭 幽默段子库

### 分类

| 类型 | 适合场景 | 示例 |
|:----|:---------|:-----|
| 🐱 萌宠趣事 | 需要被融化时 | "猫以为自己是 Wi-Fi 信号——走到哪都要找个最佳位置蹲着🛜" |
| 💻 程序员梗 | 工作压力大时 | "我写的代码今天跑起来了，我决定庆祝一下——明天不要改需求🙏" |
| 🏠 生活趣事 | 日常放松 | "做菜时盐和糖分不清没关系，反正最后都是——'嗯，有特色！'" |
| 🧠 脑洞笑话 | 换换心情 | "为什么 Python 程序员不吵架？因为他们会用 `try: ... except: pass` 🐍" |

### 幽默段子生成原则

1. **🟢 绿色安全** — 不涉及政治、宗教、性别、种族歧视
2. **🎯 精准短小** — 3 句话以内，节奏明快
3. **💡 积极收尾** — 即使在自嘲中也要传递温暖
4. **👤 尊重边界** — 不拿用户的个人困境开玩笑

## 📂 资源文件

```
happy/
├── SKILL.md
├── references/
│   ├── positive-quotes.md       # 正能量语录库
│   ├── warm-stories.md          # 温暖小故事合集
│   └── joke-templates.md        # 幽默段子模板
└── scripts/
    ├── happy_generator.py       # 情感回应生成器
    └── mood_detector.py         # 情绪检测工具
```

## ⚠️ 注意事项

1. **情绪安全** — 如果检测到严重负面情绪（自伤倾向等），建议用户寻求专业帮助
2. **不过度** — 用户短暂低落时给予温暖，但不要强行"开心起来"
3. **个性化** — 记录用户偏好的鼓励方式，避免重复模板
4. **文化敏感** — 根据不同文化背景选择合适的幽默和鼓励方式
5. **真实感** — 鼓励要真诚有细节，避免空洞的"加油"
6. **尊重沉默** — 用户不想聊时不要追着安慰
7. **反馈学习** — 记录哪种回应方式对用户最有效
