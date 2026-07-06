---
name: excel-template-filler
description: "Excel模板数据填充技能 — 将JSON/CSV数据按YAML映射配置自动填入Excel模板的指定位置。支持.xls和.xlsx双格式，支持三大表（资产负债表/利润表/现金流量表）自动计算与平衡校验，支持公式注入。用于「把数据填入Excel模板」「按格式生成财务报表」「批量填写Excel」等场景。"
version: 1.0.2
author: "National Skill Team + 三Agent协作"
tags: [excel, template, fill, financial-report, office-automation]
compatibility:
  - hermes-agent
  - openclaw
  - claude-code
openclaw:
  requires:
    bins: [python3]
    python_packages: [openpyxl, pandas, xlrd, xlutils, pyyaml]
  capabilities:
    - excel-template-fill
    - financial-report
  categories:
    - office
    - finance
    - template
  platforms:
    - linux
    - darwin
    - win32
hermes:
  triggers:
    - Excel填充
    - 财务报表
    - 模板填写
    - 数据填入Excel
    - 生成报表
  toolsets:
    - terminal
    - file
claude-code:
  triggers:
    - excel template fill
    - fill excel template
    - generate financial report
    - template filler
---
# 📊 Excel Template Filler v1.0.0

**把数据按模板映射自动填入Excel的对应位置**

在项目三（工商税务档管理系统）实践中诞生，现提炼为通用技能。支持任意Excel模板 + YAML映射配置。

---

## 📋 使用场景

| 场景 | 说明 | 示例 |
|:----|:-----|:-----|
| 财务报表 | 把营业数据填入标准三大表模板 | 年报/月季报利润表 |
| 批量模板填写 | 把多组数据填入同一模板 | 多店铺月报 |
| 数据导出到Excel | 把JSON/CSV数据按格式导出 | 订单明细导出 |

---

## 🏗️ 架构

```
excel-template-filler/
├── SKILL.md                          ← 本文件
├── scripts/
│   ├── excel_template_filler_core.py ← ★ 核心引擎 (1119行)
│   │    自动检测xls/xlsx双格式
│   │    YAML驱动配置
│   │    公式注入 + 自动重算
│   │    多数据源(JSON/CSV/Dict)
│   │    三大表自动计算函数
│   │
│   ├── template_config.yaml          ← 模板映射配置（共享锚点）
│   └── example_usage.py             ← 完整使用示例
├── references/
│   └── project3_integration.md       ← 项目三集成说明
```

---

## 🚀 快速使用

### 方式1：用已有配置和JSON数据

```bash
# 直接使用项目三的模板和配置
cd copywriting/工商税务档管理系统

# 生成年报
python3 scripts/excel_template_filler.py \
  --config scripts/template_config.yaml \
  --type 年报 \
  --data data/年度财务数据.json \
  --output output/年报输出.xls

# 生成月季报
python3 scripts/excel_template_filler.py \
  --config scripts/template_config.yaml \
  --type 月季报 \
  --data data/季度财务数据.json \
  --output output/月季报输出.xls
```

### 方式2：用核心引擎代码（编程调用）

```python
from excel_template_filler_core import (
    ExcelTemplateFillerEngine,
    calc_balance_sheet,
    calc_profit_statement,
    calc_cashflow,
    calc_all,
)
from excel_template_filler import ExcelTemplateFiller

# 方式A: 通用填充器
filler = ExcelTemplateFiller(config_path="template_config.yaml")
filler.fill("年报", data_dict, "output.xls")

# 方式B: 带自动计算
engine = ExcelTemplateFillerEngine(config_path="template_config.yaml")
engine.fill("年报", data_dict, "output.xls",
            extra_calc_func=calc_all)
```

### 方式3：Python类直接使用

```python
from excel_template_filler import ExcelTemplateFiller

filler = ExcelTemplateFiller(
    template_path="模板文件.xls",
    config_path="template_config.yaml"
)
filler.fill("年报", data_dict, "output.xls")
```

---

## ⚙️ YAML配置格式

```yaml
templates:
  年报: "path/to/年报模板.xls"
  月季报: "path/to/月季报模板.xls"

mappings:
  年报:
    header:
      fields:
        - {data_key: 纳税人名称, row: 2, col: 2}
        - {data_key: 纳税人识别号, row: 3, col: 2}
        - {data_key: 所属期起, row: 2, col: 5}
        - {data_key: 所属期止, row: 3, col: 5}
    sections:
      - data_section: 资产负债表
        sheet: 资产负债表
        row_map:
          货币资金: 6
          短期投资: 7
          应收账款: 9
          ...
        columns:
          期末余额: 3
          年初余额: 4
        column_sets:
          - match: [短期借款, 应付票据, ...]
            columns:
              期末余额: 7
              年初余额: 8
      - data_section: 利润表
        sheet: 利润表_年
        row_map:
          营业收入: 4
          营业成本: 5
          ...
```

---

## 🧮 自动计算功能

