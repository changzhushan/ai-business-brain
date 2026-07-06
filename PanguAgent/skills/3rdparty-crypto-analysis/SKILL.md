---
name: "crypto-analysis — 加密货币分析"
description: "专注于加密货币市场的专业分析工具，涵盖技术指标分析、链上数据解析、资金流向追踪、市场情绪监测、交易所数据分析等功能。支持 BTC、ETH 等主流币种及 DeFi 代币的全面分析。"
version: "1.0.0"
tags:
  - cryptocurrency
  - blockchain
  - defi
  - technical-analysis
  - on-chain
  - market-sentiment
  - altcoin
  - bitcoin
  - ethereum
  - finance
---

# crypto-analysis — 加密货币分析

## 概述

加密货币市场具有 7x24 小时交易、高波动性、链上数据透明等特点。本技能提供针对加密资产的专业分析能力，包括传统技术指标分析、链上数据分析、资金流向追踪、市场情绪量化以及 DeFi 协议数据分析，帮助用户做出更明智的交易和投资决策。

## 核心功能

1. **技术指标分析** — K线图、均线系统、MACD、RSI、布林带、斐波那契回撤等
2. **链上数据分析** — 活跃地址数、链上交易量、Gas 费、持币地址分布、巨鲸动向
3. **资金流向追踪** — 交易所流入/流出、稳定币流向、跨链桥资金流动
4. **市场情绪分析** — 贪婪恐惧指数、社交媒体热度、多空比、未平仓合约
5. **DeFi 数据分析** — TVL、协议收入、代币抵押率、借贷利率
6. **Meme 币/空投分析** — 合约安全性、持币地址分散度、流动性深度

## 参数配置

### 分析参数

| 参数 | 类型 | 必填 | 默认值 | 说明 |
|------|------|------|--------|------|
| `symbol` | string | 是 | — | 交易对或币种，如 `"BTC/USDT"`, `"ETH"`, `"SOL"` |
| `exchange` | string | 否 | `"binance"` | 数据源交易所，如 `binance`, `okx`, `coinbase`, `kraken` |
| `timeframe` | string | 否 | `"1d"` | 时间周期：`1m`, `5m`, `15m`, `30m`, `1h`, `4h`, `1d`, `1w` |
| `limit` | number | 否 | `100` | 返回数据条数 |
| `include_onchain` | boolean | 否 | `false` | 是否包含链上数据 |
| `include_sentiment` | boolean | 否 | `false` | 是否包含市场情绪数据 |

### 技术指标参数

| 参数 | 类型 | 必填 | 默认值 | 说明 |
|------|------|------|--------|------|
| `indicators` | string[] | 否 | `["ma", "rsi", "macd"]` | 需要计算的指标列表 |
| `ma_periods` | number[] | 否 | `[7, 25, 99]` | 移动均线周期 |
| `rsi_period` | number | 否 | `14` | RSI 计算周期 |
| `macd_fast` | number | 否 | `12` | MACD 快线周期 |
| `macd_slow` | number | 否 | `26` | MACD 慢线周期 |
| `macd_signal` | number | 否 | `9` | MACD 信号线周期 |
| `boll_period` | number | 否 | `20` | 布林带周期 |
| `boll_std` | number | 否 | `2` | 布林带标准差倍数 |

## 输出格式

### 技术指标输出

```json
{
  "symbol": "BTC/USDT",
  "timeframe": "1d",
  "current_price": 67500.00,
  "indicators": {
    "ma_7": 65200.00,
    "ma_25": 63800.00,
    "ma_99": 54200.00,
    "rsi_14": 58.5,
    "macd": {
      "macd_line": 850.5,
      "signal_line": 720.3,
      "histogram": 130.2,
      "crossover": "bullish"
    },
    "bollinger_bands": {
      "upper": 72500.00,
      "middle": 67000.00,
      "lower": 61500.00,
      "bandwidth": 0.16
    }
  },
  "signals": {
    "trend": "bullish",
    "momentum": "neutral",
    "volatility": "moderate"
  }
}
```

### 链上数据输出

```json
{
  "onchain": {
    "active_addresses_24h": 850000,
    "active_addresses_change_7d": 0.12,
    "transaction_count_24h": 380000,
    "avg_transaction_fee": 2.5,
    "avg_gas_price": 35,
    "exchange_netflow_24h": -12500,
    "whale_transactions_24h": 85,
    "top_10_concentration": 0.085,
    "staked_supply_ratio": 0.28,
    "mcap_to_realized_cap": {
      "ratio": 2.4,
      "interpretation": "slightly_overvalued"
    }
  }
}
```

### 市场情绪输出

```json
{
  "sentiment": {
    "fear_greed_index": 62,
    "fear_greed_label": "greed",
    "social_volume_24h": 125000,
    "social_sentiment": "positive",
    "long_short_ratio": 1.15,
    "open_interest_24h_change": 0.08,
    "funding_rate": 0.005,
    "dominance": {
      "btc_dominance": 54.2,
      "eth_dominance": 17.8
    }
  }
}
```

## 使用示例

### 示例 1：BTC 技术分析

```yaml
analysis:
  symbol: "BTC/USDT"
  exchange: "binance"
  timeframe: "1d"
  limit: 200
  indicators:
    - "ma"
    - "rsi"
    - "macd"
    - "boll"
  ma_periods: [7, 25, 99]
```

### 示例 2：ETH 全面分析（含链上+情绪）

```yaml
analysis:
  symbol: "ETH"
  timeframe: "4h"
  limit: 100
  include_onchain: true
  include_sentiment: true
  indicators:
    - "ma"
    - "rsi"
    - "macd"
    - "fibonacci"
```

### 示例 3：检测巨鲸活动

```yaml
whale_watch:
  symbol: "PEPE"
  min_transaction_usd: 100000
  timeframe: "1h"
  alert_on_accumulation: true
  alert_on_distribution: true
  channels: ["feishu"]
```

## 注意事项

1. **数据延迟** — 交易所 API 数据存在 0.1-3 秒的延迟，策略交易需考虑此因素
2. **多重数据源** — 同一币种在不同交易所存在价差，分析时需指定数据源
3. **链上数据滞后** — 链上数据通常有 5-30 分钟延迟（取决于区块确认时间）
4. **稳定币锚定风险** — USDT/USDC 等稳定币分析需关注其储备金状况和脱锚风险
5. **Meme 币特殊风险** — 高波动、低流动性、存在 Rug Pull 风险，建议额外检查合约安全
6. **资金费率异常** — 永续合约资金费率持续异常可能预示市场的极端情绪
7. **数据 API 限额** — 免费 API 通常有调用频率限制，请合理规划请求间隔
8. **合规要求** — 不同国家和地区对加密货币的监管政策不同，请确保交易符合当地法规
