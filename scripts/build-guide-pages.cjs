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
section{margin-top:2rem;border-top:2px solid var(--link);padding-top:1rem}h2{font-size:1.4rem;margin:0 0 12px}article h3{margin:0}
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
      return '<article id="'+type+'"><h3 dir="ltr">'+type+'</h3>\n'+
        paragraphs.map(x=>'<p>'+esc(x)+'</p>').join('\n')+
        '<div class="label" dir="ltr">'+esc(label)+'</div><pre dir="ltr" tabindex="0"><code>'+esc(code)+'</code></pre>'+
        '<footer><a href="#top">↑ '+esc(name)+'</a><a dir="ltr" href="https://github.com/aon-co-jp/'+repo+'/blob/main/'+src+'">GitHub · '+type+'.md ↗</a></footer></article>';
    });
    const projects=repos.map(r=>'<a href="'+file(id,r)+'"'+(repo===r?' aria-current="page"':'')+'>'+r+'</a>').join('\n');
    const [user,dev,instruction]=labels[id];
    const tabs=types.slice(1).map(t=>'<a href="#'+t+'">'+t+'</a>').join(' ');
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
<nav><a href="#usage">${user}</a><a href="#development">${dev}</a></nav>
<section id="usage">
<h2>01 · ${user}</h2>
<p>${instruction}</p>
<a href="https://github.com/aon-co-jp/${repo}">GitHub · ${repo}</a>
<pre dir="ltr" tabindex="0"><code>${esc(demos[i])}</code></pre>
${articles[0]}
</section>
<section id="development">
<h2>02 · ${dev}</h2>
<nav dir="ltr">${tabs}</nav>
${articles.slice(1).join('\n')}
</section>
</body></html>\n`);
  }
}
const landing='webpage/index.html';
const panel=`<!-- guides:start -->
<section class="card" id="guides">
<h2 style="margin-top:0">23言語の相互変換ガイド / Guides in 23 languages</h2>
<p>pl2pl · RFaRea · RMojo-Memory · 2RFaRea</p>
<div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,290px),1fr));gap:10px 24px">
${Object.entries(langs).map(([id,name])=>'<div lang="'+id+'" dir="'+(['ar','fa'].includes(id)?'rtl':'ltr')+'" style="border-top:1px solid var(--line);padding-top:6px"><strong>'+name+'</strong><br><a hreflang="'+id+'" href="/pl2pl/docs/'+id+'.html#usage">'+labels[id][0]+'</a> · <a hreflang="'+id+'" href="/pl2pl/docs/'+id+'.html#development">'+labels[id][1]+'</a></div>').join('\n')}
</div>
<small class="sub">AI 翻訳・母語話者による校閲前 / AI translations awaiting native review</small>
</section>
<!-- guides:end -->`;
const page=read(landing).replace(/<!-- guides:start -->[\s\S]*?<!-- guides:end -->\n?/,'');
if(!page.includes('<h2>ダウンロード')) throw Error(landing);
out.set(landing,page.replace('<h2>ダウンロード',panel+'\n<h2>ダウンロード'));
for(const [p,html] of out)fs.writeFileSync(p,html);
console.log(out.size+' pages written');
