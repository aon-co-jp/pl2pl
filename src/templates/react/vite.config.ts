import react from '@vitejs/plugin-react'
import { defineConfig } from 'vite'

// サーバーが配る web/ へ出力する / build into web/, which the server serves
export default defineConfig({
  plugins: [react()],
  build: { outDir: '../web', emptyOutDir: true },
})
