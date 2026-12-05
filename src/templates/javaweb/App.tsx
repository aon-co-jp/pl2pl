import { useState } from 'react'

type Props = { base: string; programs: string[] }

export function App({ base, programs }: Props) {
  const [output, setOutput] = useState('')
  const [busy, setBusy] = useState(false)

  async function run(program: string) {
    setBusy(true)
    try {
      const response = await fetch(`${base}/cobol_to.Program/Run`, {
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
      <h1 className="h3">COBOL programs</h1>
      <div className="d-flex gap-2 flex-wrap">
        {programs.map((name) => (
          <button key={name} type="button" className="btn btn-primary" disabled={busy} onClick={() => run(name)}>
            {name}
          </button>
        ))}
      </div>
      <pre className="mt-3 p-3 bg-light">{output}</pre>
    </main>
  )
}
