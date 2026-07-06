---
name: quant-trading-system
description: "全自动量化交易工具系统 — A股技术分析 → 策略评分 → 信号推送"
---

# 📊 量化交易系统 (Quant Trading System)

全自动量化交易工具，覆盖 A 股市场，支持技术指标计算、选股策略、信号推送。

## 系统位置

```
📁 ~/.hermes/scripts/quant-trading/
├── main.py              # 主入口
├── indicators/          # 技术指标 (MA/MACD/RSI/KDJ/BOLL/成交量)
├── strategies/          # 策略引擎 (多因子选股+形态识别)
├── signals/             # 信号扫描器
├── backtest/            # 回测验证
├── data/daily/          # 日频数据缓存
├── charts/              # K线图表
└── scripts/             # 辅助脚本
```

## 使用方式

```bash
cd ~/.hermes/scripts/quant-trading

# 全市场扫描 → 输出买卖信号
python3 main.py --scan

# 策略回测
python3 main.py --backtest

# 每日完整流程 (采集+分析+扫描+推送)
python3 main.py --daily

# 推送日报到项目群
python3 main.py --report

# 系统状态
python3 main.py --status
```

## 依赖

```bash
pip install pandas numpy matplotlib ta plotly scipy requests
# 或使用清华镜像加速
pip install -i https://pypi.tuna.tsinghua.edu.cn/simple/ pandas numpy matplotlib ta plotly scipy
```

## 优化待办

详见项目群讨论: A-E 五个方向 + 六个问题点
- A: 扩大股票池 (A股100+、港股通、美股ETF)
- B: 配置 cron 定时任务
- C: 增加策略 (突破/资金流向/龙虎榜)
- D: 补全数据源
- E: 自动日报推送
