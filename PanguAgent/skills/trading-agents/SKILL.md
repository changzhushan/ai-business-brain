---
name: trading-agents
description: Multi-Agent LLM Financial Trading Framework — Analyst/Researcher/Trader/Risk team architecture for autonomous trading with portfolio management.
---

# TradingAgents — Multi-Agent LLM Financial Trading

> Source: [TauricResearch/TradingAgents](https://github.com/TauricResearch/TradingAgents) ⭐ 65.5K
> License: Apache-2.0 | Python

## Trigger Conditions
- Need to build an AI-powered trading system
- Researching multi-agent architectures for financial applications
- Need backtesting + live trading with LLM agents
- Building risk-managed trading strategies

## Architecture — 4-Agent Team

```
Analyst Team → Researcher → Trader → Risk Manager
                                          ↓
                                  Portfolio Manager
```

### Analyst Agent
- Market data analysis (price, volume, indicators)
- News/sentiment analysis
- Technical pattern recognition

### Researcher Agent
- Cross-market correlation analysis
- Alternative data research
- Macroeconomic analysis

### Trader Agent
- Generate trading signals from analyst + researcher outputs
- Order placement and execution
- Position sizing

### Risk Manager & Portfolio Manager
- Portfolio-level risk management
- Position limits, stop-loss monitoring
- Capital allocation across strategies

## Quick Start

```bash
# Install
git clone https://github.com/TauricResearch/TradingAgents.git
cd TradingAgents
pip install -r requirements.txt

# Set API keys
export OPENAI_API_KEY="sk-..."
# Or other LLM providers

# Run CLI
python -m trading_agents run --config configs/default.yaml

# Backtest mode
python -m trading_agents backtest --data test_data.csv
```

## Docker Deployment
```bash
docker build -t trading-agents .
docker run -e OPENAI_API_KEY="sk-..." trading-agents
```

## Chinese Market Support
- Chinese version: [hsliuping/TradingAgents-CN](https://github.com/hsliuping/TradingAgents-CN) ⭐ 25.4K
- Adds Chinese financial NLP, A-share market data, Chinese LLM support

## Key Features
- Framework pattern for multi-agent LLM trading
- Checkpoint resume — persistence and recovery
- Decision logging — transparent audit trail
- Forward propagation — multi-step planning
- Risk management layer

## Related Financial Agent Projects
| Project | ⭐ | Focus |
|---------|:-:|-------|
| [TradingAgents-CN](https://github.com/hsliuping/TradingAgents-CN) | 25.4K | 中文金融交易框架增强版 |
| [HKUDS/AI-Trader](https://github.com/HKUDS/AI-Trader) | 13.9K | 100%全自动Agent原生交易 |
| [HKUDS/Vibe-Trading](https://github.com/HKUDS/Vibe-Trading) | 4.8K | 个人交易Agent |
| [TraderAlice/OpenAlice](https://github.com/TraderAlice/OpenAlice) | 3.9K | 一站式华尔街交易Agent |
