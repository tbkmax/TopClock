import Alpine from 'alpinejs';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { LogicalSize, PhysicalPosition } from '@tauri-apps/api/dpi';
import { clockFontStack, timeParts } from './time-format.js';
import { markChangedNumbers } from './clock-animations.js';
import { clockWindowLayout } from './clock-layout.js';
import { clockContentOpacity } from './clock-visibility.js';
import { displayAddon } from '../addons/model.js';
import { displayLayout } from '../addons/layout.js';
import { createAddonHost } from '../addons/host.js';
import { addonVisible } from '../addons/visibility.js';
import { markCountdownCompletion, progressBarStyle } from '../addons/builtins/progress-display.js';
import { counterValue } from '../addons/builtins/counter.js';
import { counterDayChange, counterRunPoints } from '../addons/builtins/counter-chart-data.js';
import { localizeDocument, resolveLanguage, translate } from '../i18n/index.js';
import { reportTutorialAction } from '../tutorial/report.js';
import './style.css';
import '../ui/glass-surface.css';
import '../ui/text-glow.css';
import '../addons/builtins/progress.css';

const appWindow = getCurrentWindow();
let resizeQueue = Promise.resolve();
let dragMoveQueue = Promise.resolve();
let isFirstResize = true;
let lastMainRightOffset = 0;
let lastMainTopOffset = 0;
const COUNTER_TODAY_RETRY_DELAYS_MS = [2_000, 5_000, 15_000];

window.Alpine = Alpine;

