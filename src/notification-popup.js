import Alpine from 'alpinejs';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { resolveLanguage, translate } from './i18n/index.js';
import './floating-surface.css';
import './addons/builtins/todo.css';
import './notification.css';

Alpine.data('notificationPopup', () => ({
    notice: null,
    language: 'en',
    busy: false,
    isOpen: false,
    error: '',
    receivedShow: false,
    dispose: [],
    t(key) { return translate(this.language, key); },
    sourceName() { return this.notice?.kind === 'timer' ? this.t('addons.timer') : (this.notice?.kind || ''); },
    async init() {
        const locale = await invoke('get_system_locale').catch(() => navigator.language || 'en');
        const settings = await invoke('get_settings');
        this.language = resolveLanguage(settings.language, locale);
        document.documentElement.lang = this.language;
        this.dispose.push(await listen('clock-settings-changed', (event) => {
            this.language = resolveLanguage(event.payload.language, locale);
            document.documentElement.lang = this.language;
        }));
        this.dispose.push(await listen('notification-show', (event) => { this.receivedShow = true; this.notice = event.payload; this.error = ''; this.reveal(); }));
        this.dispose.push(await listen('notification-reveal', () => this.reveal()));
        const active = await invoke('get_active_notification');
        if (!this.receivedShow) { this.notice = active; if (active) this.reveal(); }
    },
    reveal() {
        this.isOpen = false;
        requestAnimationFrame(() => requestAnimationFrame(() => { this.isOpen = true; }));
    },
    destroy() { this.dispose.forEach((unlisten) => unlisten()); },
    async act(action) {
        if (!this.notice || this.busy) return;
        const id = this.notice.id;
        this.busy = true;
        try {
            await invoke('notification_action', { id, action });
            if (this.notice?.id === id) this.notice = null;
        } catch (error) { this.error = String(error); }
        finally { this.busy = false; }
    },
}));
Alpine.start();
