// Run from pl2pl with paths to RFaRea, RMojo-Memory and 2RFaRea, in that order.
// The browser needs only the resulting static HTML.
const fs = require('node:fs');
const path = require('node:path');
const langs = {
  "ja": "日本語",
  "en": "English",
  "ar": "العربية",
  "fa": "فارسی",
  "uk": "Українська",
  "es": "Español",
  "fr": "Français",
  "de": "Deutsch",
  "pt": "Português",
  "it": "Italiano",
  "zh-CN": "简体中文",
  "zh-TW": "繁體中文",
  "ko": "한국어",
  "ru": "Русский",
  "hi": "हिन्दी",
  "id": "Bahasa Indonesia",
  "vi": "Tiếng Việt",
  "th": "ไทย",
  "tr": "Türkçe",
  "pl": "Polski",
  "nl": "Nederlands",
  "bn": "বাংলা",
  "sv": "Svenska"
};

const repos = ['pl2pl','RFaRea','RMojo-Memory','2RFaRea'];
const roots = ['.', ...process.argv.slice(2)];
if (roots.length !== 4) throw Error('Expected paths to RFaRea RMojo-Memory 2RFaRea');
const types = ['README','PORTING','AGENTS','POLICY'];
const read = p => fs.readFileSync(p,'utf8').replaceAll('\r\n','\n');
const esc = s => s.replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;');
const file = (id,repo) => (repo === 'pl2pl' ? '' : repo+'-')+id+'.html';
function languages(repo,active,prefix='') {
  return Object.entries(langs).map(([id,name]) =>
    '<a dir="auto" lang="'+id+'" hreflang="'+id+'" href="'+prefix+file(id,repo)+'"'+
    (active===id?' aria-current="page"':'')+'>'+name+'</a>').join('\n');
}
const css = `
:root{color-scheme:light dark;--ink:#172d43;--muted:#4b6176;--bg:#f6f9fc;--paper:#fff;--line:#d5e1eb;--link:#095ba7}
@media(prefers-color-scheme:dark){:root{--ink:#eef5fc;--muted:#b4c7d8;--bg:#101822;--paper:#182535;--line:#344a61;--link:#8acaff}}
*{box-sizing:border-box}
body{margin:0 auto;max-width:900px;padding:24px 16px 64px;color:var(--ink);background:var(--bg);font:17px/1.75 system-ui,sans-serif;overflow-wrap:anywhere}
header,nav,.langs,footer{display:flex;align-items:center;gap:8px;flex-wrap:wrap}
header,footer{justify-content:space-between}
a{color:var(--link);text-underline-offset:3px}
summary{cursor:pointer;color:var(--link);font-weight:600}
details{padding:10px 0}
nav a,.langs a{padding:6px 12px;border:1px solid var(--line);border-radius:7px;background:var(--paper);text-decoration:none}
nav a:hover,.langs a:hover{border-color:var(--link)}
a[aria-current]{background:#125ca3;color:white}
h1{font-size:clamp(1.5rem,4vw,2.1rem);line-height:1.35;margin:24px 0}
h2{font-size:1.25rem;margin:0}
article{scroll-margin-top:12px;background:var(--paper);border:1px solid var(--line);border-radius:12px;margin:18px 0;padding:clamp(14px,3vw,28px)}
article:target{border-color:var(--link)}
pre{overflow:auto;padding:16px;border-radius:8px;background:#102339;color:#e6f4ff;font:14px/1.6 monospace;text-align:left}
footer,.label{font-size:.9rem;color:var(--muted)}
`;
const out = new Map();
for (const [id,name] of Object.entries(langs)) {
  for (const [i,repo] of repos.entries()) {
    let title;
    const articles = types.map(type=>{
      const src = 'docs/memory/'+id+'/'+type+'.md';
      const raw = read(path.join(roots[i],src)).trim();
      const [heading,links,...parts] = raw.split('\n\n');
      if(!heading.startsWith('# '+repo+' · ') || !heading.endsWith(' · '+type) ||
         !links.startsWith('[pl2pl]') || !parts.pop().startsWith('[README]')) throw Error(src);
      title=esc(heading.split(' · ')[1]);
      const blocks=parts.join('\n\n').split('```');
      if (blocks.length!==3 || blocks[2].trim()) throw Error('Unexpected Markdown in '+src);
      const paragraphs=blocks[0].trim().split('\n\n');
      const label=paragraphs.pop();
      const code=blocks[1].slice(blocks[1].indexOf('\n')+1).trimEnd();
      return '<article id="'+type+'"><h2 dir="ltr">'+type+'</h2>\n'+
        paragraphs.map(x=>'<p>'+esc(x)+'</p>').join('\n')+
        '<div class="label" dir="ltr">'+esc(label)+'</div><pre dir="ltr" tabindex="0"><code>'+esc(code)+'</code></pre>'+
        '<footer><a href="#top">↑ '+esc(name)+'</a><a dir="ltr" href="https://github.com/aon-co-jp/'+repo+'/blob/main/'+src+'">GitHub · '+type+'.md ↗</a></footer></article>';
    });
    const projects=repos.map(r=>'<a href="'+file(id,r)+'"'+(repo===r?' aria-current="page"':'')+'>'+r+'</a>').join('\n');
    const tabs=types.map(t=>'<a href="#'+t+'">'+t+'</a>').join(' ');
    out.set('webpage/docs/'+file(id,repo),`<!doctype html>
<html lang="${id}" dir="${['ar','fa'].includes(id)?'rtl':'ltr'}">
<head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>${repo} · ${title} · ${name}</title>
<style>${css}</style></head>
<body id="top">
<header><a href="../" dir="ltr">pl2pl</a><a href="index.html">Docs / 文書</a></header>
<details><summary>🌐 ${name} · 23</summary><div class="langs">${languages(repo,id)}</div></details>
<nav dir="ltr">${projects}</nav>
<h1><bdi>${repo}</bdi> · ${title}</h1>
<nav dir="ltr">${tabs}</nav>
${articles.join('\n')}
</body></html>\n`);
  }
}
const landing='webpage/index.html';
const panel=`<!-- guides:start -->
<section class="card" id="guides">
<h2 style="margin-top:0">23言語の相互変換ガイド / Guides in 23 languages</h2>
<p>pl2pl · RFaRea · RMojo-Memory · 2RFaRea</p>
<nav style="display:grid;grid-template-columns:repeat(auto-fit,minmax(112px,1fr));gap:8px">
${languages('pl2pl',null,'/pl2pl/docs/')}
</nav>
<small class="sub">AI 翻訳・母語話者による校閲前 / AI translations awaiting native review</small>
</section>
<!-- guides:end -->`;
const page=read(landing).replace(/<!-- guides:start -->[\s\S]*?<!-- guides:end -->\n?/,'');
if(!page.includes('<h2>ダウンロード')) throw Error(landing);
out.set(landing,page.replace('<h2>ダウンロード',panel+'\n<h2>ダウンロード'));
for(const [p,html] of out)fs.writeFileSync(p,html);
console.log(out.size+' pages written');
