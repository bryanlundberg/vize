---
title: "ecosystem/tailwind-no-restricted-classes"
description: "Proibir classes que correspondem a padrões restritos nas listas de classes do Tailwind CSS."
---

# `ecosystem/tailwind-no-restricted-classes`

Proibir classes que correspondem a padrões restritos nas listas de classes do Tailwind CSS.

| Severidade padrão | Predefinições | Correção automática | Opções |
| --- | --- | --- | --- |
| `warning` | Nenhuma | Não | [Opções das regras](/rules/options.md) |

Aplicável a: Templates e blocos de SFC Vue, com o contexto do script quando exigido pela regra.

## Incorreto

text-red-500 corresponde a um padrão que o projeto restringe em favor de uma cor semântica.

```vue annotate="remove:2"
<template>
  <div :class="active ? 'text-red-500' : 'text-current'">Tailwind</div>
</template>
```

## Correto

text-danger é a classe de cor semântica fornecida pelo sistema de design.

```vue annotate="add:2"
<template>
  <div :class="active ? 'text-danger' : 'text-current'">Tailwind</div>
</template>
```

## Configuração (Vite+)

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

Depois, execute `vp run lint`.

## Páginas relacionadas

- [Regras do ecossistema e Nuxt](../ecosystem.md)
- [Opções das regras](/rules/options.md)
- [Todas as regras](../all.md)
- [Código-fonte](https://github.com/ubugeeei-prod/vize/blob/main/crates/vize_patina/src/rules/ecosystem/tailwind/no_restricted_classes.rs)
