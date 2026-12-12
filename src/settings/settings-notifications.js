import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

const defaultTimer = () => ({ mode: 'inherit', sound: 'inherit', always_read: false });

export const notificationMethods = {
    async initNotifications() {
        this.settings.notifications.addons.timer ??= defaultTimer();
        this.notificationDispose = await listen('notifications-changed', () => this.reloadNotifications());
        await this.reloadNotifications();
    },
    async reloadNotifications() {
        const request = ++this.notificationRequest;
        try {
            const notifications = await invoke('list_notifications');
            if (request !== this.notificationRequest) return;
            this.notifications = notifications;
        } catch (error) { this.error = String(error); }
    },
    notificationTime(item) {
        return new Intl.DateTimeFormat(this.language, { dateStyle: 'medium', timeStyle: 'short' }).format(new Date(item.delivered_at_ms ?? item.created_at_ms));
    },
    notificationSource(item) { return item.kind === 'timer' ? this.t('addons.timer') : item.kind; },
    notificationMessage(item) { return this.t(item.message_key); },
    async notificationCommand(command, id) {
        try { await invoke(command, { id }); await this.reloadNotifications(); }
        catch (error) { this.error = String(error); }
    },
    async clearNotifications() {
        if (this.clearingNotifications || !window.confirm(this.t('notifications.clearAllConfirm'))) return;
        this.clearingNotifications = true;
        try { await invoke('clear_all_notifications'); await this.reloadNotifications(); }
        catch (error) { this.error = String(error); }
        finally { this.clearingNotifications = false; }
    },
    async testNotification() {
        if (!await this.saveController.flush()) return;
        try { await invoke('test_notification'); await this.reloadNotifications(); }
        catch (error) { this.error = String(error); }
    },
};
