import { defineConfig } from 'vite';
import { resolve } from 'node:path';
import { addonFragmentsPlugin } from './src/addons/build-fragments.js';

export default defineConfig({
    plugins: [addonFragmentsPlugin()],
    server: { watch: { ignored: ['**/src-tauri/target/**'] } },
    build: {
        rollupOptions: {
            input: {
                main: resolve(import.meta.dirname, 'index.html'),
                settings: resolve(import.meta.dirname, 'settings.html'),
                menu: resolve(import.meta.dirname, 'menu.html'),
                palette: resolve(import.meta.dirname, 'palette.html'),
                todoEditor: resolve(import.meta.dirname, 'todo-editor.html'),
                addonPanel: resolve(import.meta.dirname, 'addon-panel.html'),
                tutorial: resolve(import.meta.dirname, 'tutorial.html'),
                notification: resolve(import.meta.dirname, 'notification.html'),
            },
        },
    },
});
