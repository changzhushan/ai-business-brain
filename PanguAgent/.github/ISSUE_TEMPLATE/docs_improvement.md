name: Documentation improvement

body:
  - type: textarea
    id: description
    attributes:
      label: 文档问题描述
      description: 描述需要改进的文档内容
      placeholder: 文档中...部分需要更新
    validations:
      required: true

  - type: dropdown
    id: severity
    attributes:
      label: 严重程度
      options:
        - 轻微（拼写/格式）
        - 中等（内容不准确）
        - 严重（关键信息缺失）
    validations:
      required: true

  - type: textarea
    id: suggestion
    attributes:
      label: 建议改进
      description: 你建议如何改进？
