name: Bug report

body:
  - type: markdown
    attributes:
      value: |
        ## 感谢报告 Bug！请填写以下信息帮助我们快速定位问题。

  - type: textarea
    id: description
    attributes:
      label: Bug 描述
      description: 清晰简洁地描述 bug 是什么
      placeholder: 我遇到了...
    validations:
      required: true

  - type: textarea
    id: steps
    attributes:
      label: 复现步骤
      description: 复现此行为的步骤
      placeholder: |
        1. 运行 '...'
        2. 点击 '...'
        3. 看到错误 '...'
    validations:
      required: true

  - type: textarea
    id: expected
    attributes:
      label: 预期行为
      description: 你期望发生什么
      placeholder: 我应该看到...
    validations:
      required: true

  - type: dropdown
    id: platform
    attributes:
      label: 运行平台
      options:
        - Windows 10/11
        - macOS 12+
        - Linux (Ubuntu/Fedora/CentOS)
        - HarmonyOS 4.0+
    validations:
      required: true

  - type: input
    id: version
    attributes:
      label: 版本
      placeholder: e.g., v0.1.0
    validations:
      required: true

  - type: textarea
    id: logs
    attributes:
      label: 相关日志输出
      description: 请复制粘贴任何相关的日志输出（格式化为代码块）
      render: shell

  - type: textarea
    id: additional
    attributes:
      label: 补充信息
      description: 添加任何其他关于问题的上下文
