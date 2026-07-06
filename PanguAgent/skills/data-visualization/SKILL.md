---
name: chart-master
description: "📊 数据图表大师 v2.0 — 企业级数据可视化引擎。14种图表类型×4专业主题×数据诊断×批量生成×自动元数据×交互式HTML。融合作品：小虾(OpenClaw) v1.1 + 小酷(Claude Code) v2.0。"
version: "2.0.0"
author: "🦞 小虾 (OpenClaw) + 🤖 小酷 (Claude Code) + 🍓 Hermes (融合)"
license: MIT
category: data-visualization
tags:
  - chart
  - visualization
  - data-analysis
  - kline
  - kpi
  - dashboard
  - financial
  - report
  - batch-generation
  - metadata
  - data-quality
  - devops
platforms: [linux, macos, windows]
compatibility:
  - hermes-agent
  - openclaw
  - claude-code
---

# 📊 数据图表大师 v2.0 (融合作品)

企业级数据可视化引擎 — **14种图表类型** × **4种专业主题** × **数据诊断** × **批量生成** × **自动元数据** × **交互式HTML**

> 🚀 **v2.0 融合作品**：融合 🦞 **小虾(OpenClaw) v1.1** 与 🤖 **小酷(Claude Code) v2.0** 两版特色功能，零阉割全保留。

## ✨ 核心特性

| 特性 | 来源 | 说明 |
|:----|:-----|:------|
| 🎯 **14种图表类型** | 双版 | 折线/柱状/饼图/雷达/K线/瀑布图/KPI仪表盘/热力图/组合图/堆叠柱状图/散点图/面积图/环形图/横向柱状图 |
| 🎨 **4种专业主题** | 双版 | 暗黑专业风/清新商务风/金融报表风/极简主义风（每主题12色） |
| 📂 **多数据源** | 双版 | CSV / Excel / JSON / 直接输入 `key:val` |
| 🌏 **中文原生** | 双版 | Noto Sans CJK 中文标注，零乱码 |
| 🖼️ **高清输出** | 双版 | 200 DPI PNG，可嵌入报告/PPT/飞书 |
| 🌐 **交互式HTML** | 双版 | Plotly引擎，缩放/悬停/响应式 |
| 🩺 **数据诊断** | 🦞小虾 | `--diagnose` 数据质量分析、异常检测、相关性提示、空值统计 |
| 🔗 **CLI管道输出** | 🦞小虾 | `--json` 元数据输出，支持CI/CD集成 |
| 🔒 **标准化退出码** | 🦞小虾 | `0`成功 / `1`数据警告 / `2`数据错误，适合自动化流水线 |
| 🛡️ **安全函数** | 🦞小虾 | `safe_get_column` / `safe_x_data` / `safe_get_y_cols` 边界防护 |
| 📋 **自动元数据** | 🤖小酷 | 每张图表生成 `.meta.json` 侧边栏，记录生成时间、主题、数据维度 |
| 🚀 **批量生成** | 🤖小酷 | `--batch` 一次性生成所有14种图表类型 |
| 🧪 **完整测试** | 🤖小酷 | 54+ 项单元测试覆盖所有图表、主题和边界情况 |
| 🎯 **Args类API** | 🤖小酷 | 程序化调用的便捷API，无需构造命令行参数 |
| 🔄 **三Agent兼容** | 双版 | Hermes / OpenClaw / Claude Code 通用 |

---

## 🚀 快速开始

### 方法一：命令行直接生成

```bash
# 📈 折线图
python3 chart_master.py --type line \
  --data sales.csv --title "月度销售额趋势" --theme dark

# 📊 柱状图
python3 chart_master.py --type bar \
  --data shopee_sales.csv --title "各站点月度销售对比" \
  --x "月份" --y "销售额" --theme light

# 🕯️ K线图（自动识别中文列名：开盘/最高/最低/收盘）
python3 chart_master.py --type kline \
  --data stock_data.csv --title "600276 恒瑞医药" --theme financial

# 🥧 饼图（直接输入数据）
python3 chart_master.py --type pie \
  --values "SG:45200,MY:38100,MX:21500" --title "各站点销售占比"

# 📋 KPI仪表盘
python3 chart_master.py --type dashboard \
  --data kpi_data.csv --title "经营仪表盘"

# 🎯 雷达图
python3 chart_master.py --type radar \
  --values "技术:90,管理:80,沟通:70,市场:85,财务:75" --title "能力评估"

# 🚀 批量生成全部14种图表
python3 chart_master.py --batch --data multi.csv --title "年度分析"

# 🩺 数据诊断
python3 chart_master.py --diagnose --data sales.csv

# 🔗 JSON元数据输出
python3 chart_master.py --type bar --data data.csv --json

# 🌐 交互式HTML
python3 chart_master.py --type line --data data.csv --title "交互趋势图" --interactive
```

