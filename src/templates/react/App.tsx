import { useState, type FormEvent } from 'react'

export function App() {
  const [program, setProgram] = useState('')
  const [output, setOutput] = useState('')
  const [busy, setBusy] = useState(false)

  async function run(event: FormEvent) {
    event.preventDefault()
    setBusy(true)
    try {
      // Connect 単純呼び出し / Connect unary call
      const response = await fetch('/cobol_to.Program/Run', {
        method: 'POST',
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify({ program }),
      })
      const body: { output?: string; code?: string } = await response.json()
      setOutput(response.ok ? (body.output ?? '') : `error ${response.status}: ${body.code}`)
    } catch (error) {
      setOutput(String(error))
    } finally {
      setBusy(false)
    }
  }

  return (
    <main className="container py-4">
      <h1 className="h3">COBOL プログラムを実行 / Run a COBOL program</h1>
      <form className="input-group my-3" onSubmit={run}>
        <input className="form-control" placeholder="program (例: hello)" value={program} onChange={(e) => setProgram(e.target.value)} />
        <button type="submit" className="btn btn-primary" disabled={busy}>
          実行 / Run
        </button>
      </form>
      <pre className="p-3 bg-light">{output}</pre>
    </main>
  )
}