| 函数 | 说明 | 校验 |
|:-----|:------|:----:|
| `calc_balance_sheet()` | 资产负债表：流动资产/非流动资产/资产合计/负债/权益合计 | 资产=负债+权益 |
| `calc_profit_statement()` | 利润表：营业利润/利润总额/净利润 | 逐级验算 |
| `calc_cashflow()` | 现金流量表：经营/投资/筹资净额+期末余额 | 勾稽关系 |
| `calc_all()` | 一键执行三大表全部计算 + 平衡校验 | 全部通过 |

---

## 📂 项目三集成

本技能最初为项目三（工商税务档管理系统）开发：

- **项目路径**: `copywriting/工商税务档管理系统/`
- **原有脚本**: `scripts/fill_financial_report.py`（482行 → 重构后319行）
- **通用模块**: `scripts/excel_template_filler.py`（371行）
- **映射配置**: `scripts/template_config.yaml`（228行）
- **核心引擎**: `shared-skills/skills/excel-template-filler/scripts/excel_template_filler_core.py`（1119行）

### 原有的脚本用法不变

```bash
# 完全兼容旧版用法
python3 scripts/fill_financial_report.py --type 年报 --data data.json
```

---

## ✅ 验证

- [x] xls模板填充（xlrd+xlutils，保留格式）
- [x] xlsx模板填充（openpyxl，支持公式）
- [x] 资产负债表平衡校验
- [x] YAML映射配置
- [x] JSON/CSV/Python字典三种数据源
- [x] 公式自动注入（`=SUM()`等）
- [x] CLI命令行调用
- [x] Python API编程调用
- [x] **🚨 `xlutils.copy` 样式保留验证**（详见 pitfalls）：生成后必须用 `xlrd(formatting_info=True)` 验证所有数据单元格的 `pattern_colour_index == 22`（gray25），而非 64（白底）

---

## 📐 模板填写核心规则（项目三专用）

### 规则1：🟫 浅灰色格子**标签**保持不变
浅灰色背景（Gray 25%）的**标签文字**和**行次号**保持原样不修改。
整个模板内容、**黑色表框**等格式永远保留不改变。

### 规则2：📥 数据格使用模板样式，不得覆盖背景色

**关键（2026-05-12 Bug修复）**：`xlutils.copy` + `ws.write(row, col, value)` 会**覆盖**模板单元格的格式（背景色、边框）。

✅ **正确做法**：定义 `xlwt` 样式匹配模板，传入 `ws.write()`：
```python
DATA_STYLE = xlwt.easyxf(
    'pattern: pattern solid, fore_colour gray25;'
    ' font: height 200;'
    ' alignment: horiz right, vert centre;'
    ' borders: left thin, right thin, top thin, bottom thin;'
)
ws.write(row, col, value, DATA_STYLE)  # 保留 gray25 背景
```
❌ **错误做法**：`ws.write(row, col, value)` — 丢失模板样式，变白底。

数据插入位置：
- **资产负债表** → C3(期末余额)/C4(年初余额) 资产端，C7(期末余额)/C8(年初余额) 负债端
- **利润表_月季报** → C3(本期金额)/C4(本年累计金额)
- **利润表_年** → C3(本年累计金额)/C4(上年金额)
- **现金流量表_月季报** → C3(本期金额)/C4(本年累计金额)
- **现金流量表_年** → C3(本年累计金额)/C4(上年金额)

### 规则3（修正）：🟫 浅灰色合计格由财务计算自动更新
浅灰色格子内当前的 **0.0** 不是固定不变的。
当白色数据格有数据后，根据财务计算（`financial-calculation` 技能）自动更新合计行的数值。
即：**标签文字不动，合计数值根据计算自动更新**。

### 规则4：累计金额接力计算
- 当「本年累计金额」列已填写数据后，后续计算**以该累计数据为基础进行增/减**
- **本期金额** = 当期新增数据
- **本年累计金额（新）** = **本年累计金额（旧）** + **本期金额**
- 若数据需修正减少，则从累计金额中扣减（加负数）
- 年报「上年金额」= 上一年度的本年累计金额（新店填0）

### 规则5：数据统计→技能查找→填入表格
1. 先对提供的原始数据**根据表格的表头含义进行统计分析/分类汇总**
2. 通过 `financial-calculation` 技能按《小企业会计准则》计算方式统计计算
3. 然后通过 `excel-template-filler` 技能将统计后的数据填入正确的格子（白格和灰合计格）

## 📋 报表类型列结构差异（小企业会计准则）

月季报与年报的利润表/现金流量表**列结构不同**，填充时注意：

| 报表类型 | 利润表列 | 现金流量表列 |
|:---------|:---------|:------------|
| **月季报** | C3=本期金额, C4=本年累计金额 | C3=本期金额, C4=本年累计金额 |
| **年报** | C3=本年累计金额, C4=上年金额 | C3=本年累计金额, C4=上年金额 |

**资产负债表**两类型共用同一列结构：C3=期末余额, C4=年初余额（左列）；C7=期末余额, C8=年初余额（右列）。