### 方法二：Python API（嵌入脚本）

```python
import pandas as pd
from chart_master import chart_line, Args
from style_config import apply_theme

# 加载数据
df = pd.read_csv('sales_data.csv')

# 应用主题
theme = apply_theme('dark')  # dark | light | financial | minimal

# 使用Args类API
args = Args()
args.width, args.height = 12, 7
args.x, args.y = '月份', '销售额'
args.title, args.subtitle = '月度趋势', '2026年1-5月'

# 生成图表
fig = chart_line(df, args, theme)
fig.savefig('output.png', dpi=200, bbox_inches='tight')
```

### 方法三：查看所有支持的图表和主题

```bash
python3 chart_master.py --list
```

---

## 🎨 4种视觉主题

| 主题 | 命令参数 | 适用场景 | 色系 |
|:---|:--------|:--------|:----|
| 🌙 **暗黑专业风** | `--theme dark` | 大屏展示、投屏汇报 | 深蓝背景+霓虹色彩（12色） |
| ☀️ **清新商务风** | `--theme light` | 报告打印、PPT嵌入 | 白底+莫兰迪色系（12色） |
| 💰 **金融报表风** | `--theme financial` | K线图、财务报表 | 米白背景+红绿经典（12色） |
| ✨ **极简主义风** | `--theme minimal` | 学术论文、出版物 | 纯白+蓝色系渐变（12色） |

---

## 📊 支持的图表类型

| 类型 | 参数 | 最佳用途 | 示例 |
|:---|:-----|:--------|:----|
| 📈 **折线趋势图** | `--type line` | 时间序列、销售额趋势 | 月度销售额变化 |
| 📊 **柱状对比图** | `--type bar` | 分类对比、多组对比 | 各站点销售额对比 |
| 📉 **横向柱状图** | `--type barh` | 排名/排行数据 | 商品销量排行TOP10 |
| 🥧 **饼图** | `--type pie` | 占比分析 | 各品类销售占比 |
| 🍩 **环形图** | `--type donut` | 现代占比展示 | 市场份额分布 |
| 📈 **面积堆积图** | `--type area` | 累积趋势展示 | 多产品线累计贡献 |
| 🎯 **雷达图** | `--type radar` | 多维能力评估 | 店铺运营评分 |
| ✨ **散点图** | `--type scatter` | 相关性分析+趋势线 | 广告费vs销售额 |
| 🔥 **热力图** | `--type heatmap` | 矩阵数据可视化 | 各品类×各月份销售 |
| 🕯️ **K线图** | `--type kline` | 股票/金融（含成交量） | 个股日K走势 |
| 💧 **瀑布图** | `--type waterfall` | 财务拆解 | 收入→利润分步拆解 |
| 📋 **KPI仪表盘** | `--type dashboard` | 经营总览（卡片式） | 关键指标一览 |
| 📊 **组合图表** | `--type combined` | 多维度同屏对比（2×2面板） | 线+柱+饼+面积 |
| 📊 **堆叠柱状图** | `--type stacked_bar` | 部分与整体 | 各品类季度构成变化 |

---

## ⚙️ 命令参数

| 参数 | 简写 | 说明 | 来源 | 默认值 |
|:----|:----|:-----|:----|:------|
| `--type` | `-t` | 图表类型（--batch 时忽略） | 双版 | — |
| `--data` | `-d` | 数据文件路径 (CSV/JSON/Excel) | 双版 | — |
| `--title` | — | 图表标题 | 双版 | 自动 |
| `--subtitle` | — | 图表副标题 | 双版 | — |
| `--theme` | `-s` | 视觉主题 | 双版 | `dark` |
| `--output` | `-o` | 输出文件路径 | 双版 | `~/charts/{type}_{时间}.png` |
| `--width` | — | 图表宽度(英寸) | 双版 | 12 |
| `--height` | — | 图表高度(英寸) | 双版 | 7 |
| `--x` | — | X轴列名 | 双版 | 首列 |
| `--y` | — | Y轴列名(逗号分隔) | 双版 | 后续列 |
| `--values` | — | 直接输入数据 `k:v,k:v` | 双版 | — |
| `--header` | — | CSV表头行号 | 双版 | 0 |
| `--index_col` | — | 索引列名/序号 | 双版 | — |
| `--interactive` | — | 生成交互式HTML | 双版 | 否 |
| `--show` | — | 显示图表窗口 | 双版 | 否 |
| `--list` | — | 列出所有图表类型 | 双版 | — |
| `--batch` | — | **🤖小酷** 批量生成所有类型 | 🤖 | 否 |
| `--skip-types` | — | **🤖小酷** 批量模式下跳过指定类型 | 🤖 | — |
| `--meta` | — | **🤖小酷** 保存元数据JSON侧边栏 | 🤖 | True |
| `--debug` | — | **🤖小酷** 调试模式 | 🤖 | 否 |
| `--diagnose` | — | **🦞小虾** 数据诊断模式 | 🦞 | 否 |
| `--json` | — | **🦞小虾** 输出JSON元数据 | 🦞 | 否 |
| `--quiet` | — | **🦞小虾** 静默模式 | 🦞 | 否 |

