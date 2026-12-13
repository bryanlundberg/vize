---
title: "ecosystem/tailwind-no-restricted-classes"
description: "Interdire les classes correspondant à des motifs restreints dans les listes de classes Tailwind CSS."
---

# `ecosystem/tailwind-no-restricted-classes`

Interdire les classes correspondant à des motifs restreints dans les listes de classes Tailwind CSS.

| Gravité par défaut | Préréglages | Correction automatique | Options |
| --- | --- | --- | --- |
| `warning` | Aucune | Non | [Options des règles](/rules/options.md) |

Champ d’application : Templates et blocs des SFC Vue, avec le contexte du script requis par la règle.

## Mauvais

text-red-500 correspond à un motif que le projet restreint au profit d’une couleur sémantique.

```vue annotate="remove:2"
<template>
  <div :class="active ? 'text-red-500' : 'text-current'">Tailwind</div>
</template>
```

## Bon

text-danger est la classe de couleur sémantique fournie par le système de design.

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

Lancez ensuite `vp run lint`.

## Voir aussi

- [Règles de l’écosystème et de Nuxt](../ecosystem.md)
- [Options des règles](/rules/options.md)
- [Toutes les règles](../all.md)
- [Code source](https://github.com/ubugeeei-prod/vize/blob/main/crates/vize_patina/src/rules/ecosystem/tailwind/no_restricted_classes.rs)
