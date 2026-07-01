# 贡献指南

欢迎参与 PanguAgent 的开发！我们欢迎各种形式的贡献，包括代码、文档、测试、Issue 报告等。

## 目录

- [代码规范](#代码规范)
- [提交规范](#提交规范)
- [开发环境搭建](#开发环境搭建)
- [测试](#测试)
- [文档](#文档)
- [Pull Request](#pull-request)
- [行为准则](#行为准则)

## 代码规范

### Rust 代码规范

- 遵循 [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
- 使用 cargo fmt 格式化代码
- 使用 cargo clippy 检查代码质量
- 编写详细的文档注释

`
ust
/// 计算两个数的和
///
/// # 参数
/// *  - 第一个数
/// *  - 第二个数
///
/// # 示例
/// `
/// use pangu_core::math::add;
/// assert_eq!(add(2, 3), 5);
/// `
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}
`

### TypeScript 代码规范

- 使用 ESLint 和 Prettier
- 遵循 Airbnb JavaScript Style Guide
- 编写类型定义

`	ypescript
interface User {
  id: string;
  name: string;
  email: string;
}

function getUser(id: string): Promise<User> {
  // 实现
}
`

## 提交规范

遵循 [Conventional Commits](https://www.conventionalcommits.org/) 规范：

`
<type>(<scope>): <description>

[optional body]

[optional footer(s)]
`

### Type 类型

- eat: 新功能
- ix: 修复 bug
- docs: 文档更新
- style: 代码格式（不影响代码运行）
- 
efactor: 重构
- 	est: 测试相关
- chore: 构建过程或辅助工具的变动

### 示例

`
feat(cli): add new command for plugin management
fix(core): resolve memory leak in executor
docs(readme): update installation instructions
refactor(planner): simplify task graph algorithm
`

## 开发环境搭建

### 前置条件

- Rust 1.75+
- Node.js 18+
- Cargo 工具链
- Git

### 克隆仓库

`ash
git clone https://github.com/pangu-agent/pangu-agent.git
cd pangu-agent
`

### 安装依赖

`ash
# 安装 Rust 依赖
cargo fetch

# 安装 Node.js 依赖
cd packages/pangu-desktop
npm install
`

### 构建项目

`ash
# 构建全部
cargo build --all

# 构建特定包
cargo build --package pangu-core
`

## 测试

### 运行测试

`ash
# 运行所有测试
cargo test --all

# 运行特定包的测试
cargo test --package pangu-core

# 运行集成测试
cargo test --test integration
`

### 测试覆盖率

`ash
# 安装 cargo-tarpaulin
cargo install cargo-tarpaulin

# 生成覆盖率报告
cargo tarpaulin --out Html
`

### 编写测试

`
ust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn test_add_negative() {
        assert_eq!(add(-1, -1), -2);
    }
}
`

## 文档

### 文档结构

- README.md: 项目概述
- docs/: 详细文档
- 代码注释: API 文档

### 更新文档

每次功能变更都应更新相关文档。

## Pull Request

### PR 流程

1. Fork 本仓库
2. 创建特性分支 (git checkout -b feature/amazing-feature)
3. 提交更改 (git commit -m 'feat: add amazing feature')
4. 推送到分支 (git push origin feature/amazing-feature)
5. 提交 Pull Request

### PR 检查清单

- [ ] 代码符合规范
- [ ] 测试通过
- [ ] 文档已更新
- [ ] 没有引入新的警告
- [ ] 提交信息遵循 Conventional Commits

### PR 模板

```markdown
## Description

简要描述此 PR 的内容

## Type of Change

- [ ] Bug fix
- [ ] New feature
- [ ] Documentation update
- [ ] Refactor

## Testing

描述如何测试此更改

## Checklist

- [ ] 代码符合规范
- [ ] 测试通过
- [ ] 文档已更新
`

## 行为准则

### 我们的承诺

为了营造一个开放和友好的环境，我们承诺：

- 使用友好和包容的语言
- 尊重不同的观点和经验
- 优雅地接受建设性批评
- 关注对社区最有利的事情
- 对其他社区成员表示同理心

### 执行

不参与或不做出以下行为：

- 使用性化的语言或图像
- 人身攻击或侮辱性评论
- 公开或私下骚扰
- 未经许可发布他人隐私信息
- 其他不道德或不专业的行为

## 获取帮助

- 查看文档：https://docs.pangu-agent.dev
- 提交 Issue：https://github.com/pangu-agent/pangu-agent/issues
- 加入 Discord：https://discord.gg/pangu-agent


