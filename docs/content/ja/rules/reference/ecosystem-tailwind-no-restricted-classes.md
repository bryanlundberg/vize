---
title: "ecosystem/tailwind-no-restricted-classes"
description: "Tailwind CSS のクラスリストで制限されたパターンに一致するクラスを検出します。"
---

# `ecosystem/tailwind-no-restricted-classes`

Tailwind CSS のクラスリストで制限されたパターンに一致するクラスを検出します。

| 既定の重大度 | プリセット | 自動修正 | オプション |
| --- | --- | --- | --- |
| `warning` | なし | なし | [ルールのオプション](../options.md) |

適用範囲：Vue SFC のテンプレートと各ブロック。ルールに必要な script の文脈も例に含めています。

## 悪い例

text-red-500 はプロジェクトがセマンティックカラーを優先して制限したパターンに一致します。

```vue annotate="remove:2"
<template>
  <div :class="active ? 'text-red-500' : 'text-current'">Tailwind</div>
</template>
```

## 良い例

text-danger はデザインシステムが提供するセマンティックカラーのクラスです。

```vue annotate="add:2"
<template>
  <div :class="active ? 'text-danger' : 'text-current'">Tailwind</div>
</template>
```

## 設定（Vite+）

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

設定したら `vp run lint` を実行します。

## 関連ページ

- [エコシステムと Nuxt のルール](../ecosystem.md)
- [ルールのオプション](../options.md)
- [全ルール](../all.md)
- [ソースコード](https://github.com/ubugeeei-prod/vize/blob/main/crates/vize_patina/src/rules/ecosystem/tailwind/no_restricted_classes.rs)
