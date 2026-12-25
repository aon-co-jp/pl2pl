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

const labels = {
  "ja": [
    "操作説明編",
    "開発編",
    "リポジトリのルートで実行し、出力を確認してください。"
  ],
  "en": [
    "User guide",
    "Developer guide",
    "Run these commands from the repository root and check the output."
  ],
  "ar": [
    "دليل الاستخدام",
    "دليل التطوير",
    "نفّذ الأوامر من المجلد الرئيسي للمستودع وتحقق من الناتج."
  ],
  "fa": [
    "راهنمای کاربر",
    "راهنمای توسعه",
    "دستورها را در پوشهٔ اصلی مخزن اجرا و خروجی را بررسی کنید."
  ],
  "uk": [
    "Посібник користувача",
    "Посібник розробника",
    "Виконайте команди в кореневій теці репозиторію й перевірте результат."
  ],
  "es": [
    "Guía de uso",
    "Guía de desarrollo",
    "Ejecuta los comandos desde la raíz del repositorio y comprueba el resultado."
  ],
  "fr": [
    "Guide d’utilisation",
    "Guide de développement",
    "Exécutez les commandes à la racine du dépôt et vérifiez le résultat."
  ],
  "de": [
    "Bedienungsanleitung",
    "Entwicklerhandbuch",
    "Führen Sie die Befehle im Stammverzeichnis des Repositorys aus und prüfen Sie die Ausgabe."
  ],
  "pt": [
    "Guia de uso",
    "Guia de desenvolvimento",
    "Execute os comandos na raiz do repositório e confira a saída."
  ],
  "it": [
    "Guida all’uso",
    "Guida allo sviluppo",
    "Esegui i comandi nella cartella principale del repository e controlla il risultato."
  ],
  "zh-CN": [
    "使用指南",
    "开发指南",
    "在仓库根目录执行命令并检查输出。"
  ],
  "zh-TW": [
    "操作指南",
    "開發指南",
    "請在儲存庫根目錄執行指令並檢查輸出。"
  ],
  "ko": [
    "사용 설명서",
    "개발자 안내서",
    "저장소 최상위 디렉터리에서 명령을 실행하고 출력을 확인하세요."
  ],
  "ru": [
    "Руководство пользователя",
    "Руководство разработчика",
    "Выполните команды в корневом каталоге репозитория и проверьте результат."
  ],
  "hi": [
    "उपयोगकर्ता मार्गदर्शिका",
    "डेवलपर मार्गदर्शिका",
    "रिपॉज़िटरी की मूल डायरेक्टरी में कमांड चलाएँ और आउटपुट जाँचें।"
  ],
  "id": [
    "Panduan pengguna",
    "Panduan pengembang",
    "Jalankan perintah dari direktori utama repositori dan periksa hasilnya."
  ],
  "vi": [
    "Hướng dẫn sử dụng",
    "Hướng dẫn phát triển",
    "Chạy các lệnh trong thư mục gốc của kho mã và kiểm tra kết quả."
  ],
  "th": [
    "คู่มือการใช้งาน",
    "คู่มือนักพัฒนา",
    "เรียกใช้คำสั่งในไดเรกทอรีรากของคลังโค้ดแล้วตรวจสอบผลลัพธ์"
  ],
  "tr": [
    "Kullanım kılavuzu",
    "Geliştirici kılavuzu",
    "Komutları deponun kök dizininde çalıştırıp çıktıyı kontrol edin."
  ],
  "pl": [
    "Instrukcja obsługi",
    "Poradnik programisty",
    "Uruchom polecenia w katalogu głównym repozytorium i sprawdź wynik."
  ],
  "nl": [
    "Gebruikershandleiding",
    "Ontwikkelaarshandleiding",
    "Voer de opdrachten uit in de hoofdmap van de repository en controleer de uitvoer."
  ],
  "bn": [
    "ব্যবহার নির্দেশিকা",
    "ডেভেলপার নির্দেশিকা",
    "রিপোজিটরির মূল ডিরেক্টরিতে কমান্ড চালিয়ে ফলাফল যাচাই করুন।"
  ],
  "sv": [
    "Användarhandbok",
    "Utvecklarhandbok",
    "Kör kommandona i kodförrådets rotkatalog och kontrollera resultatet."
  ]
};
const demos = [
  "cargo run --locked --bin pl2pl -- portable rmojo mem-rust tests/buffers.mojo > sample.rs\nrustc --edition 2021 sample.rs -o sample\n./sample\n# → 90, -1, 120, 305419896",
  "cargo run --locked --no-default-features --features memory --example memory\n# → 305419896",
  "cargo build --release --locked\npython3 - <<'PY'\nimport rmem\nwith rmem.buffer(4) as h:\n    rmem.write_u32_le(h, 0, 305419896)\n    print(rmem.read_u32_le(h, 0))\nPY\n# → 305419896",
  "printf '305419896\\n' | cargo run --locked --quiet -- --reverse --format u32le | od -An -tx1\n# → 78 56 34 12"
];
const repos = ['pl2pl','RFaRea','RMojo-Memory','2RFaRea'];
const guides=[...repos];
repos.push('RMojo','RFastAPI','RPoem','RPoRea');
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
section{margin-top:2rem;border-top:2px solid var(--link);padding-top:1rem}h2{font-size:1.4rem;margin:0 0 12px}article h3{margin:0}
article{scroll-margin-top:12px;background:var(--paper);border:1px solid var(--line);border-radius:12px;margin:18px 0;padding:clamp(14px,3vw,28px)}
article:target{border-color:var(--link)}
table{display:block;overflow:auto}td,th{padding:.35em;border:1px solid var(--line)}pre{direction:ltr;overflow:auto;padding:16px;border-radius:8px;background:#102339;color:#e6f4ff;font:14px/1.6 monospace;text-align:left}
.walk{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(215px,100%),1fr));gap:10px;margin:16px 0}
.walk div,.doclist a{display:block;background:var(--paper);border:1px solid var(--line);border-radius:10px;padding:12px}
.walk svg{display:block;height:75px;width:100%;margin-bottom:8px}
.doclist{padding:0;list-style:none}.doclist li{margin:8px 0}.doclist a:hover{border-color:var(--link)}
.doclist small{display:block;color:var(--muted)}main p,article p{max-width:74ch}
main li,article li{margin-block:.45em}main h2,article h2{margin-block:1.65em .55em}th{background:var(--bg)}
footer,.label{font-size:.9rem;color:var(--muted)}
`;
const out = new Map();
const {execFileSync}=require('node:child_process');
const MarkdownIt=require('markdown-it');
const git=(...a)=>execFileSync('git',a,{encoding:'utf8',maxBuffer:64*1024*1024});
const current=process.argv[2];
if(!repos.includes(current))throw Error('Expected '+repos.join(', '));
const categories={
 usage:'操作説明書 / User guide',
 development:'開発編 / Development',
 security:'セキュリティ / Security',
 porting:'移植・変換 / Porting',
 history:'更新履歴 / History',
 other:'その他 / Other'
};
function classify(file,text){
 const override=text.slice(0,500).match(/^<!--\s*category:\s*([a-z]+)\s*-->\s*$/mi);
 if(override){
   if(!Object.hasOwn(categories,override[1]))throw Error('Invalid category in '+file);
   return override[1];
 }
 const rules=[
 ['history',/history|changelog|archive|resume|release[-_ ]?notes|更新履歴|変更履歴/i],
 ['security',/security|privacy|threat|vulnerab|policy|authentication|permission|セキュリティ|脆弱性|権限|認証|安全性/i],
 ['porting',/porting|migration|interop|conversion|移植|互換性|相互変換/i],
 ['usage',/readme|manual|usage|tutorial|quick[- ]?start|install|guide|examples?|faq|操作説明|使い方|入門|導入/i],
 ['development',/agents|contribut|design|development|developer|architecture|build|testing|research|claude|gemini|開発|設計|実装/i]
 ];
 for(const key of [path.basename(file),file.split('/').slice(0,-1).join('/'),text.match(/^#\s+(.+)$/m)?.[1]||'']){
   const match=rules.find(([,re])=>re.test(key));
   if(match)return match[0];
 }
 return 'other';
}
const assert=require('node:assert/strict');
assert.equal(classify('docs/SECURITY.md',''),'security');
assert.equal(classify('docs/foo.md','# 操作説明書'),'usage');
assert.equal(classify('docs/AGENTS.md',''),'development');
assert.equal(classify('docs/README.md','<!-- category: security -->'),'security');
const revision=git('rev-parse','HEAD').trim();
const tracked=git('ls-files','-z').split('\0').filter(p=>/\.md$/i.test(p)&&(!p.includes('/')||p.startsWith('docs/')||p.startsWith('.github/SECURITY')));
const sourceBase='https://github.com/aon-co-jp/'+current+'/blob/main/';
const encodePath=p=>p.split('/').map(encodeURIComponent).join('/');
const docFile=p=>current+'-doc-'+require('node:crypto').createHash('sha256').update(p).digest('hex').slice(0,20)+'.html';
const pages=new Map(tracked.map(p=>[p,docFile(p)]));
const files=new Map();
for(const p of tracked){
 if(!fs.lstatSync(p).isFile())throw Error('Not a regular document: '+p);
 files.set(p,read(p));
}
function render(text,src){
 const md=new MarkdownIt({html:false,linkify:false});
 md.renderer.rules.image=(tokens,i)=>esc(tokens[i].content);
 const link=md.renderer.rules.link_open;
 md.renderer.rules.link_open=(tokens,i,options,env,self)=>{
   const token=tokens[i],href=token.attrGet('href')||'';
   if(!/^(https?:|mailto:|#)/i.test(href)){
     const p=path.posix.normalize(path.posix.join(path.posix.dirname(src),href.split('#')[0]));
     token.attrSet('href',pages.get(p)||sourceBase+encodePath(p));
   }
   return link?link(tokens,i,options,env,self):self.renderToken(tokens,i,options);
 };
 return md.render(text.replace(/^<!-- category: [a-z]+ -->\s*/,''));
}
const security=["セキュリティ","Security","الأمان","امنیت","Безпека","Seguridad","Sécurité","Sicherheit","Segurança","Sicurezza","安全","安全性","보안","Безопасность","सुरक्षा","Keamanan","Bảo mật","ความปลอดภัย","Güvenlik","Bezpieczeństwo","Beveiliging","নিরাপত্তা","Säkerhet"];
const catalog=current+'-catalog.html';
const projectNav=repos.map(r=>'<a href="'+r+'-catalog.html">'+r+'</a>').join(' ');
const updated=new Map();
let date='';
for(const row of git('log','--first-parent','--format=@%cs','--name-only','--','*.md').split('\n')){
 if(row.startsWith('@'))date=row.slice(1);
 else if(files.has(row)&&!updated.has(row))updated.set(row,date);
}
const groups=Object.fromEntries(Object.keys(categories).map(c=>[c,[]]));
for(const p of new Set([...updated.keys(),...tracked])){
 const text=files.get(p),cat=classify(p,text);
 const name=esc(p);
 const url=pages.get(p);
 const heading=esc((text.match(/^#\s+(.+)$/m)?.[1]||p).slice(0,120));
 groups[cat].push('<li><a href="'+url+'"><bdi>'+heading+'</bdi><small dir="ltr">'+(updated.get(p)||'')+' · '+name+'</small></a></li>');
 out.set('docs/'+url,'<!doctype html><html lang="'+(p.match(/(?:memory|i18n)\/([a-zA-Z-]+)\//)?.[1]||(/\.ja(pan)?\.md$/.test(p)?'ja':'en'))+'"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>'+current+' · '+name+'</title><style>'+css+'table{display:block;overflow:auto}td,th{padding:.4rem;border:1px solid var(--line)}body{overflow-wrap:anywhere}</style><body><nav><a href="'+catalog+'#'+cat+'">'+categories[cat]+'</a><a href="'+sourceBase+encodePath(p)+'">GitHub</a></nav><main dir="auto">'+render(text,p)+'</main></body></html>');
 if(!p.includes('/')||/^docs\/(INTEROP-STACKS|C2RUST-PORTING)(\.ja)?\.md$/.test(p)){
   const key=(current==='pl2pl'?'':current+'-')+path.basename(p);
   if(/^[a-zA-Z0-9.-]+\.md$/.test(key))out.set('docs/source/'+key,text);
 }
}
const nav=Object.entries(categories).map(([key,name])=>'<a href="#'+key+'">'+name+' ('+groups[key].length+')</a>').join(' ');
const sections=Object.entries(categories).map(([key,name])=>'<section id="'+key+'"><h2>'+name+'</h2><ul class="doclist">'+groups[key].join('\n')+'</ul></section>').join('\n');
const directions="<aside class=\"walk\"><div><svg viewBox=\"0 0 200 100\" role=\"img\" aria-label=\"マウスの左側の青いボタンを1回押す\">\n<g stroke=\"#173959\" stroke-width=\"3\" fill=\"#f8fbff\"><rect x=\"68\" y=\"9\" width=\"64\" height=\"84\" rx=\"31\"/><path fill=\"#1686e2\" d=\"M100 9Q68 9 68 42V46H100Z\"/><path d=\"M100 9V46M68 46H132\"/><rect x=\"95\" y=\"20\" width=\"10\" height=\"20\" rx=\"5\"/></g>\n<path stroke=\"#1686e2\" stroke-width=\"4\" stroke-linecap=\"round\" d=\"M44 12l11 9m-19 9 14 2M62 4l3 10\"/>\n<text x=\"144\" y=\"47\" font-size=\"23\" font-weight=\"bold\" fill=\"currentColor\">×1</text></svg><b>1　項目をクリック</b><br>「操作説明書」など、読みたい分類を選びます。</div><div><svg viewBox=\"0 0 200 100\" role=\"img\" aria-label=\"中央のホイールで一覧を上下に動かし、必要なファイルにチェックを付ける\">\n<g stroke=\"#183957\" stroke-width=\"3\" fill=\"#f8fbff\"><rect x=\"24\" y=\"10\" width=\"57\" height=\"81\" rx=\"28\"/><path d=\"M52 10V47M24 47H81\"/><rect x=\"46\" y=\"21\" width=\"12\" height=\"19\" rx=\"6\" fill=\"#ffb332\"/><rect x=\"119\" y=\"19\" width=\"61\" height=\"62\" rx=\"6\"/><path d=\"M145 37H169M145 61H169\"/></g>\n<path fill=\"none\" stroke=\"#1686e2\" stroke-width=\"4\" d=\"M99 20V80M91 30L99 20L107 30M91 70L99 80L107 70M126 36L131 41L139 30\"/><rect x=\"127\" y=\"55\" width=\"11\" height=\"11\" stroke=\"#56748c\" stroke-width=\"2\" fill=\"none\"/></svg><b>2　一覧をスクロール</b><br>ホイールを回し、日付と文書名を確認します。</div><div><svg viewBox=\"0 0 200 100\" role=\"img\" aria-label=\"リンクをクリック\"><rect x=\"16\" y=\"17\" width=\"158\" height=\"57\" rx=\"9\" fill=\"#e5f2ff\" stroke=\"#095ba7\" stroke-width=\"2\"/><path d=\"M34 37H145M34 52H96\" stroke=\"#095ba7\" stroke-width=\"5\"/><path d=\"M111 43L149 65L134 68L142 86L132 91L124 73L111 83Z\" fill=\"white\" stroke=\"#173959\" stroke-width=\"3\"/></svg><b>3　文書名をクリック</b><br>文書の上にある分類名を押すと一覧に戻れます。</div></aside>";
out.set('docs/'+catalog,'<!doctype html><html lang="ja"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>'+current+' · 文書 / Docs</title><style>'+css+'</style><body><a href="../">pl2pl</a><h1>'+current+' · 文書 / Docs</h1><nav>'+projectNav+'</nav><p>'+revision.slice(0,12)+' · '+tracked.length+' documents</p><nav>'+nav+'</nav>'+directions+'<p><a href="ja.html#mouse-help">pl2pl の図解付き操作説明書 / Illustrated controls</a></p><details><summary>pl2pl · 23 languages / 23言語</summary><div class="langs">'+languages(guides.includes(current)?current:"pl2pl",null)+'</div></details>'+sections+'</body></html>');
console.log(current,revision,tracked.length,'documents');


let gui='';
if(current==='pl2pl'){
  const base='webpage/converter/';
  const library=path.join(__dirname,'node_modules/fflate/');
  const worker='/*'+read(library+'LICENSE')+'*/\n'+read(library+'umd/index.js')+'\n'+read(base+'worker.js');
  if(/<\/script/i.test(worker))throw Error('Unexpected script terminator');
  gui=read(base+'picker.html')+'<script type="text/plain" id="converter-worker">'+worker+'</script><script>'+read(base+'formula.js')+'\n'+read(base+'profiles.js')+'\n'+read(base+'client.js')+'</script>';
  gui='<script type="application/octet-stream" id="converter-wasm">'+fs.readFileSync(base+'target/wasm32-unknown-unknown/release/pl2pl_browser.wasm').toString('base64')+'</script>'+gui;
}
if(guides.includes(current)) for (const [id,name] of Object.entries(langs)) {
  const repo=current, i=guides.indexOf(repo);
  const [user,dev,instruction]=labels[id];
  const safe=security[Object.keys(langs).indexOf(id)];
  let title=repo;
  const articles=types.map(type=>{
    const src='docs/memory/'+id+'/'+type+'.md';
    const raw=files.get(src);
    if(!raw)throw Error('Missing '+src);
    if(type==='README')title=esc(raw.split('\n')[0].split(' · ')[1]||name);
    const body=raw.replace(/^# [^\n]*\n/,'').replace(/^\[pl2pl\].*$/m,'').replace(/^\[README\]\(README.md\).*$/m,'');
    return '<article id="'+type+'"><h3 dir="ltr">'+type+'</h3>'+render(body,src)+'<footer><a href="#top">↑ '+name+'</a><a href="'+sourceBase+src+'">GitHub · '+type+'</a></footer></article>';
  });
  const projects=guides.map(r=>'<a href="'+file(id,r)+'"'+(repo===r?' aria-current="page"':'')+'>'+r+'</a>').join(' ');
    const tabs=types.slice(1,3).map(t=>'<a href="#'+t+'">'+t+'</a>').join(' ');
    out.set('docs/'+file(id,repo),`<!doctype html>
