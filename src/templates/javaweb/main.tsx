import 'bootstrap/dist/css/bootstrap.min.css'
import { createRoot } from 'react-dom/client'
import { App } from './App'

const root = document.getElementById('root')
if (root) {
  const programs = (root.dataset.programs ?? '').split(',').filter(Boolean)
  createRoot(root).render(<App base={root.dataset.base ?? ''} programs={programs} />)
}