### CLI退出码

| 退出码 | 含义 | 说明 | 来源 |
|:-----|:-----|:------|:----|
| `0` | ✅ 成功 | 图表正常生成 | 🦞小虾 |
| `1` | ⚠️ 数据警告 | 图表生成但有数据质量问题 | 🦞小虾 |
| `2` | ❌ 数据错误 | 数据无效或配置错误导致失败 | 🦞小虾 |

---

## 🆕 v2.0 融合作品新特性

### 🩺 数据诊断功能 (来自小虾🦞)

```bash
# 完整诊断报告
python3 chart_master.py --diagnose --data sales.csv

# 输出JSON报告（可被其他工具消费）
python3 chart_master.py --diagnose --data sales.csv --json

# 管道集成示例
python3 chart_master.py --diagnose --data sales.csv --json | jq '.warnings'
```

诊断报告包含：
- **维度分析**: 行数、列数、数据类型
- **完整性**: 空值统计、空值百分比
- **分布特征**: 最小值、最大值、均值、标准差
- **相关性提示**: 强相关性(|r|>0.7)自动标注
- **异常检测**: IQR方法识别离群值
- **JSON输出**: 机器可读，可集成到数据管道

### 🚀 批量生成模式 (来自小酷🤖)

```bash
# 一次性生成全部14种图表
python3 chart_master.py --batch --data sales.csv --title "年度分析" --theme dark

# 跳过特定类型
python3 chart_master.py --batch --data multi.csv --title "分析" --skip-types kline heatmap
```

### 📋 自动元数据记录 (来自小酷🤖)

每张图表自动生成对应的 `.meta.json` 文件，包含：
- 图表类型与名称
- 主题与标题
- 数据维度 (rows × cols)
- 生成时间戳
- 生成器版本

### 🔒 数据校验与错误处理 (双版融合)

- 空DataFrame检测 → 友好提示退出
- 数值列类型检查 → 明确错误信息
- NaN值自动清理（含提示）
- 最小行数要求（各图表类型不同）
- 中文列名自动映射（K线图：开盘→Open）
- IQR异常值检测
- 无穷值/全空值检查

---

## 📁 文件结构

```
~/.hermes/skills/data-visualization/
├── 📄 SKILL.md                              # 本文档 (v2.0 融合作品)
├── 📁 scripts/
│   ├── 🐍 chart_master.py                  # 主引擎 v2.0 (2078行，14种图表)
│   ├── 🐍 style_config.py                  # 统一风格配置 v2.0 (4主题×12色)
│   ├── 🐍 generate_all_demo.py             # 全类型演示生成器 v2.0
│   └── 🐍 test_chart_master.py             # 完整测试套件 (54项)
├── 📁 fonts/
│   └── 🅰️ NotoSansCJKsc-Regular.otf       # 中文字体
```

---

## 🔧 依赖安装

```bash
pip install pandas numpy matplotlib mplfinance plotly seaborn openpyxl
```

中文字体（首次使用时自动检测）：
```bash
mkdir -p ~/.fonts
# 自动下载 Noto Sans CJK
python3 -c "
import urllib.request
url='https://cdn.jsdelivr.net/gh/notofonts/noto-cjk@main/Sans/OTF/SimplifiedChinese/NotoSansCJKsc-Regular.otf'
urllib.request.urlretrieve(url, '~/.fonts/NotoSansCJKsc-Regular.otf')
"
fc-cache -f ~/.fonts/
```

---

## 🧪 运行测试

```bash
cd ~/.hermes/skills/data-visualization/scripts/
python3 -m pytest test_chart_master.py -v
```

预期输出：**54+ passed**，覆盖数据校验、14种图表、4种主题、输出元数据、边界条件。

---

## ✅ 验证运行

生成全部14种图表 × 4种主题的完整演示套件：

