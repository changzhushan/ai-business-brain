---
name: andrej-karpathy-skills
description: "Andrej Karpathy 教学项目技能合集 — 集成 micrograd, nanoGPT, nn-zero-to-hero 教程知识。帮助 Agent 解释 Karpathy 的课程内容、代码实践，提供常见问题解答和代码示例。当用户询问 Karpathy 教程、micrograd、nanoGPT、神经网络基础时触发。"
version: "1.0.0"
author: "Nous Research"
license: "MIT-0"
keywords:
  - "karpathy"
  - "micrograd"
  - "nanoGPT"
  - "nn-zero-to-hero"
  - "neural-network"
  - "deep-learning"
  - "backpropagation"
  - "GPT"
  - "transformer"
  - "autograd"
tags:
  - "education"
  - "ai-ml"
  - "tutorial"
  - "deep-learning"
  - "reference"
metadata:
  openclaw:
    emoji: "🧠"
    requires:
      bins: ["python3", "git"]
    install:
      - kind: "pip"
        pkg: "numpy matplotlib torch"
    capabilities:
      - "education"
      - "code-generation"
      - "explanation"
      - "debugging"
    categories: ["education", "ai-ml"]
    platforms: ["linux", "darwin", "windows"]
  hermes:
    triggers:
      - "karpathy"
      - "micrograd"
      - "nanoGPT"
      - "nn-zero-to-hero"
      - "神经网络"
      - "backprop"
      - "反向传播"
      - "transformer"
      - "GPT教程"
      - "深度学习入门"
    toolsets:
      - "delegate"
      - "file"
      - "terminal"
  claude-code:
    triggers:
      - "karpathy"
      - "micrograd"
      - "nanogpt"
      - "nn-zero-to-hero"
      - "/karpathy"
      - "neural network tutorial"
      - "backpropagation"
---

# 🧠 Andrej Karpathy Skills

**Karpathy 教学项目技能合集 — micrograd, nanoGPT, nn-zero-to-hero**

本技能集成了 Andrej Karpathy 著名教学项目的核心知识，帮助 Agent 解释课程内容、指导代码实践，并提供常见问题解答。

## 🤖 三Agent兼容

| Agent | 使用方式 | 触发词 |
|:-----:|:--------|:-------|
| 🔵 **Hermes** | `skill_view('andrej-karpathy-skills')` | karpathy / micrograd / nanoGPT / 神经网络 |
| 🦞 **OpenClaw** | `clawhub install andrej-karpathy-skills` | karpathy tutorials / neural network basics |
| 🧠 **Claude Code** | 自动发现 SKILL.md | /karpathy / micrograd / nanogpt |

## 📖 课程项目总览

