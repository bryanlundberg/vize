---
title: "ecosystem/tailwind-no-restricted-classes"
description: "Disallow classes that match restricted patterns in Tailwind CSS class lists."
---

# `ecosystem/tailwind-no-restricted-classes`

Disallow classes that match restricted patterns in Tailwind CSS class lists.

| Default severity | Presets | Automatic fix | Options |
| --- | --- | --- | --- |
| `warning` | None | No | [Rule options](../options.md) |

Applies to: Vue SFC templates and blocks, with script context where the rule requires it.

## Bad

text-red-500 matches a pattern the project restricts in favor of a semantic color.

```vue annotate="remove:2"
<template>
  <div :class="active ? 'text-red-500' : 'text-current'">Tailwind</div>
</template>
```

## Good

text-danger is the semantic color class the design system provides.

```vue annotate="add:2"
<template>
  <div :class="active ? 'text-danger' : 'text-current'">Tailwind</div>
</template>
```

## Configuration (Vite+)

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

Then run `vp run lint`.

## Related

- [Ecosystem and Nuxt rules](../ecosystem.md)
- [Rule options](../options.md)
- [All rules](../all.md)
- [Source code](https://github.com/ubugeeei-prod/vize/blob/main/crates/vize_patina/src/rules/ecosystem/tailwind/no_restricted_classes.rs)
