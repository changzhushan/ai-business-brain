# 盘古Agent 三大系统使用说明

## 一、记忆持久化系统 (pangu-memory)

### 架构概述
三级记忆架构，混合存储（SQLite + Markdown文件）：

`
短期记忆 (Session)
  ├── 当前会话对话历史
  ├── 多会话支持
  └── 自动裁剪超限消息

长期记忆 (Persistent)
  ├── SQLite数据库 (结构化存储)
  ├── Markdown文件 (人类可读)
  ├── 按分类索引
  └── 自动衰减与晋升

经验记忆 (Experience)
  ├── 成功案例
  ├── 失败案例
  ├── 最佳实践
  └── 模式学习
`

### 使用方式

`ust
use pangu_memory::{MemoryManager, MemoryEntry, MemoryCategory, MemoryTier};

// 1. 创建记忆管理器
let mut manager = MemoryManager::new("./data/memory");

// 2. 添加记忆条目
let entry = MemoryEntry::new(
    "用户使用Tabs缩进，偏好TypeScript",
    MemoryCategory::Preferences,
    "user_preference".into(),
);
manager.add(entry);

// 3. 语义搜索记忆
let results = manager.search("缩进", 10);

// 4. 获取当前会话上下文
let context = manager.get_context();

// 5. 每日回顾（自动晋升）
manager.daily_review();

// 6. 每周回顾（生成技能）
let promoted = manager.weekly_review();
`

### 记忆类别
| 类别 | 说明 | 存储目标 |
|------|------|---------|
| Profile | 用户事实信息 | MEMORY.md (Core) |
| Preferences | 风格/格式选择 | MEMORY.md (Core) |
| Entities | 命名实体 | MEMORY.md + 词汇表 |
| Events | 决策/变更/里程碑 | memory/YYYY-MM-DD.md |
| Cases | 问题-解决方案对 | skills/ 或 MEMORY.md |
| Patterns | 可复用工作流 | skills/ |

### 层级晋升机制
- **Peripheral (外围)**: 单次观察，14天后归档
- **Working (工作)**: 被引用1-2次，7天后无访问→降级
- **Core (核心)**: 被引用≥3次，永久保留
- **Skill (技能)**: 模式重复≥3次→晋升为技能

---

## 二、知识库自动化系统 (pangu-knowledge)

### 架构概述
RAG (Retrieval-Augmented Generation) 管道：

`
文档摄入 → 智能分块 → 嵌入计算 → 混合搜索 → 定期维护
`

### 使用方式

`ust
use pangu_knowledge::{KnowledgeBase, KnowledgeBaseConfig};

// 1. 创建知识库
let config = KnowledgeBaseConfig::default();
let mut kb = KnowledgeBase::new(config);

// 2. 摄入文档
kb.ingest_document(&PathBuf::from("./docs/architecture.md"))?;

// 3. 批量摄入目录
kb.ingest_directory(&PathBuf::from("./docs"))?;

// 4. 混合搜索
let results = kb.hybrid_search("架构设计", 10);
for chunk in &results.chunks {
    println!("Score: {:.2} - {}", results.scores[0], chunk.content);
}

// 5. 查看状态
let status = kb.get_status();
println!("Documents: {}, Chunks: {}", status.document_count, status.chunk_count);
`

### 文档分块策略
- 按字符数分块（默认512字符）
- 重叠窗口（默认64字符）
- 智能边界检测（句号、换行、中文标点）
- 避免在单词中间切断

### 定期维护
- **每日**: 清理低质量片段（<20字符且未访问）
- **每周**: 去重、索引重建
- **每月**: 全量索引重建

---

## 三、技能自动调用与升级系统 (pangu-skill-manager)

### 架构概述
`
技能注册 → 自动调用 → 分级管理 → 自动升级
`

### 技能调用级别划分