| 项目 | GitHub | 视频系列 | 核心知识点 |
|:----|:-------|:---------|:-----------|
| 🔢 **micrograd** | [karpathy/micrograd](https://github.com/karpathy/micrograd) | [The spelled-out intro to neural networks](https://www.youtube.com/watch?v=VMj-3P1n-1k) | 自动微分、反向传播、标量值神经网络 |
| 📝 **nanoGPT** | [karpathy/nanoGPT](https://github.com/karpathy/nanoGPT) | [Let's build GPT from scratch](https://www.youtube.com/watch?v=kCc8FmEb1nY) | Transformer、自注意力、语言模型训练 |
| 🏗️ **nn-zero-to-hero** | 系列课程总称 | [Neural Networks: Zero to Hero](https://karpathy.ai/zero-to-hero.html) | 从微积分到 GPT 的完整深度学习旅程 |

## 🔢 micrograd — 自动微分引擎

### 核心概念

micrograd 是一个轻量级的自动梯度计算引擎，仅约 100 行 Python 代码，但完整实现了反向传播算法。

### Value 类

```python
class Value:
    """标量值，支持自动微分"""
    def __init__(self, data, _children=(), _op='', label=''):
        self.data = data           # 实际数值
        self.grad = 0.0            # 梯度（初始为 0）
        self._backward = lambda: None  # 反向传播函数
        self._prev = set(_children)    # 计算图中的前驱节点
        self._op = _op                 # 生成该值的运算
        self.label = label             # 可视化标签

    def __repr__(self):
        return f"Value(data={self.data}, grad={self.grad})"
```

### 运算与反向传播

```python
def __add__(self, other):
    other = other if isinstance(other, Value) else Value(other)
    out = Value(self.data + other.data, (self, other), '+')

    def _backward():
        self.grad += 1.0 * out.grad
        other.grad += 1.0 * out.grad
    out._backward = _backward
    return out

def __mul__(self, other):
    other = other if isinstance(other, Value) else Value(other)
    out = Value(self.data * other.data, (self, other), '*')

    def _backward():
        self.grad += other.data * out.grad
        other.grad += self.data * out.grad
    out._backward = _backward
    return out

def tanh(self):
    x = self.data
    t = (math.exp(2*x) - 1) / (math.exp(2*x) + 1)
    out = Value(t, (self,), 'tanh')

    def _backward():
        self.grad += (1 - t**2) * out.grad
    out._backward = _backward
    return out
```

### 反向传播 (整个计算图)

```python
def backward(self):
    # 拓扑排序计算图
    topo = []
    visited = set()
    def build_topo(v):
        if v not in visited:
            visited.add(v)
            for child in v._prev:
                build_topo(child)
            topo.append(v)
    build_topo(self)

    # 从输出开始反向传播
    self.grad = 1.0
    for v in reversed(topo):
        v._backward()
```

### 常见问题解答 (FAQ)

| 问题 | 解答 |
|:----|:-----|
| 为什么 grad 用 `+=` 而不是 `=` | 因为一个节点可能被多个路径影响（扇出），梯度需要累积 |
| 什么是拓扑排序 | 按计算依赖顺序排列节点，确保反向传播时子节点先于父节点 |
| 为什么需要 _prev | 构建有向无环图 (DAG)，记录运算历史以便反向传播 |
| 如何可视化计算图 | 使用 graphviz，将每个 Value 节点和运算关系可视化 |

## 📝 nanoGPT — 从零构建 GPT

### 核心架构

```
输入序列 → 词嵌入 → 位置编码 → [Transformer Block × N] → LayerNorm → 线性层 → 输出

每个 Transformer Block:
    LayerNorm → 多头自注意力 → 残差连接 → LayerNorm → 前馈网络(MLP) → 残差连接
```

### 关键组件

#### 1. 自注意力机制 (Self-Attention)

```python
class CausalSelfAttention(nn.Module):
    def __init__(self, config):
        super().__init__()
        assert config.n_embd % config.n_head == 0
        # key, query, value 投影
        self.c_attn = nn.Linear(config.n_embd, 3 * config.n_embd)
        # 输出投影
        self.c_proj = nn.Linear(config.n_embd, config.n_embd)
        self.n_head = config.n_head
        self.n_embd = config.n_embd

    def forward(self, x):
        B, T, C = x.shape  # batch, sequence length, embedding dim
        qkv = self.c_attn(x)
        q, k, v = qkv.split(self.n_embd, dim=2)
        # 分头: (B, T, C) → (B, nh, T, hs)
        k = k.view(B, T, self.n_head, C // self.n_head).transpose(1, 2)
        q = q.view(B, T, self.n_head, C // self.n_head).transpose(1, 2)
        v = v.view(B, T, self.n_head, C // self.n_head).transpose(1, 2)
        # 注意力计算 (带因果掩码)
        att = (q @ k.transpose(-2, -1)) * (1.0 / math.sqrt(k.size(-1)))
        att = att.masked_fill(self.bias[:,:,:T,:T] == 0, float('-inf'))
        att = F.softmax(att, dim=-1)
        y = att @ v
        y = y.transpose(1, 2).contiguous().view(B, T, C)
        return self.c_proj(y)
```

#### 2. 训练循环

```python
# 核心训练步骤
def train_step(model, optimizer, data, batch_size, block_size):
    # 采样批次
    ix = torch.randint(len(data) - block_size, (batch_size,))
    x = torch.stack([data[i:i+block_size] for i in ix])
    y = torch.stack([data[i+1:i+block_size+1] for i in ix])
    # 前向传播
    logits, loss = model(x, y)
    # 反向传播
    optimizer.zero_grad()
    loss.backward()
    optimizer.step()
    return loss.item()
```

### nanoGPT 常见问题

| 问题 | 解答 |
|:----|:-----|
| 为什么需要因果掩码 | 确保预测当前 token 时只能看到之前的 token，不能"偷看"未来 |
| 什么是困惑度 (perplexity) | 模型对下一个 token 预测的不确定度，越低越好 |
| 为什么用 LayerNorm 不用 BatchNorm | LayerNorm 对序列长度不变，适合 NLP |
| 梯度累积有什么用 | 在有限显存下模拟更大的 batch size |

## 🏗️ nn-zero-to-hero 课程导航

### 课程路径

```
Lesson 1: 微积分与导数基础 (B站/YouTube)
    → 理解梯度下降的数学原理
    ↓
Lesson 2: micrograd — 从零构建自动微分
    → 实现 Value 类 + 反向传播
    ↓
Lesson 3: 神经网络的宏图 (The spelled-out intro)
    → 用 micrograd 构建二元分类 MLP
    ↓
Lesson 4: 构建 GPT 分词器 (Let's build GPT Tokenizer)
    → Byte-Pair Encoding (BPE)
    ↓
Lesson 5: nanoGPT — 从零构建 GPT
    → Transformer 架构实现
    ↓
Lesson 6: 训练自己的 GPT
    → 数据准备、训练优化、模型评估
```

### 学习资源

| 资源 | 链接 |
|:-----|:-----|
| 🎬 YouTube 系列 | [Neural Networks: Zero to Hero](https://www.youtube.com/playlist?list=PLAqhIrjkxbuWI23v9cThsA9GvCAUhRvKZ) |
| 📂 GitHub 仓库 | [karpathy/nn-zero-to-hero](https://github.com/karpathy/nn-zero-to-hero) |
| 📖 micrograd 代码 | [karpathy/micrograd](https://github.com/karpathy/micrograd) |
| 📖 nanoGPT 代码 | [karpathy/nanoGPT](https://github.com/karpathy/nanoGPT) |
| 📝 课程笔记 | [karpathy.ai/zero-to-hero.html](https://karpathy.ai/zero-to-hero.html) |

## 💻 实用代码示例

### 示例 1: 用 micrograd 做线性回归

```python
# 训练一个简单的线性回归: y = 2x + 1
from micrograd.engine import Value

# 数据
xs = [1.0, 2.0, 3.0, 4.0]
ys = [3.0, 5.0, 7.0, 9.0]  # y = 2x + 1

# 参数
w = Value(0.0, label='w')
b = Value(0.0, label='b')

# 训练
for epoch in range(100):
    # 前向传播
    ypred = [w * x + b for x in xs]
    loss = sum((ygt - yp)**2 for ygt, yp in zip(ys, ypred))

    # 反向传播
    w.grad = 0.0
    b.grad = 0.0
    loss.backward()

    # 梯度下降
    w.data -= 0.01 * w.grad
    b.data -= 0.01 * b.grad

    if epoch % 20 == 0:
        print(f"epoch {epoch}: w={w.data:.3f}, b={b.data:.3f}, loss={loss.data:.3f}")

# 结果: w≈2.0, b≈1.0
```

### 示例 2: nanoGPT 推理

```python
# 从预训练检查点加载并生成文本
from model import GPT, GPTConfig

# 加载配置
config = GPTConfig(
    block_size=256,
    vocab_size=50257,
    n_layer=12,
    n_head=12,
    n_embd=768,
)
model = GPT(config)

# 加载权重
checkpoint = torch.load('checkpoint.pt', map_location='cpu')
model.load_state_dict(checkpoint['model'])

# 生成文本
context = torch.tensor([[1, 2, 3]], dtype=torch.long)
output = model.generate(context, max_new_tokens=100, temperature=0.8)
print(decode(output[0].tolist()))
```

## 📂 资源文件

```
andrej-karpathy-skills/
├── SKILL.md
├── references/
│   ├── micrograd-reference.md    # micrograd 详细参考
│   ├── nanoGPT-reference.md      # nanoGPT 详细参考
│   ├── curriculum-guide.md       # 课程学习路线指南
│   └── common-errors.md          # 常见错误与调试
└── scripts/
    ├── micrograd_demo.py         # micrograd 交互演示
    └── nanogpt_helper.py         # nanoGPT 训练辅助脚本
```

## ⚠️ 注意事项

1. **版本兼容** — micrograd 纯 Python 无依赖，nanoGPT 需要 PyTorch 2.0+
2. **GPU 训练** — nanoGPT 完整训练需要 GPU（A100 推荐），CPU 仅适合调试
3. **学习顺序** — 建议按 nn-zero-to-hero 课程路径循序渐进
4. **代码理解** — 讲解时可以从 micrograd 开始建立直觉，再扩展到 nanoGPT
5. **资源限制** — 解释复杂概念时适当使用类比（如"反向传播像递归查账"）
6. **实操建议** — 鼓励用户动手修改代码、观察梯度变化来加深理解
7. **引用来源** — 所有代码示例来自 Karpathy 的开源仓库，保持署名
