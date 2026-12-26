import Alpine from 'alpinejs';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { localizeDocument, resolveLanguage, translate } from '../i18n/index.js';
import '../ui/floating-surface.css';
import '../addons/builtins/todo.css';
import './notification.css';

Alpine.data('notificationPopup', () => ({
    notice: null,
    language: 'en',
    busy: false,
    isOpen: false,
    error: '',
    receivedShow: false,
    resolutionKey: '',
    counterRemaining: 300,
    graceMinutes: 5,
    continueOnReturn: true,
    countdownTimer: null,
    dispose: [],
    t(key, vars) { return translate(this.language, key, vars); },
    resolvedKeyFor(notice) {
        return notice?.kind === 'counter' && ['notifications.counterAfkContinued', 'notifications.counterAfkReturnedStopped'].includes(notice.message_key)
            ? notice.message_key : '';
    },
    sourceName() { return this.notice?.kind === 'timer' ? this.t('addons.timer') : this.notice?.kind === 'counter' ? this.t('addons.counter') : ['todo_batch','todo'].includes(this.notice?.kind) ? this.t('addons.todo') : (this.notice?.kind || ''); },
    updateCountdown() {
        this.counterRemaining = this.notice?.kind === 'counter' && !this.resolutionKey
            ? Math.max(0, Math.ceil((this.notice.created_at_ms + this.graceMinutes * 60000 - Date.now()) / 1000))
            : 0;
        if (this.counterRemaining > 0 && !this.countdownTimer) {
            this.countdownTimer = setInterval(() => this.updateCountdown(), 1000);
        } else if (this.counterRemaining === 0 && this.countdownTimer) {
            clearInterval(this.countdownTimer);
            this.countdownTimer = null;
        }
    },
    counterTime() { return `${Math.floor(this.counterRemaining / 60)}:${String(this.counterRemaining % 60).padStart(2, '0')}`; },
    counterProgress() { return Math.min(100, this.counterRemaining / (this.graceMinutes * 60) * 100); },
    async init() {
        const locale = await invoke('get_system_locale').catch(() => navigator.language || 'en');
        const settings = await invoke('get_settings');
        this.graceMinutes = settings.counter_afk_grace_minutes || 5;
        this.continueOnReturn = settings.counter_afk_continue_on_return ?? true;
        this.language = resolveLanguage(settings.language, locale);
        document.documentElement.lang = this.language;
        localizeDocument(this.language);
        this.dispose.push(await listen('clock-settings-changed', (event) => {
            this.language = resolveLanguage(event.payload.language, locale);
            this.graceMinutes = event.payload.counter_afk_grace_minutes || 5;
            this.continueOnReturn = event.payload.counter_afk_continue_on_return ?? true;
            this.updateCountdown();
            document.documentElement.lang = this.language;
            localizeDocument(this.language);
        }));
        this.dispose.push(await listen('notification-show', (event) => { this.receivedShow = true; this.notice = event.payload; this.resolutionKey = this.resolvedKeyFor(this.notice); this.error = ''; this.updateCountdown(); this.reveal(); }));
        this.dispose.push(await listen('notification-resolved', (event) => {
            if (event.payload?.id !== this.notice?.id) return;
            this.resolutionKey = event.payload.message_key;
            this.updateCountdown();
        }));
        this.dispose.push(await listen('notification-reveal', () => this.reveal()));
        const active = await invoke('get_active_notification');
        if (!this.receivedShow) {
            this.notice = active;
            if (active) {
                this.resolutionKey = this.resolvedKeyFor(active);
                this.updateCountdown();
                this.reveal();
            }
        }
        this.updateCountdown();
    },
    reveal() {
        this.isOpen = false;
        requestAnimationFrame(() => requestAnimationFrame(() => { this.isOpen = true; }));
    },
    destroy() { this.dispose.forEach((unlisten) => unlisten()); clearInterval(this.countdownTimer); },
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