| 级别 | 名称 | 加载策略 | 升级策略 |
|------|------|---------|---------|
| Tier 0 | 核心技能 | 启动时自动加载，永不卸载 | 自动升级 |
| Tier 1 | 常用技能 | 按需加载，空闲时卸载 | 自动升级 |
| Tier 2 | 扩展技能 | 明确请求时加载 | 安全补丁 |
| Tier 3 | 实验技能 | 手动启用 | 手动升级 |

### 使用方式

`ust
use pangu_skill_manager::{SkillManager, SkillMeta, SkillTier, UpgradePolicy};

// 1. 创建技能管理器
let mut manager = SkillManager::new(vec!["./skills".into()]);

// 2. 注册技能
manager.register(SkillMeta {
    id: "code-review".into(),
    name: "代码审查".into(),
    description: "自动审查代码质量和安全".into(),
    version: "1.0.0".into(),
    tier: SkillTier::Tier1,
    category: "development".into(),
    tags: vec!["code".into(), "review".into(), "security".into()],
    enabled: true,
    usage_count: 0,
    success_rate: 1.0,
    avg_execution_time_ms: 0.0,
    last_called_at: None,
    auto_upgrade: true,
    min_version: "1.0.0".into(),
});

// 3. 根据意图自动调用
let called = manager.recommend_skills("帮我审查代码", 5);

// 4. 记录调用
manager.record_call("code-review", true, 150.0, HashMap::new());

// 5. 自动升级检查
let updates = auto_updater.check_for_updates();
let applied = auto_updater.apply_updates(&updates);
`

### 自动升级方案
- **Tier 0/1**: 自动升级到最新版本
- **Tier 2**: 仅安全补丁自动升级
- **Tier 3**: 需手动确认

### 技能优化方案
- 定期查阅知识库关于技能库升级的问题
- 根据调用频率自动调整层级
- 失败率高的技能自动降级

---

## 四、多子Agent自动化团队 (pangu-agent-team)

### 团队架构

`
                    ┌──────────────┐
                    │  Coordinator │
                    │  (总指挥)     │
                    └──────┬───────┘
           ┌───────────────┼───────────────┐
           │               │               │
     ┌─────▼─────┐  ┌─────▼─────┐  ┌─────▼─────┐
     │  开发部    │  │  测试部    │  │  文档部    │
     │  DevDept   │  │  TestDept  │  │  DocDept  │
     ├───────────┤  ├───────────┤  ├───────────┤
     │架构师     │  │单元测试员  │  │API文档员  │
     │实现者     │  │集成测试员  │  │用户手册员 │
     │代码审查员  │  │性能测试员  │  │翻译员     │
     └───────────┘  └───────────┘  └───────────┘
`

### 使用方式

`ust
use pangu_agent_team::{AgentTeam, Agent, AgentRole, AgentStatus};

// 1. 创建团队
let mut team = AgentTeam::new();

// 2. 添加Agent到部门
team.add_agent_to_dept("dev", Agent::new(
    "arch-001".into(),
    "架构师Alpha".into(),
    AgentRole::Architect,
    vec!["系统设计".into(), "技术选型".into()],
));

team.add_agent_to_dept("dev", Agent::new(
    "impl-001".into(),
    "实现者Beta".into(),
    AgentRole::Implementer,
    vec!["编码".into(), "重构".into()],
));

// 3. 分发任务
let assigned = team.execute_task("设计系统架构", "Architect");

// 4. 完成任务并学习
team.complete_task("arch-001", true, "system_design");

// 5. 查看团队状态
let status = team.get_status();
println!("Agents: {}, Working: {}", status["total_agents"], status["working"]);
`

### 自动学习机制
- **从任务完成中学习**: 成功完成任务后提升对应技能信心
- **从错误中学习**: 记录错误类型和解决方案
- **专家识别**: 自动找出最擅长处理某类任务的Agent
- **技能数据库**: 全局共享学习成果

### 自动化规则
1. 任务自动分配给最合适的Agent
2. Agent完成任务后自动学习
3. 失败率高的技能自动降级
4. 频繁成功的技能自动晋升
5. 跨部门协作自动消息传递
