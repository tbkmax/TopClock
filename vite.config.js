import { defineConfig } from 'vite';
import { resolve } from 'node:path';
import { addonFragmentsPlugin } from './src/addons/build-fragments.js';
import { settingsFragmentsPlugin } from './windows/settings/assemble.js';

export default defineConfig({
    plugins: [settingsFragmentsPlugin(), addonFragmentsPlugin()],
    server: { watch: { ignored: ['**/src-tauri/target/**'] } },
    build: {
        rollupOptions: {
            input: {
                main: resolve(import.meta.dirname, 'windows/index.html'),
                settings: resolve(import.meta.dirname, 'windows/settings.html'),
                menu: resolve(import.meta.dirname, 'windows/menu.html'),
                palette: resolve(import.meta.dirname, 'windows/palette.html'),
                todoEditor: resolve(import.meta.dirname, 'windows/todo-editor.html'),
                addonPanel: resolve(import.meta.dirname, 'windows/addon-panel.html'),
                tutorial: resolve(import.meta.dirname, 'windows/tutorial.html'),
                notification: resolve(import.meta.dirname, 'windows/notification.html'),
            },
        },
    },
});