<html lang="${id}" dir="${['ar','fa'].includes(id)?'rtl':'ltr'}">
<head><meta charset="utf-8"><meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'unsafe-inline' 'wasm-unsafe-eval'; worker-src blob:; style-src 'unsafe-inline'; connect-src 'none'; form-action 'none'; base-uri 'none'"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>${repo} · ${title} · ${name}</title>
<style>${css}</style></head>
<body id="top">
<header><a href="../" dir="ltr">pl2pl</a><a href="${catalog}">Docs / 文書</a></header>
<details><summary>🌐 ${name} · 23</summary><div class="langs">${languages(repo,id)}</div></details>
<nav dir="ltr">${projects}</nav>
<h1><bdi>${repo}</bdi> · ${title}</h1>
<nav><a href="#usage">${user}</a><a href="#development">${dev}</a><a href="#security">${safe}</a></nav>
<section id="usage">
<h2>01 · ${user}</h2>
${id==="ja" && repo==="pl2pl" ? gui+"<h3>コマンドで変換する場合</h3>" : ""}
${repo==="pl2pl" && id!=="ja" ? articles[0] : ""}
<p>${instruction}</p>
<a href="https://github.com/aon-co-jp/${repo}">GitHub · ${repo}</a>
<pre dir="ltr" tabindex="0"><code>${esc(demos[i])}</code></pre>
${repo==="pl2pl" && id!=="ja" ? "" : articles[0]}
</section>
<section id="development">
<h2>02 · ${dev}</h2>
<nav dir="ltr">${tabs}</nav>
${articles.slice(1,3).join('\n')}
</section>
<section id="security"><h2>03 · ${safe}</h2>${articles[3]}</section>
</body></html>\n`);
  }

if(current==='pl2pl'){
const menu='<section id="automatic-docs"><h2>文書を探す / Browse documentation</h2><p>'+nav.replaceAll('href="#','href="/pl2pl/docs/pl2pl-catalog.html#')+'</p><p>'+projectNav.replaceAll('href="','href="/pl2pl/docs/')+'</p></section>';
const landing='webpage/index.html';
const panel=`<!-- guides:start -->
<section class="card" id="guides">
<h2 style="margin-top:0">23言語の相互変換ガイド / Guides in 23 languages</h2>
<p>pl2pl · RFaRea · RMojo-Memory · 2RFaRea</p>
<div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,290px),1fr));gap:10px 24px">
${Object.entries(langs).map(([id,name])=>'<div lang="'+id+'" dir="'+(['ar','fa'].includes(id)?'rtl':'ltr')+'" style="border-top:1px solid var(--line);padding-top:6px"><strong>'+name+'</strong><br><a hreflang="'+id+'" href="/pl2pl/docs/'+id+'.html#usage">'+labels[id][0]+'</a> · <a hreflang="'+id+'" href="/pl2pl/docs/'+id+'.html#development">'+labels[id][1]+'</a> · <a hreflang="'+id+'" href="/pl2pl/docs/'+id+'.html#security">'+security[Object.keys(langs).indexOf(id)]+'</a></div>').join('\n')}
</div>
<small class="sub">AI 翻訳・母語話者による校閲前 / AI translations awaiting native review</small>
</section>
<!-- guides:end -->`;
const page=read(landing).replace(/<!-- guides:start -->[\s\S]*?<!-- guides:end -->\n?/,'');
const downloadHeading=/<h2[^>]*>ダウンロード/;
if(!downloadHeading.test(page)) throw Error(landing);
out.set("index.html",page.replace(downloadHeading,heading=>menu+panel+'\n'+heading));

out.set('docs/index.html',read('webpage/docs/index.html').replace('<section>',menu+'<section>'));
}
const output=process.argv[3];
if(!output)throw Error('Specify an output directory');
for(const [filePath,html] of out){
 const dest=path.join(output,filePath);
 fs.mkdirSync(path.dirname(dest),{recursive:true});
 fs.writeFileSync(dest,html);
}
fs.writeFileSync(path.join(output,'revision.txt'),revision+'\n');
