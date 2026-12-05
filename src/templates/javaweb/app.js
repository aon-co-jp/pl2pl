const list = document.getElementById('programs')
const output = document.getElementById('output')
list.addEventListener('click', async (event) => {
  const program = event.target.dataset.program
  if (!program) return
  const response = await fetch(`${list.dataset.base}/cobol_to.Program/Run`, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ program }),
  })
  const body = await response.json()
  output.textContent = response.ok ? body.output : `error ${response.status}: ${body.code}`
})
