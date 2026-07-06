---
name: deep-research-agent
description: "Autonomous deep research agent that conducts comprehensive multi-source research on any topic, inspired by gpt-researcher"
origin: hermes-sync
tags: [research, agent, web-scraping, rag]
---

# Deep Research Agent

Autonomous deep research agent that conducts comprehensive multi-source research — inspired by [gpt-researcher](https://github.com/assafelovic/gpt-researcher) (26k⭐).

## 核心能力

1. **多源研究** — 自动搜索并聚合多个信息来源（网页、论文、新闻、API）
2. **迭代深入** — 基于初步发现自动生成跟进问题，递归深入搜索
3. **报告生成** — 自动生成结构化研究报告，含来源引用
4. **任意数据** — 支持任意数据的自定义代理，连接私有数据源

## 操作流程

```
用户提问
  → 生成搜索计划
  → 并行搜索多个来源
  → 提取和总结内容
  → 评估信息完整性
  → 深入挖掘（如有缺失）
  → 生成最终报告（含引用）
```

## 使用场景

- 竞品分析和技术调研
- 学术文献综述
- 市场趋势研究
- 技术方案对比评估

## 配置

```python
# Python 调用示例
from gpt_researcher import GPTResearcher

researcher = GPTResearcher(
    query="<研究主题>",
    report_type="research_report",  # 或 "summary", "detailed_report"
    source_urls=[],                 # 可选：限定搜索源
)
report = await researcher.conduct_research()
```

## 注意事项

- 需要 API Key 来驱动 LLM
- 深度研究报告需要较多 token 和时间
- 建议结合 human-in-the-loop 审核
