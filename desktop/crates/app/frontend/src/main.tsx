import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import '@fontsource-variable/geist-mono'
import './styles/index.css'
import App from './app/App.tsx'
import { startDemo } from './api/tauri'
import { startDisplay } from './ui/display/displayStore'

startDemo()
startDisplay()

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <App />
  </StrictMode>,
)
