---
name: "alert-system — 智能提醒系统"
description: "根据用户设定的规则/阈值自动监控市场数据，并在满足条件时通过多通道（邮件、飞书、钉钉、微信、短信等）发送提醒通知，支持价格预警、技术指标交叉、成交量异常、新闻事件触发等多种提醒规则。"
version: "1.0.0"
tags:
  - alert
  - notification
  - monitoring
  - price-alert
  - threshold
  - real-time
  - finance
  - investment
---

# alert-system — 智能提醒系统

## 概述

智能提醒系统用于自动监控金融市场的各类数据指标，当满足用户预设的条件时，及时通过多种通知渠道发送提醒。适用于价格突破、技术指标金叉/死叉、成交量异常放大、市场新闻事件等场景的实时监控与通知。

## 核心功能

1. **价格提醒** — 监控标的资产价格，当达到目标价、涨跌幅阈值时触发
2. **技术指标提醒** — 基于均线、MACD、RSI、布林带等指标交叉或超买/超卖信号
3. **成交量异常提醒** — 检测成交量相对于历史均值的异常放大或缩小
4. **组合条件提醒** — 多个条件组合（AND/OR）的逻辑判断后触发
5. **定时提醒** — 按日/周/月定期发送市场概况汇总
6. **新闻/事件提醒** — 监控特定关键词或事件类型，有匹配时立即通知

## 参数配置

### 通用参数

| 参数 | 类型 | 必填 | 默认值 | 说明 |
|------|------|------|--------|------|
| `symbols` | string[] | 是 | — | 监控的标的列表，如 `["BTC/USDT", "AAPL"]` |
| `channels` | string[] | 否 | `["console"]` | 通知通道，可选: `console`, `email`, `feishu`, `dingtalk`, `wechat`, `sms` |
| `interval` | string | 否 | `"1m"` | 检查间隔，如 `1m`, `5m`, `15m`, `1h`, `1d` |
| `timezone` | string | 否 | `"UTC"` | 时间时区，如 `"Asia/Shanghai"`, `"America/New_York"` |
| `cooldown` | number | 否 | `300` | 同一提醒的冷却时间（秒），防止重复通知 |

### 提醒规则参数

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `rule_id` | string | 是 | 规则唯一标识 |
| `name` | string | 是 | 规则名称 |
| `type` | string | 是 | 规则类型：`price`, `indicator`, `volume`, `composite`, `scheduled`, `news` |
| `condition` | object | 是 | 触发条件定义 |
| `priority` | string | 否 | 优先级：`low`, `medium`, `high`, `critical`，默认 `medium` |
| `enabled` | boolean | 否 | 是否启用，默认 `true` |

### price 类型条件

```yaml
condition:
  operator: ">" | ">=" | "<" | "<=" | "==" | "cross"
  value: 50000          # 价格阈值
  unit: "usd" | "percent" | "points"
  duration: 60           # 持续满足条件的时间（秒），避免瞬时波动误报
```

### indicator 类型条件

```yaml
condition:
  indicator: "ma" | "ema" | "macd" | "rsi" | "boll" | "kdj" | "vwap"
  params:
    period: 20
    # 各指标特有参数
  operator: "cross_above" | "cross_below" | ">" | "<"
  value: 70              # 阈值（如 RSI > 70 超买）
```

### volume 类型条件

```yaml
condition:
  operator: ">" | "<" | ">=" | "<="
  multiplier: 3.0        # 相对于历史均值的倍数
  base_period: "20d"     # 历史基准周期
```

### composite 类型条件

```yaml
condition:
  logic: "AND" | "OR"
  rules:
    - rule_type: "price"
      # ... 子条件
    - rule_type: "indicator"
      # ... 子条件
```

## 使用示例

### 示例 1：BTC 价格突破提醒

```yaml
alert_rules:
  - rule_id: "btc_100k"
    name: "BTC 突破 100,000 USD"
    type: "price"
    symbols: ["BTC/USDT"]
    channels: ["feishu", "email"]
    condition:
      operator: ">="
      value: 100000
      unit: "usd"
    priority: "high"
```

### 示例 2：RSI 超卖提醒 + 价格确认

```yaml
alert_rules:
  - rule_id: "eth_rsi_oversold"
    name: "ETH RSI 超卖反弹信号"
    type: "composite"
    symbols: ["ETH/USDT"]
    channels: ["feishu"]
    condition:
      logic: "AND"
      rules:
        - rule_type: "indicator"
          indicator: "rsi"
          params:
            period: 14
          operator: "<"
          value: 30
        - rule_type: "price"
          indicator: "ema"
          params:
            period: 50
          operator: "cross_above"
    priority: "medium"
```

### 示例 3：成交量异常放大提醒

```yaml
alert_rules:
  - rule_id: "vol_spike_aapl"
    name: "AAPL 成交量异常放大"
    type: "volume"
    symbols: ["AAPL"]
    channels: ["email", "sms"]
    condition:
      operator: ">"
      multiplier: 5.0
      base_period: "30d"
    priority: "critical"
```

## 通知模板

提醒通知内容支持 Go 模板语法，内置变量：

| 变量 | 说明 |
|------|------|
| `{{.RuleName}}` | 规则名称 |
| `{{.Symbol}}` | 触发标的 |
| `{{.CurrentPrice}}` | 当前价格 |
| `{{.Threshold}}` | 触发阈值 |
| `{{.Condition}}` | 触发条件描述 |
| `{{.Timestamp}}` | 触发时间 |
| `{{.Message}}` | 自定义消息 |

## 注意事项

1. **频率限制** — 同一规则默认有 5 分钟冷却期，可通过 `cooldown` 参数调整
2. **通知通道配置** — 各通道（邮件/飞书/钉钉等）需要提前配置 API 密钥或 Webhook URL
3. **市场数据源** — 需确保数据源的稳定性和实时性，建议使用多个数据源互为备份
4. **规则数量** — 建议单次监控不超过 50 条规则，过多的规则可能影响性能
5. **假信号过滤** — 建议使用 `duration` 参数和组合条件来减少假信号
6. **日志与审计** — 所有触发的提醒都会记录日志，便于事后审计和规则优化
7. **时区设置** — 定时提醒务必确认时区设置正确，避免偏移
8. **移动端推送** — 飞书/钉钉等 IM 通知支持移动端推送，建议关键提醒使用 high/critical 优先级
