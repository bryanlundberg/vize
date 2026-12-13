---
title: "ecosystem/tailwind-no-restricted-classes"
description: "禁止 Tailwind CSS 类列表中出现匹配受限模式的类。"
---

# `ecosystem/tailwind-no-restricted-classes`

禁止 Tailwind CSS 类列表中出现匹配受限模式的类。

| 默认严重程度 | 预设 | 自动修复 | 选项 |
| --- | --- | --- | --- |
| `warning` | 无 | 不支持 | [规则选项](/rules/options.md) |

适用范围：Vue SFC 模板和代码块，包括规则所需的脚本上下文。

## 错误示例

text-red-500 匹配项目为语义颜色而限制的模式。

```vue annotate="remove:2"
<template>
  <div :class="active ? 'text-red-500' : 'text-current'">Tailwind</div>
</template>
```

## 正确示例

text-danger 是设计系统提供的语义颜色类。

```vue annotate="add:2"
<template>
  <div :class="active ? 'text-danger' : 'text-current'">Tailwind</div>
</template>
```

## 配置（Vite+）

```ts
import { defineConfig } from "@vizejs/vite-plugin/vite-plus";

export default defineConfig({}).withVue({
  linter: {
    "preset": "incremental",
    "rules": {
      "ecosystem/tailwind-no-restricted-classes": "warn"
    }
  },
});
```

然后运行 `vp run lint`。

## 相关页面

- [生态系统与 Nuxt 规则](../ecosystem.md)
- [规则选项](/rules/options.md)
- [全部规则](../all.md)
- [源代码](https://github.com/ubugeeei-prod/vize/blob/main/crates/vize_patina/src/rules/ecosystem/tailwind/no_restricted_classes.rs)
