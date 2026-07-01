name: Feature request

body:
  - type: markdown
    attributes:
      value: |
        ## 感谢提出新功能建议！

  - type: textarea
    id: problem
    attributes:
      label: 相关问题
      description: 你的功能建议是否与某个问题有关？如果是，请描述一下
      placeholder: 我一直感到困惑的是...
    validations:
      required: true

  - type: textarea
    id: solution
    attributes:
      label:  desired solution
      description: 你希望有什么改变？
      placeholder: 我希望能够...
    validations:
      required: true

  - type: textarea
    id: alternatives
    attributes:
      label: 考虑过的替代方案
      description: 你考虑过任何替代方案或特性？
      placeholder: 我也考虑过...

  - type: textarea
    id: additional
    attributes:
      label: 补充信息
      description: 添加任何其他相关信息
