import react from '@vitejs/plugin-react'
import { defineConfig } from 'vite'

// JSP から読み込めるように、ファイル名を固定して WAR の中へ出力する
export default defineConfig({
  plugins: [react()],
  build: {
    outDir: '../src/main/webapp/app',
    emptyOutDir: true,
    rollupOptions: {
      input: 'src/main.tsx',
      output: { entryFileNames: 'app.js', assetFileNames: 'app[extname]' },
    },
  },
})