```bash
cd ~/.hermes/skills/data-visualization/scripts/
python3 generate_all_demo.py
```

输出：`~/charts/demo/` 目录下 **56张图表**（14类型 × 4主题）+ 元数据JSON。

---

## 🦞🤖 v2.0 融合改进日志

| # | 来源 | 类别 | 改进内容 |
|:-:|:----|:----|:---------|
| 1 | 🦞 | 🩺 **数据诊断** | `--diagnose` 数据质量分析、异常检测、相关性提示 |
| 2 | 🦞 | 🔗 **CLI管道** | `--json` JSON元数据输出、`--quiet` 静默模式 |
| 3 | 🦞 | 🔒 **退出码** | 标准化 `EXIT_SUCCESS/EXIT_DATA_WARN/EXIT_DATA_ERROR` |
| 4 | 🦞 | 🛡️ **安全函数** | `safe_get_column`, `safe_get_y_cols`, `safe_x_data` |
| 5 | 🦞 | 📊 **数值格式化** | `format_metric()` 智能数值格式化 (万/千/M) |
| 6 | 🦞 | 🎨 **样式增强** | `style_legend()`, `annotate_barh()` 统一样式助手 |
| 7 | 🦞 | 🐛 **Bug修复** | 多处边界防护：空生成器max()、单列DataFrame、零除等 |
| 8 | 🤖 | 🚀 **批量生成** | `--batch` 一次性生成全部14种图表类型 |
| 9 | 🤖 | 📋 **元数据侧边栏** | 每张图表自动 `.meta.json` + `build_meta()` |
| 10 | 🤖 | 🎯 **Args类API** | 便捷程序化调用接口 |
| 11 | 🤖 | 🧪 **完整测试** | 54项单元测试覆盖所有图表、主题和边界 |
| 12 | 🤖 | 🎨 **主题增强** | 每主题12色、per-theme colormap |
| 13 | 🤖 | 📊 **图表增强** | 饼图过滤非正值、雷达图最小3类别检查 |
| 14 | 🍓 | 🔄 **融合** | 双版合并保留所有功能，零阉割 |

---

## ⚠️ 交付规范（重要！）

当在飞书/聊天群中向用户展示图表时，必须遵守以下规则：

| ❌ 禁止 | ✅ 正确做法 |
|:--------|:-----------|
| 发送HTML文件 | 输出 **PNG图片**（`--output ~/charts/xxx.png`） |
| 仅贴代码/SKILL.md | 通过 `MEDIA:/path/to/img.png` 发送图片 |
| 仅文字描述数据 | 图片 + 简短数据摘要（表格+emoji） |
| 一次只发一张 | 批量生成一次性发送 |

**正确示例：**
```python
# 1. 生成PNG
python3 chart_master.py --type dashboard --values "..." --output ~/charts/dashboard.png
# 2. 用send_message发图
send_message message="MEDIA:/home/dministrator/charts/dashboard.png\\n📊 数据摘要：..."
```

## 🔗 配套技能矩阵

本技能是可视化体系的核心，配套以下专门技能：

| 需要 | 使用技能 | 输出 |
|:----|:--------|:-----|
| 🖼️ **单张图表（聊天群发送）** | **chart-master**（本技能） | PNG图片 |
| 🌐 **交互式HTML图表** | chart-master `--interactive` | HTML（可下载） |
| 🖥️ **静态大屏看板** | `dashboard-templates` | PNG看板（10种模板） |
| 🔄 **动态完整交互看板** | `dashboard-live` | HTML（图表联动+排序+搜索） |

> **查询路径**：`~/.hermes/skills/data-visualization/{chart-master, dashboard-templates, dashboard-live}/`

## 📊 与项目数据对接

### 量化系统数据生成图表

```bash
# 生成A股当日评分排行柱状图
python3 chart_master.py --type barh \
  --data ~/quant-trading/data/daily/a_stocks_20260513.csv \
  --x "股票名称" --y "综合评分" \
  --title "A股综合评分 TOP30" --theme dark
```

### Shopee台账数据生成图表

```bash
# 各站点月度销售趋势
python3 chart_master.py --type line \
  --data ~/copywriting/跨境电商/台账/sales.csv \
  --x "日期" --y "销售额" --title "Shopee各站点销售趋势" --theme light
```

### NouFin财务数据

```bash
# 利润拆解瀑布图
python3 chart_master.py --type waterfall \
  --data ~/copywriting/NouFin跨境财税通/data/trial_balance.csv \
  --x "科目" --y "金额" --title "NouFin利润构成拆解" --theme financial
```
