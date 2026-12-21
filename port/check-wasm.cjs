// Run with Node.js and the path to the generated wasm-bindgen Node module.
const assert = require('node:assert/strict');
const api = require(require('node:path').resolve(process.argv[2]));
const tags = 'h1 h2 h3 h4 h5 h6 p span div main section strong em output small title label li button'.split(' ');
let count = 0;
for (const tag of tags) {
  const html = '<' + tag + '>東京 TAG-42!</' + tag + '>';
  for (const from of ['html', 'svelte', 'vue']) {
    const src = from === 'vue' ? '<template>\r\n' + html + '\n</template>' : html;
    for (const target of ['html','svelte','vue','react','rfarea','reaxt']) {
      const actual = api.convert_from(from, src, target);
      assert.equal(actual, api.convert(html, target));
      assert.ok(actual.includes('東京 TAG-42!'));
      if (target === 'html') assert.equal(actual, html + '\n');
      count++;
    }
  }
}
for (const bad of ['<p>x</p>', '<template><p>{x}</p></template>', '<template><p>x</p></template><script>x</script>']) {
  assert.throws(() => api.convert_from('vue', bad, 'html'));
}
assert.throws(() => api.convert_from('unknown', '<p>x</p>', 'html'));
console.log('WASM passed', count, 'conversions and 4 rejections');