Alpine.data('clockApp', () => ({
    parts: [],
    renderedAddons: [],
    addonPreviousNumbers: {},
    addonNumberActiveUntil: {},
    addonHost: null,
    lastPanelAnchor: '',
    get timerSession() { return this.addonHost?.snapshot.timerSession ?? null; },
    get progressTimerSessions() { return this.addonHost?.snapshot.progressTimerSessions ?? {}; },
    get counterSession() { return this.addonHost?.snapshot.counterSession ?? null; },
    counterTodaySnapshot: null,
    counterTodayChange: null,
    counterTodaySecond: null,
    counterTodayState: null,
    counterTodayDayStart: null,
    counterTodayRequest: 0,
    counterTodayFailures: 0,
    counterTodayRetryTimer: null,
    progressPreviousPercent: {},
    progressCompletionUntil: {},
    previousNumbers: {},
    numberActiveUntil: {},
    clockRenderedSecond: null,
    clockAnimationUntil: 0,
    clockPartsDirty: true,
    settings: null,
    systemLocale: 'en',
    language: 'en',
    isInteractionActive: false,
    isNear: false,
    currentTimeMs: Date.now(),
    dragStart: null,
    dragStarted: false,
    isDragging: false,
    dragRaf: null,
    lastTargetX: 0,
    lastTargetY: 0,
    resizeTimer: null,

    async init() {
        this.addonHost = createAddonHost({
            reactive: Alpine.reactive,
            getSettings: () => this.settings,
            onChange: () => { this.refreshCounterToday(); this.updateClock(); },
        });
        this.systemLocale = await invoke('get_system_locale').catch(() => navigator.language || 'en');
        this.syncLanguage();
        this.updateClock();
        this.clockInterval = setInterval(() => this.updateClock(), 200);
        this.loadSettings();
        this.addonHost.start().catch(console.error);
        this.$nextTick(() => {
            new ResizeObserver(() => this.scheduleResize()).observe(this.$refs.clockContainer);
            this.scheduleResize();
        });

        await Promise.all([
            listen('ctrl-state', (event) => {
                this.isInteractionActive = event.payload;
            }),
            listen('proximity', (event) => {
                this.isNear = event.payload;
            }),
            listen('clock-settings-changed', (event) => {
                this.applySettings(event.payload);
            }),
            listen('clock-settings-preview', (event) => {
                this.applySettings(event.payload);
            }),
            listen('addon-panel-needs-anchor', () => {
                this.lastPanelAnchor = '';
                this.$nextTick(() => this.updatePanelAnchor());
            }),
        ]);

        window.addEventListener('contextmenu', (event) => event.preventDefault());
        window.addEventListener('mousemove', (event) => this.handleMouseMove(event));
        window.addEventListener('mouseup', () => this.handleMouseUp());

    },

    destroy() {
        this.counterTodayRequest++;
        clearTimeout(this.counterTodayRetryTimer);
        this.addonHost?.dispose();
        clearInterval(this.clockInterval);
    },

    async loadSettings() {
        let reportedError = false;
        while (!this.settings) {
            try {
                this.applySettings(await invoke('get_settings'));
                return;
            } catch (error) {
                if (!reportedError) {
                    console.error('Could not load clock settings:', error);
                    reportedError = true;
                }
                await new Promise((resolve) => setTimeout(resolve, 250));
            }
        }
    },

    applySettings(settings) {
        this.settings = settings;
        this.clockPartsDirty = true;
        this.refreshCounterToday();
        this.syncLanguage();
        this.updateClock();
        document.documentElement.style.setProperty('--clock-font-color', settings.font_color);
        document.documentElement.style.setProperty('--clock-outline-color', settings.outline_color);
        document.documentElement.style.setProperty('--clock-outline-width', `${settings.outline_width}px`);
        document.documentElement.style.setProperty('--clock-font-size', `${settings.font_size}px`);
        document.documentElement.style.setProperty('--clock-font-family', clockFontStack(settings.font_family));
        this.$nextTick(() => this.scheduleResize());
    },

    syncLanguage() {
        this.language = resolveLanguage(this.settings?.language || 'system', this.systemLocale);
        document.documentElement.lang = this.language;
        localizeDocument(this.language);
    },

    t(key, vars) { return translate(this.language, key, vars); },

    progressStyle(addon) { return progressBarStyle(addon, this.settings?.font_size || 42); },
    clockOpacity() { return clockContentOpacity(this.settings, new Date(this.currentTimeMs), this.isNear, this.isInteractionActive); },

    async refreshCounterToday(retry = false) {
        const addon = this.settings?.addons?.find((item) => item.kind === 'counter');
        const state = this.addonHost?.snapshot.counterState;
        if (!addon?.enabled || this.settings?.counter_today_only !== true || !state) {
            this.counterTodayRequest++;
            clearTimeout(this.counterTodayRetryTimer);
            this.counterTodayRetryTimer = null;
            this.counterTodayFailures = 0;
            this.counterTodayState = null;
            this.counterTodayDayStart = null;
            this.counterTodaySnapshot = null;
            this.counterTodayChange = null;
            this.counterTodaySecond = null;
            return;
        }
        const now = Date.now();
        const start = new Date(now);
        start.setHours(0, 0, 0, 0);
        const dayStart = start.getTime();
        const sameTarget = state === this.counterTodayState && dayStart === this.counterTodayDayStart;
        if (sameTarget && !retry) return;
        if (!sameTarget) {
            clearTimeout(this.counterTodayRetryTimer);
            this.counterTodayRetryTimer = null;
            this.counterTodayFailures = 0;
            this.counterTodayState = state;
            this.counterTodayDayStart = dayStart;
            this.counterTodaySnapshot = null;
            this.counterTodayChange = null;
            this.counterTodaySecond = null;
        }
        const request = ++this.counterTodayRequest;
        try {
            const snapshot = await invoke('get_counter_chart', { fromUtcMs: dayStart });
            if (request !== this.counterTodayRequest || this.addonHost?.snapshot.counterState !== state) return;
            if (snapshot.selected_id !== state.selected_id) throw new Error('Counter chart selection changed');
            this.counterTodaySnapshot = snapshot;
            this.updateClock();
        } catch (error) {
            if (request !== this.counterTodayRequest) return;
            console.error('Could not load Counter today value:', error);
            const delay = COUNTER_TODAY_RETRY_DELAYS_MS[this.counterTodayFailures++];
            if (delay != null) {
                this.counterTodayRetryTimer = setTimeout(() => {
                    this.counterTodayRetryTimer = null;
                    if (this.counterTodayState === state && this.counterTodayDayStart === dayStart) {
                        this.refreshCounterToday(true);
                    }
                }, delay);
            }
        }
    },

    scheduleResize() {
        if (!this.settings) return;
        clearTimeout(this.resizeTimer);
        this.resizeTimer = setTimeout(() => {
            if (!this.$refs.clockContainer) return;
            resizeQueue = resizeQueue.then(async () => {
                if (this.isDragging) return;
                // Measure inside the queue, after Alpine has applied the latest state.
                // Offset sizes exclude the clock's pressed transform.
                const container = this.$refs.clockContainer;
                const layout = clockWindowLayout(container.offsetWidth, container.offsetHeight);
                const { width, height } = layout;
                const oldSize = await appWindow.outerSize();
                const scale = await appWindow.scaleFactor();
                const oldPosition = await appWindow.outerPosition();
                const targetMainRight = oldPosition.x + lastMainRightOffset * scale;
                const targetMainTop = oldPosition.y + lastMainTopOffset * scale;
                if (Math.abs(oldSize.width - width * scale) >= 2
                    || Math.abs(oldSize.height - height * scale) >= 2) {
                    await appWindow.setSize(new LogicalSize(width, height));
                }
                // Layout offsets stay stable during the container's pressed animation.
                const digits = this.$refs.clockDigits;
                const mainRight = digits.offsetLeft + digits.offsetWidth;
                const mainTop = digits.offsetTop;
                const newX = isFirstResize
                    ? oldPosition.x
                    : Math.round(targetMainRight - mainRight * scale);
                const newY = isFirstResize
                    ? oldPosition.y
                    : Math.round(targetMainTop - mainTop * scale);
                isFirstResize = false;
                lastMainRightOffset = mainRight;
                lastMainTopOffset = mainTop;
                await appWindow.setPosition(new PhysicalPosition(newX, newY));
                if (!this.isInteractionActive && (newX !== oldPosition.x || newY !== oldPosition.y)) {
                    await invoke('save_clock_position');
                }
                this.updatePanelAnchor();
            }).catch(console.error);
        }, 40);
    },

    updateClock() {
        const now = new Date();
        const nowMs = now.getTime();
        if (this.counterTodayDayStart != null) {
            const start = new Date(now);
            start.setHours(0, 0, 0, 0);
            if (start.getTime() !== this.counterTodayDayStart) this.refreshCounterToday();
        }
        const second = Math.floor(nowMs / 1000);
        if (this.counterTodaySnapshot && this.counterTodaySecond !== second) {
            const live = this.counterSession?.running ? counterValue(this.counterSession, nowMs) : null;
            this.counterTodayChange = counterDayChange(
                counterRunPoints(this.counterTodaySnapshot, nowMs, live), nowMs).change;
            this.counterTodaySecond = second;
        }
        this.currentTimeMs = nowMs;
        if (this.clockPartsDirty || this.clockRenderedSecond !== second
            || (this.clockAnimationUntil && nowMs >= this.clockAnimationUntil)) {
            const result = markChangedNumbers(
                timeParts(now, this.settings || { time_layout: 'hms', twenty_four_hour: true }),
                this.previousNumbers,
                this.numberActiveUntil,
                nowMs,
            );
            this.parts = result.parts;
            this.previousNumbers = result.numbers;
            this.numberActiveUntil = result.activeUntil;
            this.clockRenderedSecond = second;
            this.clockPartsDirty = false;
            this.clockAnimationUntil = 0;
            for (const until of Object.values(result.activeUntil)) {
                if (until > nowMs && (!this.clockAnimationUntil || until < this.clockAnimationUntil)) {
                    this.clockAnimationUntil = until;
                }
            }
        }
        const displayContext = {
            timerSession: this.timerSession, progressTimerSessions: this.progressTimerSessions,
            counterSession: this.counterSession,
            counterTodayChange: this.counterTodayChange,
            language: this.language,
        };
        const renderedAddons = [];
        for (const addon of this.settings?.addons || []) {
            if (addon.kind === 'todo' || !addonVisible(addon, this.isInteractionActive)) continue;
            const display = displayAddon(addon, now, this.settings, displayContext);
            markCountdownCompletion(display, addon, this.progressPreviousPercent, this.progressCompletionUntil, nowMs);
            if (display.parts) {
                const animation = markChangedNumbers(display.parts, this.addonPreviousNumbers[addon.id], this.addonNumberActiveUntil[addon.id], nowMs);
                display.parts = animation.parts;
                this.addonPreviousNumbers[addon.id] = animation.numbers;
                this.addonNumberActiveUntil[addon.id] = animation.activeUntil;
            }
            if (!display.hidden) renderedAddons.push(display);
        }
        this.renderedAddons = renderedAddons;
    },

    renderedLayout() { return displayLayout(this.renderedAddons, this.settings?.addon_pairs); },
    addonActions(addon, role) { return this.addonHost?.actionsFor(addon, role) || []; },
    updatePanelAnchor() {
        const todo = this.settings?.addons?.find((addon) => addon.kind === 'todo' && addon.enabled);
        if (!todo || !this.$refs.clockDigits) {
            this.lastPanelAnchor = '';
            return;
        }
        const samePlacement = this.settings.addons.filter((addon) => addon.enabled && addon.placement === todo.placement);
        const todoIndex = samePlacement.findIndex((addon) => addon.id === todo.id);
        const rows = this.renderedLayout().filter((row) => row.placement === todo.placement);
        const rowFor = (addon) => rows.find((row) => row.items.some((item) => item.id === addon.id));
        const before = samePlacement.slice(0, todoIndex).reverse().find((addon) => rowFor(addon));
        const after = samePlacement.slice(todoIndex + 1).find((addon) => rowFor(addon));
        const rowElement = (addon) => {
            const row = addon && rowFor(addon);
            return row && [...this.$refs.clockContainer.querySelectorAll('[data-addon-row-id]')]
                .find((item) => item.dataset.addonRowId === row.id);
        };
        const digits = this.$refs.clockDigits.getBoundingClientRect();
        const beforeRect = rowElement(before)?.getBoundingClientRect();
        const afterRect = rowElement(after)?.getBoundingClientRect();
        const anchorX = Math.round(digits.left + digits.width / 2);
        const anchorY = Math.round(todo.placement === 'above' ? (afterRect?.top ?? digits.top) : (beforeRect?.bottom ?? digits.bottom));
        const upperY = beforeRect ? Math.round(beforeRect.bottom) : null;
        const lowerY = afterRect ? Math.round(afterRect.top) : null;
        const key = `${todo.placement}:${anchorX}:${anchorY}:${upperY}:${lowerY}`;
        if (key === this.lastPanelAnchor) return;
        this.lastPanelAnchor = key;
        invoke('set_addon_panel_anchor', { kind: 'todo', anchorX, anchorY, upperY, lowerY, placement: todo.placement }).catch((error) => {
            this.lastPanelAnchor = '';
            console.error(error);
        });
    },
    addonClick(addon) {
        if (this.dragStarted) { this.dragStarted = false; return; }
        if (!this.isInteractionActive) return;
        const action = this.addonActions(addon, 'primary-click').find((item) => item.enabled);
        if (action) this.addonHost.dispatch(addon.id, action.id, 'primary-click').catch(console.error);
    },

    toggleFormat() {
        if (this.dragStarted) {
            this.dragStarted = false;
            return;
        }
        if (this.isInteractionActive && this.settings) {
            this.settings.twenty_four_hour = !this.settings.twenty_four_hour;
            this.clockPartsDirty = true;
            invoke('update_settings', { settings: this.settings }).catch(console.error);
            this.updateClock();
        }
    },

    async handleMouseDown(event) {
        this.dragStarted = false;
        if (event.button === 0 && this.isInteractionActive) {
            const pos = await appWindow.outerPosition();
            const scale = await appWindow.scaleFactor();
            this.dragStart = {
                mouseX: event.screenX,
                mouseY: event.screenY,
                winX: pos.x,
                winY: pos.y,
                scale: scale,
            };
            this.isDragging = false;
        } else {
            this.dragStart = null;
        }
    },

    handleMouseMove(event) {
        if (!this.dragStart || !(event.buttons & 1)) {
            if (this.isDragging) {
                this.handleMouseUp();
            }
            return;
        }
        const dx = event.screenX - this.dragStart.mouseX;
        const dy = event.screenY - this.dragStart.mouseY;
        if (!this.isDragging) {
            if (Math.hypot(dx, dy) > 3) {
                this.isDragging = true;
                this.dragStarted = true;
            } else {
                return;
            }
        }
        const targetX = Math.round(this.dragStart.winX + dx * this.dragStart.scale);
        const targetY = Math.round(this.dragStart.winY + dy * this.dragStart.scale);
        this.lastTargetX = targetX;
        this.lastTargetY = targetY;
        if (!this.dragRaf) {
            this.dragRaf = requestAnimationFrame(() => {
                this.dragRaf = null;
                const target = new PhysicalPosition(this.lastTargetX, this.lastTargetY);
                dragMoveQueue = dragMoveQueue.then(() => appWindow.setPosition(target)).catch(console.error);
            });
        }
    },

    handleMouseUp() {
        if (this.isDragging) {
            if (this.dragRaf) {
                cancelAnimationFrame(this.dragRaf);
                this.dragRaf = null;
            }
            const target = new PhysicalPosition(this.lastTargetX, this.lastTargetY);
            dragMoveQueue = dragMoveQueue.then(() => appWindow.setPosition(target))
                .then(() => invoke('save_clock_position'))
                .then(() => reportTutorialAction('move-clock')).catch(console.error)
                .finally(() => this.scheduleResize());
            this.isDragging = false;
            this.dragStart = null;
        }
    },

    handleContextMenu(event) {
        event.preventDefault();
        if (!this.isInteractionActive) return;
        invoke('open_clock_menu', { clientX: event.clientX, clientY: event.clientY }).catch(console.error);
    },
}));

Alpine.start();
