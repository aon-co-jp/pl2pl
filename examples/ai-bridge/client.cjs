const {execFile} = require('node:child_process')
const {promisify} = require('node:util')
const path = require('node:path')

async function predict(model, features) {
  if (!Array.isArray(features) || features.length !== 4 || !features.every(Number.isFinite))
    throw new TypeError('expected four finite numbers')
  const {stdout} = await promisify(execFile)(process.env.PL2PL_PYTHON || 'python3',
    [path.join(__dirname, 'infer.py'), model, ...features.map(String)], {timeout:30000})
  return stdout.trim()
}
module.exports = {predict}
