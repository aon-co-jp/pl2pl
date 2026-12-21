const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { spawnSync } = require('node:child_process');
const [dir, cwd] = process.argv.slice(2);
const exe = path.join(dir, 'pl2pl.exe');
function run(...args) {
  const result = spawnSync(exe, args, {
    cwd, encoding: 'utf8', timeout: 120000,
    env: { ...process.env, PL2PL_AUTO_UPDATE: '0', RMOJO_NO_UPDATE: '1' },
  });
  if (result.error) throw result.error;
  return result;
}
const test = run('test', '--out', 'results');
const log = test.stdout + test.stderr;
fs.writeFileSync(path.join(cwd, 'test.log'), log);
assert.equal(test.status, 0, log);
assert.match(log, /35\/35 .*overflow rejected: true/);
const html = '<p>東京 TAG-42!</p>';
const input = path.join(cwd, 'input');
fs.writeFileSync(input, html);
const page = run('portable', 'page-html', 'page-react', input, '--rmojo');
assert.equal(page.status, 0, page.stderr);
const react = page.stdout.replace(/\r?\n/g, '\r\n');
const inputs = { html, svelte: html, vue: '<template>' + html + '</template>', react };
for (const [from, source] of Object.entries(inputs)) {
  fs.writeFileSync(input, source);
  for (const to of ['html', 'svelte', 'vue', 'react', 'rfarea', 'reaxt']) {
    const args = ['portable', 'page-' + from, 'page-' + to, input];
    const rust = run(...args);
    const mojo = run(...args, '--rmojo');
    assert.equal(rust.status, 0, rust.stderr);
    assert.equal(mojo.status, 0, mojo.stderr);
    assert.equal(mojo.stdout, rust.stdout, from + ' to ' + to);
    assert.ok(mojo.stdout.includes('東京 TAG-42!'));
    if (to === 'html') assert.equal(mojo.stdout.trim(), html);
  }
}
for (const [from, bad] of [['html', '<p hidden>x</p>'], ['html', '<p>{x}</p>'],
  ['html', '<p><b>x</b></p>'], ['react', react + 'run();']]) {
  fs.writeFileSync(input, bad);
  const result = run('portable', 'page-' + from, 'page-html', input, '--rmojo');
  assert.equal(result.status, 2);
  assert.equal(result.stdout, '');
}
console.log('PASS 35 built-in tests, overflow rejection, 24 conversions, 4 rejected inputs');
