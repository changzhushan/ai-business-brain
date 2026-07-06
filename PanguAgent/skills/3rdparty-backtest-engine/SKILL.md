---
name: "backtest-engine — 策略回测引擎"
description: "对交易策略进行历史数据回测，模拟策略在历史行情中的表现，计算夏普比率、最大回撤、年化收益率、胜率等关键绩效指标，支持多品种、多周期、参数优化和过拟合检测。"
version: "1.1.0"
tags:
  - backtest
  - strategy
  - backtesting
  - performance
  - sharpe-ratio
  - drawdown
  - optimization
  - finance
  - quantitative
---

# backtest-engine — 策略回测引擎

## 概述

策略回测引擎是量化投资的核心工具之一。通过在历史市场数据上模拟交易策略的执行过程，评估策略的有效性和稳健性，为实盘交易提供数据支撑。本引擎支持股票、期货、加密货币、外汇等多种资产类别的回测。

## 核心功能

1. **历史回测** — 在指定历史时间段内模拟策略交易
2. **绩效指标计算** — 自动计算夏普比率、最大回撤、年化收益率、胜率、盈亏比等
3. **参数优化** — 网格搜索/随机搜索/贝叶斯优化策略参数
4. **多品种回测** — 同时回测多个标的的组合策略
5. **多时间框架** — 支持 tick、秒、分钟、日、周等多粒度数据
6. **过拟合检测** — 提供交叉验证和样本外测试以检测过拟合
7. **交易成本模拟** — 支持佣金、滑点、印花税等交易成本
8. **可视化报告** — 生成净值曲线、回撤曲线、月度收益热力图等

## 参数配置

### 回测参数

| 参数 | 类型 | 必填 | 默认值 | 说明 |
|------|------|------|--------|------|
| `start_date` | string | 是 | — | 回测开始日期，格式 `YYYY-MM-DD` |
| `end_date` | string | 是 | — | 回测结束日期，格式 `YYYY-MM-DD` |
| `symbols` | string[] | 是 | — | 回测标的列表 |
| `initial_capital` | number | 否 | `100000` | 初始资金（以计价货币计） |
| `commission` | number | 否 | `0.001` | 佣金费率（千分之一） |
| `slippage` | number | 否 | `0.001` | 滑点率（千分之一） |
| `slippage_type` | string | 否 | `"fixed"` | 滑点类型: `fixed`, `percentage`, `volume_based` |
| `tax_rate` | number | 否 | `0.0` | 印花税率 |
| `data_frequency` | string | 否 | `"1d"` | 数据粒度: `tick`, `1m`, `5m`, `15m`, `30m`, `1h`, `4h`, `1d` |
| `margin_ratio` | number | 否 | `1.0` | 杠杆比例（1.0 = 无杠杆，期货专属） |
| `benchmark` | string | 否 | `null` | 基准指数，如 `"BTC/USDT"`, `"^GSPC"`（用于计算 Alpha/Beta） |

### 策略参数

| 参数 | 类型 | 必填 | 默认值 | 说明 |
|------|------|------|--------|------|
| `strategy_file` | string | 是 | — | 策略文件路径（Python 或 YAML 格式） |
| `strategy_params` | object | 否 | `{}` | 策略参数，可通过优化自动调优 |
| `position_size` | number|string | 否 | `"100%"` | 仓位大小：百分比或固定金额 |
| `max_positions` | number | 否 | `10` | 最大同时持仓数 |
| `stop_loss` | number | 否 | `0.0` | 止损比例（0 = 不设止损） |
| `take_profit` | number | 否 | `0.0` | 止盈比例（0 = 不设止盈） |

### 策略示例（Python）

```python
from hermes_skills.backtest import Strategy, Signal

class MovingAverageCross(Strategy):
    def __init__(self, fast_period=10, slow_period=30):
        super().__init__()
        self.fast_period = fast_period
        self.slow_period = slow_period
    
    def on_bar(self, bar, context):
        fast_ma = self.ma(bar.close, self.fast_period)
        slow_ma = self.ma(bar.close, self.slow_period)
        
        # 金叉买入
        if fast_ma[-2] <= slow_ma[-2] and fast_ma[-1] > slow_ma[-1]:
            self.buy(size=1.0, reason="golden_cross")
        # 死叉卖出
        elif fast_ma[-2] >= slow_ma[-2] and fast_ma[-1] < slow_ma[-1]:
            self.sell(size=1.0, reason="death_cross")
```

### 策略示例（YAML）

```yaml
strategy:
  name: "DualThrust"
  params:
    k1: 0.7
    k2: 0.7
    
  entry_rules:
    - condition: "close > high[-1] + k1 * (high[-1] - low[-1])"
      action: "buy"
    - condition: "close < low[-1] - k2 * (high[-1] - low[-1])"
      action: "sell_short"
      
  exit_rules:
    - condition: "position_pnl < -0.02"
      action: "close_all"
      reason: "stop_loss"
```

## 回测报告指标

| 指标 | 说明 | 理想值 |
|------|------|--------|
| **Total Return** | 总收益率 | > 基准 |
| **Annualized Return** | 年化收益率 | > 10% |
| **Annualized Volatility** | 年化波动率 | 越低越好 |
| **Sharpe Ratio** | 夏普比率（无风险收益 = 0） | > 1.5 优秀，> 1.0 良好 |
| **Sortino Ratio** | 索提诺比率（只考虑下行波动） | > 2.0 优秀 |
| **Max Drawdown** | 最大回撤 | < 20% |
| **Calmar Ratio** | 年化收益 / 最大回撤 | > 2.0 |
| **Win Rate** | 胜率 | > 40% |
| **Profit Factor** | 盈亏比（总盈利 / 总亏损） | > 1.5 |
| **Alpha** | 超额收益 | > 0 |
| **Beta** | 市场相关性 | 视策略而定 |
| **Number of Trades** | 交易次数 | > 30（统计显著性） |

## 使用示例

### 基础回测

```yaml
backtest:
  start_date: "2023-01-01"
  end_date: "2024-12-31"
  symbols: ["BTC/USDT", "ETH/USDT"]
  initial_capital: 100000
  commission: 0.001
  slippage: 0.001
  strategy_file: "./strategies/ma_cross.py"
  strategy_params:
    fast_period: 10
    slow_period: 30
  benchmark: "BTC/USDT"
```

### 参数优化

```yaml
optimization:
  enabled: true
  method: "bayesian"      # grid | random | bayesian
  max_trials: 200
  objective: "sharpe_ratio"  # 优化目标
  params:
    fast_period:
      min: 5
      max: 50
      step: 5
    slow_period:
      min: 20
      max: 200
      step: 10
  validation:
    method: "walk_forward"
    windows: 4
    test_size: 0.2
```

## 注意事项

1. **前视偏差** — 确保策略在回测时只使用当时可用的数据，避免使用未来信息
2. **过拟合** — 参数优化后务必进行样本外测试和交叉验证，避免过拟合历史数据
3. **幸存者偏差** — 使用包含已退市/淘汰标的的数据集，避免仅依赖"幸存者"数据
4. **交易成本** — 务必设置合理的佣金和滑点，低估成本会高估策略表现
5. **流动性限制** — 回测假设按市价单成交，实际交易中流动性不足时会产生较大滑点
6. **数据质量** — 确保历史数据完整且准确，缺失数据或除权未复权都会影响结果
7. **路径依赖性** — 无法完美模拟市场冲击和订单簿动态，大额交易的回测准确性较低
8. **市场环境变化** — 过去的市场规律未必适用于未来，需要定期验证策略的有效性
