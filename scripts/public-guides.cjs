// Run from the repository root. Only the marked plain-text sections are public.
const fs = require('node:fs');
const escape = s => s.replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;');
const ids = ['README', 'PORTING', 'AGENTS', 'POLICY'];
const start = '<!-- public-guide -->';
const end = '<!-- /public-guide -->';

function section(id, lang) {
  const path = id + (lang === 'ja' ? '.japan.md' : '.md');
  const text = fs.readFileSync(path, 'utf8').replaceAll('\r\n', '\n');
  const [before, tail, extra] = text.split(start);
  if (!tail || extra !== undefined || before.includes(end) || text.split(end).length !== 2)
    throw Error('Invalid public markers in ' + path);
  const lines = tail.split(end)[0].trim().split('\n');
  if (lines.length !== 3 || !lines[0].startsWith('## ') || lines[1] || !lines[2])
    throw Error('Expected a heading and one paragraph in ' + path);
  const title = escape(lines[0].slice(3));
  const body = escape(lines[2]).replace(/\x60([^\x60]+)\x60/g, '<code>$1</code>');
  return {title, body};
}

let html = '<section id="pl2pl-public-guides"><h3>操作ガイド / User guides</h3>';
for (const id of ids) {
  const ja = section(id, 'ja'), en = section(id, 'en');
  html += '<details id="guide-' + id.toLowerCase() + '"><summary style="cursor:pointer;padding:0.45em 0"><b>' +
    id + '</b> · ' + ja.title + ' / ' + en.title + '</summary><p lang="ja">' +
    ja.body + '</p><p lang="en">' + en.body + '</p></details>';
}
process.stdout.write(html + '</section>');
