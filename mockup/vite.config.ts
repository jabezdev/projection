import { readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { defineConfig, type Plugin } from 'vite'
import react from '@vitejs/plugin-react'

const PICKS = join(import.meta.dirname, 'picks.json')

function picks(): Plugin {
  return {
    name: 'mockup-picks',
    configureServer(server) {
      server.watcher.unwatch(PICKS)
      server.middlewares.use('/__picks', (req, res) => {
        if (req.method === 'POST') {
          let body = ''
          req.on('data', chunk => { body += chunk })
          req.on('end', () => {
            writeFileSync(PICKS, `${JSON.stringify(JSON.parse(body), null, 2)}\n`)
            res.end('{}')
          })
          return
        }
        res.setHeader('Content-Type', 'application/json')
        try { res.end(readFileSync(PICKS)) } catch { res.end('{}') }
      })
    },
  }
}

export default defineConfig({
  plugins: [react(), picks()],
  server: { port: 5176, strictPort: true },
  clearScreen: false,
})
