// Keys are the existing pl2pl portable language identifiers. First extension is used on output.
function portableProfiles(){
 const make=(label,seed,example,help,spec)=>({
   label,seed,example,help,
   formats:Object.fromEntries(spec.split(' ').map(pair=>pair.split(':')))
 });
 return {
  memory:make('C · メモリ操作（13形式）','rmojo',
    'import rmem\na = rmem.alloc(8)\nb = rmem.alloc(8)\nrmem.memset(a, 0, 65, 8)\nrmem.memcpy(b, 0, a, 0, 8)\nrmem.memmove(b, 1, b, 0, 7)\nprint(rmem.memcmp(a, 0, b, 0, 8))\nrmem.write_u32_le(b, 1, 305419896)\nprint(rmem.get(b, 1))\nprint(rmem.read_u32_le(b, 1))\n',
    'a・b の2バッファ、定数の位置と長さ、8操作に対応。外部言語のバインディングには RMojo-Memory と各処理系が必要です。',
    'rmojo:mojo mem-python:py mem-rust:rs mem-fortran:f90 mem-fortran-rust:f90 mem-c:c mem-cpp:cpp,cc,cxx mem-csharp:cs mem-fsharp:fsx,fs mem-php:php mem-perl:pl mem-ruby:rb mem-cobol:cbl,cob,cobol'),
  calc:make('D · 整数計算（35言語）','python','x = 40\nx += 2\nprint(x)\n',
    '整数変数 x の初期化・定数の加減算・表示に限定。途中の値も −999999999 ～ 999999999 の範囲に収めます。',
    'python:py rust:rs c:c cpp:cpp,cc,cxx csharp:cs fsharp:fsx,fs vba:bas,vba elixir:exs,ex ruby:rb lua:lua javascript:js perl:pl php:php java:java cobol:cbl,cob go:go kotlin:kt,kts swift:swift dart:dart bash:sh bc:bc fish:fish scheme:scm ocaml:ml forth:fs,fth tcl:tcl raku:raku racket:rkt awk:awk gleam:gleam nim:nim crystal:cr julia:jl typescript:ts scala:scala'),
  heading:make('E · 固定見出し（7形式）','html','<h1>こんにちは pl2pl</h1>\n',
    '静的な h1 ひとつに対応。ページ全体、属性、任意の式は対象外です。',
    'html:html,htm react:jsx,tsx vue:vue phoenix:ex rfarea:rs rpoem:rs rporea:rs'),
  title:make('F · 変数付き見出し（30形式）','django','<h1>{{ title|force_escape }}</h1>\n',
    '文字列 title を表示する定型の見出しだけを変換します。入力例と同じテンプレートを使ってください。',
    'django:html jinja2:jinja2,j2,html react:jsx,tsx vue:vue svelte:svelte genshi:html liquid:liquid haml:haml slim:slim chameleon:pt yattag:py dominate:py mako:mako bottle:tpl tornado:html blade:php twig:twig rails:erb erb:erb mojolicious:ep go-html-template:gohtml,html thymeleaf:html razor:cshtml askama:html heex:heex pug:pug ejs:ejs eta:eta handlebars:hbs,handlebars nunjucks:njk')
 };
}
if(typeof module!=='undefined')module.exports=portableProfiles;
