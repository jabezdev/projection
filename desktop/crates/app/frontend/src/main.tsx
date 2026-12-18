import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import '@fontsource-variable/geist-mono'
import './styles/index.css'
import { startLanguage } from './i18n'

await startLanguage()
const { default: App } = await import('./app/App.tsx')
const { startDemo } = await import('./api/tauri')

startDemo()

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <App />
  </StrictMode>,
)
