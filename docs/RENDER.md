# Bound heading verification / 見出しの描画検証

2026-12-19 · 30 formats, 870 directed conversions excluding identity. Every pair produced the canonical target text and reversed to its source. Rendered each distinct target once per run. Edge at 390 px showed one visible h1, no nested tags and the literal text `東京 <b> & "test"`. No client hydration or full application migration was tested.

同一形式を除く870方向を往復し、生成した各形式の標準形を実レンダラーで処理しました。Edgeで見出し1個と文字列の一致を確認しました。各形式の入力は以下の完全一致のみです。通常の文字列を使い、テンプレートエンジンの自動エスケープを無効化しないでください。画面全体の相互移植は対象外です。

### genshi

```text
<h1 xmlns:py="http://genshi.edgewall.org/" py:content="title"></h1>
```

### liquid

```text
<h1>{{ title | escape }}</h1>
```

### haml

```text
%h1&= title
```

### slim

```text
h1= title
```

### chameleon

```text
<h1 tal:content="title"></h1>
```

### yattag

```text
with tag('h1'):
    text(title)
```

### dominate

```text
h1(title)
```

### django

```text
<h1>{{ title|force_escape }}</h1>
```

### jinja2

```text
<h1>{{ title|e }}</h1>
```

### mako

```text
<h1>${title | h}</h1>
```

### bottle

```text
<h1>{{title}}</h1>
```

### tornado

```text
<h1>{{ title }}</h1>
```

### blade

```text
<h1>{{ $title }}</h1>
```

### twig

```text
<h1>{{ title|e('html') }}</h1>
```

### rails

```text
<h1><%= title %></h1>
```

### erb

```text
<h1><%= ERB::Util.html_escape(title) %></h1>
```

### mojolicious

```text
<h1><%= stash('title') %></h1>
```

### go-html-template

```text
<h1>{{.Title}}</h1>
```

### thymeleaf

```text
<h1 th:text="${title}"></h1>
```

### razor

```text
<h1>@Model.Title</h1>
```

### askama

```text
<h1>{{ title|escape }}</h1>
```

### heex

```text
<h1>{@title}</h1>
```

### pug

```text
h1= title
```

### ejs

```text
<h1><%= title %></h1>
```

### eta

```text
<h1><%= it.title %></h1>
```

### handlebars

```text
<h1>{{title}}</h1>
```

### nunjucks

```text
<h1>{{ title | escape }}</h1>
```

### react

```text
export function Heading({ title }) {
  return <h1>{title}</h1>;
}
```

### vue

```text
<script setup>defineProps({ title: String })</script>
<template><h1>{{ title }}</h1></template>
```

### svelte

```text
<script>export let title;</script>
<h1>{title}</h1>
```

## Reproduction / 再現方法

Use a fresh trusted scratch directory outside the repository. Copy the files from `tests/render/` into it. Set TOOL to the absolute standalone pl2pl-portable executable. The harness compiles and runs generated code. Use only trusted fixtures. / リポジトリ外の空の検証用フォルダーに試験一式をコピーします。生成コードを実行するため信頼した試験データ専用です。

- Node.js 26, TypeScript 5.9.3 (compiler API), React 19.3.1, Vue 3.5.48, Svelte 5.61.1. See package.json for the other pins. Edge with playwright-core. .NET 10 SDK for Razor.
- Python 3 virtual environment with requirements.txt. Ruby 3.2.3, ActionView 6.1.7.3 with empty template cache, Haml 6.1.2 via Template, Slim 4.1.0. Ubuntu php-twig 3.8.0 and libmojolicious-perl 9.35. Composer illuminate/view 12.77.0 under VIEW_CACHE.
- Go 1.22.2 with modules disabled for this standard-library fixture. Java 21, Maven, Thymeleaf 3.1.3.RELEASE. Cargo, Askama 0.14.0. Phoenix LiveView 1.0.18 on Elixir 1.18.4 + OTP 25. Elixir 1.14 failed on phoenix_template.
- Windows Node.js and .NET can share the scratch directory with WSL. Run the Unix commands in WSL and the Node commands on Windows when using that setup. Use a fresh output directory for each run.

```sh
export VIEW_CACHE=$(mktemp -d)
composer --working-dir="$VIEW_CACHE" require --no-plugins --no-scripts illuminate/view:12.77.0
python3 -m pip install -r requirements.txt
bash deps.sh
npm install --ignore-scripts
npm install --no-save --ignore-scripts playwright-core
node generate.cjs "$TOOL"
node js.cjs
node razor.cjs
python3 python_views.py
bash native.sh
node browser.cjs
bash languages.sh "$TOOL"
```
