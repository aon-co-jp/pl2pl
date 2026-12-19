// Keep the guide first, even when someone prepends a release announcement.
const fs = require('node:fs');
const {execFileSync} = require('node:child_process');
const git = (...args) => execFileSync('git', args, {encoding:'utf8', maxBuffer:32*1024*1024}).trim();
const names = {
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
const types = ['README','PORTING','AGENTS','POLICY'];
const paths = Object.keys(names).flatMap(lang => types.map(type => 'docs/memory/'+lang+'/'+type+'.md'));
const tracked = new Set(git('ls-files','docs/memory').split('\n'));
const missing = paths.filter(p => !tracked.has(p));
if (missing.length) throw Error('Missing guides: '+missing.join(', '));

// Resolve ties by language and document order. Only guide changes affect recency.
const changes = new Map();
let date, rank = 0;
for (const line of git('log','--first-parent','--format=@%cs','--name-only','--','docs/memory').split('\n')) {
  if (line.startsWith('@')) { date=line.slice(1); rank++; }
  else if (line && !changes.has(line)) changes.set(line,{date,rank});
}
if (paths.some(p=>!changes.has(p))) throw Error('Incomplete guide history');
paths.sort((a,b)=>changes.get(a).rank-changes.get(b).rank);
const entries = paths.map(p=>{
  const [, ,lang,file] = p.split('/');
  return changes.get(p).date+' · ['+names[lang]+' / '+file.slice(0,-3)+']('+p+')';
});
const index='0-LATEST-GUIDES.md';
fs.writeFileSync(index,['# Interoperability guides / 相互変換ガイド','',
  '23 languages / 23言語 · README · PORTING · AGENTS · POLICY','',
  ...entries.map(x=>'- '+x),''].join('\n'));
const start='<!-- memory-guides:start -->', end='<!-- memory-guides:end -->';
for (const ja of [false,true]) {
  const file=ja?'README.japan.md':'README.md';
  let body=fs.readFileSync(file,'utf8');
  if(body.includes(start) || body.includes(end)){
    if(body.split(start).length!==2 || body.split(end).length!==2 || body.indexOf(end)<body.indexOf(start))
      throw Error('Invalid guide markers in '+file);
    body=body.slice(0,body.indexOf(start))+body.slice(body.indexOf(end)+end.length);
  }
  body=body.replace(/^(?:\r?\n)+/,'');
  const heading=ja?'23言語の相互変換ガイド':'Interoperability guides in 23 languages';
  const all=ja?'全92件を更新順で見る':'All 92 guides by latest change';
  const intro=ja?'最近更新されたガイド':'Recently updated guides';
  const lang=ja?'ja':'en';
  const nav=types.map(t=>'['+t+'](docs/memory/'+lang+'/'+t+'.md)').join(' · ');
  const pin=[start,'**['+heading+']('+index+')** · '+nav,'',
    intro+' · ['+all+']('+index+')','',...entries.slice(0,5).map(x=>'- '+x),end,'',''].join('\n');
  fs.writeFileSync(file,pin+body);
}
