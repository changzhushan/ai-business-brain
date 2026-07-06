---
name: web-scraping-agent
description: "Adaptive web scraping framework that handles dynamic content, anti-bot measures, and complex extraction patterns — inspired by Scrapling"
origin: hermes-sync
tags: [web-scraping, data-extraction, automation]
---

# Web Scraping Agent

Adaptive web scraping framework that handles dynamic content, anti-bot measures, and complex extraction — inspired by [Scrapling](https://github.com/D4Vinci/Scrapling) (39k⭐).

## 核心能力

1. **自适应抓取** — 自动检测并适应不同网站的反爬策略
2. **动态内容** — 支持 JavaScript 渲染页面
3. **智能解析** — 自动检测内容结构，提取关键信息
4. **反检测** — 自动轮换 User-Agent、代理、Cookie 管理

## 操作流程

```
目标 URL
  → 分析网站类型和反爬策略
  → 选择合适的抓取策略（静态/动态）
  → 执行抓取（带重试和降级）
  → 解析提取目标内容
  → 数据清洗和格式化
  → 输出结构化数据
```

## 策略选择

| 场景 | 推荐工具 | 说明 |
|------|---------|------|
| 静态页面 | Scrapling / BeautifulSoup | 最快，无需渲染 |
| 动态渲染 | Playwright / Puppeteer | JS 渲染、SPA |
| API 抓取 | httpx / aiohttp | 直接调用接口 |
| 大规模 | Scrapy | 分布式、管道处理 |

## 使用场景

- 竞品价格监控
- 新闻聚合和内容采集
- 社交媒体数据分析
- 文档和知识库抓取
- SEO 数据采集

## 注意事项

- 遵守 robots.txt 和网站 ToS
- 设置合理的请求间隔，避免对目标造成压力
- 注意数据隐私和版权问题
- 动态页面抓取需要更多的资源
