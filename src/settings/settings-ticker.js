// WebView2 can report a hidden native window as a visible document.
export function createSettingsTicker(window, tick, {
    schedule = setInterval,
    cancel = clearInterval,
} = {}) {
    let timer = null;
    let request = 0;
    return {
        get running() { return timer !== null; },
        async refresh() {
            const current = ++request;
            const [visible, minimized] = await Promise.all([window.isVisible(), window.isMinimized()]);
            if (current !== request) return;
            if (visible && !minimized) {
                if (timer === null) {
                    timer = schedule(tick, 200);
                    tick();
                }
            } else {
                cancel(timer);
                timer = null;
            }
        },
    };
}

// Todo completion and archive state continue to age while Settings is visible.
export const createTickerMethods = (getTicker) => ({
    async syncSettingsTicker() {
        try {
            await getTicker().refresh();
        } catch (error) {
            console.error('Could not check Settings window visibility:', error);
        }
    },

    updateSettingsTime() {
        if (!getTicker()?.running) return;
        const now = new Date();
        this.todoNowMs = now.getTime();
        const archiveMinute = Math.floor(this.todoNowMs / 60_000);
        if (this.todoArchiveOpen && this.todoArchiveMinute !== archiveMinute) {
            this.todoArchiveMinute = archiveMinute;
            this.refreshTodoArchive();
        }
    },
});