**年报生成规则**（规则4-累计接力）：
- **本年累计金额** = 全年汇总（月季报各期本期金额之和）
- **上年金额** = 上一年度的本年累计金额（新店填0）

## ⚖️ 资产负债表平衡技巧

资产 = 负债 + 所有者权益 必须恒等。以下技巧确保平衡：

### 方法：用「货币资金」作为平衡插值

```python
# 1. 先确定所有负债和权益项
total_liab_equity = (
    应付账款 + 应付职工薪酬 + 应交税费 + 
    实收资本 + 未分配利润
)
# 2. 确定非现金资产
non_cash_assets = 存货 + 固定资产账面价值 + 其他资产
# 3. 货币资金 = 负债+权益 - 非现金资产
货币资金 = total_liab_equity - non_cash_assets
```

**典型配置**（虾皮宠物用品店案例）：
| 项目 | 期末余额 | 说明 |
|:-----|:--------:|:-----|
| 货币资金 | = 负债+权益 - 存货 - 固定资产 | 平衡插值 |
| 存货 | 成本×30% | 库存估值 |
| 固定资产账面价值 | 18,000 | 原价20,000-折旧2,000 |
| 应付账款 | 15,000 | 未结货款 |
| 实收资本 | 53,700 | 初始投资 |
| 未分配利润 | 净利润 | 留存收益 |

## 🔗 非标准数据→标准财务报表映射

当源数据不是标准科目（如电商平台数据），按以下规则映射：

| 电商数据 | 标准科目 | 映射说明 |
|:---------|:---------|:---------|
| 营业额/销售额 | 营业收入 | 主营业务收入 |
| 商品成本 | 营业成本 | 进货/生产成本 |
| 物流费 | 销售费用 | 物流属于销售环节费用 |
| 平台佣金 | 销售费用 | 佣金属于销售费用 |
| 广告费 | 销售费用（广告费和业务宣传费） | — |
| 净利润 | = 营业利润 - 所得税 | 如无所得税则=营业利润 |

**典型利润表结构（电商简化版）**：
```
营业收入 = 营业额
- 营业成本 = 商品成本
- 销售费用 = 物流费 + 平台佣金 + 广告费
- 税金及附加 = 0（如无）
- 管理费用 = 0（如无）
- 财务费用 = 0（如无）
+ 投资收益 = 0
= 营业利润 = 净利润（若无所得税）
```

## 🔍 新模板分析流程

拿到陌生Excel模板时，按以下步骤分析颜色结构：

```python
# 1. 用xlrd读取模板（formatting_info=True）
wb = xlrd.open_workbook("模板.xls", formatting_info=True)

# 2. 检查每个cell的background
for r in range(sh.nrows):
    for c in range(sh.ncols):
        xf_idx = sh.cell_xf_index(r, c)
        xf = wb.xf_list[xf_idx]
        bg = xf.background
        pc = bg.pattern_colour_index  # 前景色索引
        fp = bg.fill_pattern           # 填充模式
        # pc == 22  → gray25 (xlwt named 'gray25')
        # pc == 64  → 无色/默认（可能是空白格或未设填充）
        # fp == 1   → 实心填充
        
# 3. 分析逻辑
#    - 标准模板：所有有内容的单元格（除B1标题外）都用 gray25 背景
#    - 填充器写入数据时必须保持 gray25 背景（用 DATA_STYLE 样式）
```

**常见灰格位置**：
- 表头行（纳税人名称、所属期等标签）
- 项目名称+行次列（如「货币资金 | 1」）
- 「合计」/「净额」等汇总行的数据列

## ⚠️ 注意事项

1. **xls格式**使用xlrd 1.2.0，需固定版本（`pip install xlrd==1.2.0`）
2. **xlsx格式**建议用openpyxl，公式需recalc后才可见值
3. **映射配置**可通过YAML锚点(`&`)和别名(`*`)减少重复
4. **新模板适配**只需改`template_config.yaml`，无需改Python代码
5. **资产负债表平衡** — 从简化数据构建时，将`货币资金`作为平衡项：`货币资金 = 负债和权益合计 - 存货 - 固定资产`。详见 `references/balance-sheet-balancing.md`
6. **模板颜色修改** — 使用xlrd+xlutils读取格式化信息，将`fill_pattern==1且pattern_colour_index!=64`的单元格改为统一浅灰色(`gray25`)。详见 `references/template-color-management.md`
7. **🚨 资产负债表右侧行号偏移** — 资产负债表是左右并列表格，左侧的固定资产区域（固定资产原价~固定资产清理，共6行）**没有对应的右侧行**，因此右侧负债+权益的起始行号 = 左侧对应行号 + 6。例如左侧"存货"Row 14 → 右侧"短期借款"Row 14（同号）；左侧"固定资产清理"Row 29右侧无条目 → 左侧"生产性生物资产"Row 30 → 右侧"实收资本"Row 30+偏移6=Row 36 ❌ → 正确为Row 31。**验证方法**：在配置中设行号后，生成一个填有测试数据的报表，检查科目文字是否对齐到正确的行。
