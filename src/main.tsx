import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import { GlassSystemProvider } from 'open-glass-ui'
import 'open-glass-ui/styles.css'
import App from './App'
import './index.css'

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <GlassSystemProvider
      theme={{ appearance: 'system', defaultAppearance: 'dark', theme: { preset: 'cobalt' } }}
    >
      <App />
    </GlassSystemProvider>
  </StrictMode>,
)
