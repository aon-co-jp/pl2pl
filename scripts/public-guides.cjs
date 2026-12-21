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
// Link to a branch, never a snapshot. Only list existing separate Japanese files.
const projects = [
  ['pl2pl', 'stars-loop-fix', ids],
  ['2RFaRea', 'main', ids],
  ['RMojo-Memory', 'main', ['README', 'PORTING', 'POLICY']],
  ...['RMojo', 'RFaRea', 'RFastAPI', 'Reaxt', 'open-cosmo', 'RPoem', 'RPoRea']
    .map(name => [name, 'main', ['README']]),
];

function documentLinks([repo, branch, japanese]) {
  const root = 'https://github.com/aon-co-jp/' + repo + '/blob/' + branch + '/';
  return '<div style="margin:0.8em 0"><b>' + repo + '</b> <small>(' + branch +
    ')</small><div style="display:flex;flex-wrap:wrap;gap:0.5em 1.4em">' +
    ids.map(id => {
      const url = root + id;
      const links = japanese.includes(id)
        ? '<a href="' + url + '.japan.md" hreflang="ja">日本語</a> / <a href="' +
          url + '.md" hreflang="en">English</a>'
        : '<a href="' + url + '.md">共通ファイル / Shared file</a>';
      return '<div>' + id + '<br>' + links + '</div>';
    }).join('') + '</div></div>';
}

html += '<div id="pl2pl-github-docs"><h3>GitHub 最新文書 / Latest documents on GitHub</h3>' +
  '<p>各リンクは表示中のブランチの最新版を開きます。 / Links open the latest revision on the indicated branch.</p>' +
  documentLinks(projects[0]) +
  '<details><summary style="cursor:pointer">姉妹プロジェクトの文書 / Related project documents</summary>' +
  projects.slice(1).map(documentLinks).join('') + '</details></div>';
process.stdout.write(html + '</section>');
