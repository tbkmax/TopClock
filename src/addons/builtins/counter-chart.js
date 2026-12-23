import { invoke } from '@tauri-apps/api/core';
import { Chart, LineController, LineElement, PointElement, LinearScale, Tooltip, Decimation } from 'chart.js';
import zoomPlugin from 'chartjs-plugin-zoom';
import { counterValue } from './counter.js';
import { availableCounterRanges, counterAutoAverageWindow, counterAverageAvailable,
    counterAverageEvaluator, counterAverageWindow, counterDayChange, counterMovingAverage,
    counterRangeStart, counterRunPoints, valueAtCounterTime } from './counter-chart-data.js';

Chart.register(LineController, LineElement, PointElement, LinearScale, Tooltip, Decimation, zoomPlugin);

const HOUR = 3_600_000;
const AVERAGE_STORAGE_KEY = 'topclock.counterChart.averageTerm';
const LEGACY_AVERAGE_STORAGE_KEY = 'topclock.counterChart.averageOn';
const averageLabelKeys = {
    auto: 'addons.counterAverageAuto',
    short: 'addons.counterAverage10Day',
    middle: 'addons.counterAverage50Day',
    long: 'addons.counterAverage200Day',
};
const languageLocale = { en: 'en-US', 'zh-Hans': 'zh-CN', 'zh-Hant': 'zh-TW', ja: 'ja-JP' };

function balanceLabel(valueMs) {
    const sign = valueMs < 0 ? '−' : valueMs > 0 ? '+' : '';
    const seconds = Math.floor(Math.abs(valueMs) / 1000);
    return `${sign}${Math.floor(seconds / 3600)}:${String(Math.floor(seconds / 60) % 60).padStart(2, '0')}:${String(seconds % 60).padStart(2, '0')}`;
}

function percentLabel(value, locale) {
    if (value == null) return '—';
    const sign = value > 0 ? '+' : value < 0 ? '−' : '';
    return `${sign}${new Intl.NumberFormat(locale, { minimumFractionDigits: 2, maximumFractionDigits: 2 }).format(Math.abs(value))}%`;
}

function axisDate(ms, span, locale) {
    const options = span <= 2 * 86_400_000 ? { month: 'short', day: 'numeric', hour: 'numeric' }
        : span <= 10 * 86_400_000 ? { weekday: 'short', day: 'numeric' }
            : span <= 180 * 86_400_000 ? { month: 'short', day: 'numeric' }
                : { year: 'numeric', month: 'short' };
    return new Intl.DateTimeFormat(locale, options).format(new Date(ms));
}

export function counterChart(parent) {
    let chart = null;
    let snapshot = null;
    let points = [];
    let lastState = null;
    let lastLanguage = null;
    let lastPaintAt = 0;
    let timer = null;
    let request = 0;
    let following = true;
    let manualY = false;
    let scaleDrag = null;
    let averageAt = () => null;
    let hoverPixel = null;
    let wasVisible = false;

    const crosshairPlugin = {
        id: 'counterChartCrosshair',
        afterDraw(instance) {
            if (hoverPixel == null) return;
            const { ctx, chartArea } = instance;
            if (hoverPixel < chartArea.left || hoverPixel > chartArea.right) return;
            ctx.save();
            ctx.beginPath();
            ctx.setLineDash([4, 4]);
            ctx.strokeStyle = '#8190a7';
            ctx.lineWidth = 1;
            ctx.moveTo(hoverPixel, chartArea.top);
            ctx.lineTo(hoverPixel, chartArea.bottom);
            ctx.stroke();
            ctx.restore();
        },
    };

    const locale = () => languageLocale[parent.language] || 'en-US';
    const toChartPoints = (items) => items.map(({ x, y }) => ({ x, y: y / HOUR }));
    const saveAverageTerm = (term) => {
        try {
            window.localStorage.setItem(AVERAGE_STORAGE_KEY, term);
            window.localStorage.setItem(LEGACY_AVERAGE_STORAGE_KEY, String(term !== 'off'));
        } catch { /* Keep the current selection usable without storage. */ }
    };

    return {
        range: '1D',
        averageTerm: 'off',
        quoteValue: '—',
        quoteChange: '0:00:00',
        quotePercent: '0.00%',
        quoteDirection: 'flat',
        earliest: null,
        loading: false,
        error: '',
        now: Date.now(),
        ranges() { return availableCounterRanges(this.earliest, this.now); },
        summary() {
            return parent.t('addons.counterChartSummary', {
                range: this.range,
                balance: balanceLabel(counterValue(parent.counterSession, this.now)),
            });
        },
        averageAvailable(term) {
            return counterAverageAvailable(term, this.earliest, this.now);
        },
        averageWindow() {
            const from = counterRangeStart(this.range, this.now, this.earliest);
            return this.averageTerm === 'auto'
                ? counterAutoAverageWindow(this.range, from, this.now, points[0]?.x)
                : counterAverageWindow(this.averageTerm);
        },
        init() {
            try {
                const saved = window.localStorage.getItem(AVERAGE_STORAGE_KEY);
                if (saved === 'off' || saved === 'auto' || counterAverageWindow(saved)) this.averageTerm = saved;
                else if (window.localStorage.getItem(LEGACY_AVERAGE_STORAGE_KEY) === 'true') this.averageTerm = 'auto';
            } catch { /* Storage can be unavailable. */ }
            this.$nextTick(() => {
                if (!this.$refs.plot) return;
                chart = new Chart(this.$refs.plot, {
                    type: 'line',
                    plugins: [crosshairPlugin],
                    data: { datasets: [
                        { label: parent.t('addons.counterBalance'), data: [], borderColor: '#4f91ff',
                            backgroundColor: 'rgba(79,145,255,.12)', borderWidth: 2,
                            pointRadius: 0, pointHitRadius: 12, fill: false, tension: 0 },
                        { label: parent.t('addons.counterMovingAverage'), data: [], borderColor: '#e6b85c',
                            borderWidth: 1.5, borderDash: [5, 4], pointRadius: 0, pointHitRadius: 8,
                            fill: false, tension: 0, hidden: true },
                    ] },
                    options: {
                        responsive: true, maintainAspectRatio: false, animation: false,
                        onResize: () => window.requestAnimationFrame(() => {
                            this.positionOverlays();
                            if (hoverPixel != null) this.renderHover(hoverPixel);
                        }),
                        parsing: false, interaction: { mode: 'nearest', intersect: false },
                        layout: { padding: { top: 8, right: 8 } },
                        plugins: {
                            legend: { display: false },
                            decimation: { enabled: true, algorithm: 'min-max' },
                            tooltip: { enabled: false },
                            zoom: {
                                limits: { x: { minRange: 60_000 } },
                                pan: { enabled: true, mode: 'x', onPan: () => this.positionOverlays(),
                                    onPanComplete: () => { following = false; this.render(false); } },
                                zoom: { wheel: { enabled: true, speed: .08 }, pinch: { enabled: true },
                                    mode: 'x', onZoom: () => this.positionOverlays(),
                                    onZoomComplete: () => { following = false; this.render(false); } },
                            },
                        },
                        scales: {
                            x: { type: 'linear', grid: { color: '#26303d' }, border: { color: '#394353' },
                                ticks: { color: '#9da9bb', maxTicksLimit: 7, callback: (value) => axisDate(value, chart?.scales.x.max - chart?.scales.x.min || 86_400_000, locale()) } },
                            y: { type: 'linear', position: 'right', grid: { color: '#26303d' },
                                border: { color: '#394353' }, ticks: { color: '#9da9bb', maxTicksLimit: 6,
                                    callback: (hours) => {
                                        const span = (chart?.scales.y.max ?? 0) - (chart?.scales.y.min ?? 0);
                                        if (span < 1) return balanceLabel(hours * HOUR);
                                        if (span < 48) return balanceLabel(hours * HOUR).slice(0, -3);
                                        return `${Number(hours).toLocaleString(locale(), { maximumFractionDigits: 1 })}h`;
                                    } } },
                        },
                    },
                });
                lastState = parent.counterState;
                lastLanguage = parent.language;
                this.refresh();
            });
            timer = window.setInterval(() => this.tick(), 1000);
        },
        destroy() {
            request++;
            if (timer != null) window.clearInterval(timer);
            hoverPixel = null;
            chart?.destroy();
            chart = null;
            scaleDrag = null;
        },
        setVisible(visible) {
            if (!visible) { wasVisible = false; return; }
            if (wasVisible) return;
            wasVisible = true;
            this.$nextTick(() => {
                if (!chart || !this.$refs.plot?.getClientRects().length) return;
                chart.resize();
                this.positionOverlays();
            });
        },
        syncCounter(state, language) {
            if (state === lastState && language === lastLanguage) return;
            const stateChanged = state !== lastState;
            lastState = state;
            lastLanguage = language;
            if (snapshot && snapshot.selected_id !== state?.selected_id) {
                snapshot = null;
                if (this.$refs.liveDot) this.$refs.liveDot.hidden = true;
                this.quoteValue = '—';
                this.quoteChange = '0:00:00';
                this.quotePercent = '0.00%';
                this.quoteDirection = 'flat';
                this.clearHover();
            }
            if (chart && stateChanged && state) this.refresh();
            else if (chart) this.render(false);
        },
        async refresh() {
            if (!chart || !parent.counterState) return;
            const sequence = ++request;
            this.loading = true;
            try {
                const result = await invoke('get_counter_chart', { fromUtcMs: 0 });
                if (sequence !== request || result.selected_id !== parent.counterState?.selected_id) return;
                this.now = Date.now();
                const selectionChanged = snapshot?.selected_id !== result.selected_id;
                const previousRange = this.range;
                snapshot = result;
                this.earliest = result.earliest_at_utc_ms;
                if (!this.ranges().some(({ id }) => id === this.range)) this.range = '1D';
                if (selectionChanged || previousRange !== this.range) { following = true; manualY = false; }
                this.error = '';
                this.render(selectionChanged || previousRange !== this.range);
            } catch (error) {
                if (sequence === request) this.error = parent.t('addons.counterChartError', { error });
            } finally {
                if (sequence === request) this.loading = false;
            }
        },
        tick() {
            this.now = Date.now();
            if (parent.tab !== 'addons' || !this.$refs.plot?.getClientRects().length) return;
            if (snapshot && chart && (parent.counterSession?.running || this.now - lastPaintAt >= 60_000)) this.render(false);
        },
        selectRange(id) {
            if (!this.ranges().some((item) => item.id === id)) return;
            this.range = id;
            following = true;
            manualY = false;
            this.render(true);
        },
        setAverageTerm(term) {
            if (term !== 'off' && !this.averageAvailable(term)) return;
            this.averageTerm = term;
            saveAverageTerm(term);
            this.render(false);
        },
        fit() { following = true; manualY = false; this.render(true); },
        resetYScale() { manualY = false; this.fitY(); this.positionOverlays(); },
        startYScaleDrag(event) {
            if (!chart || event.button !== 0) return;
            const y = chart.scales.y;
            scaleDrag = { pointerId: event.pointerId, startY: event.clientY, min: y.min, max: y.max };
            event.currentTarget.setPointerCapture(event.pointerId);
        },
        moveYScaleDrag(event) {
            if (!chart || scaleDrag?.pointerId !== event.pointerId) return;
            const span = scaleDrag.max - scaleDrag.min;
            const factor = Math.exp((event.clientY - scaleDrag.startY) / 140);
            const half = Math.max(1 / (2 * 3600), Math.min(span * factor / 2, 500_000));
            const center = (scaleDrag.min + scaleDrag.max) / 2;
            manualY = true;
            chart.options.scales.y.min = center - half;
            chart.options.scales.y.max = center + half;
            chart.update('none');
            this.positionOverlays();
        },
        endYScaleDrag(event) {
            if (scaleDrag?.pointerId !== event.pointerId) return;
            scaleDrag = null;
            if (event.currentTarget.hasPointerCapture(event.pointerId)) event.currentTarget.releasePointerCapture(event.pointerId);
        },
        positionOverlays() {
            if (!chart) return;
            const axis = this.$refs.yScale;
            if (axis) {
                axis.style.left = `${chart.chartArea.right}px`;
                axis.style.top = `${chart.chartArea.top}px`;
                axis.style.height = `${chart.chartArea.bottom - chart.chartArea.top}px`;
                axis.hidden = false;
            }
            const dot = this.$refs.liveDot;
            if (!dot) return;
            const live = parent.counterSession?.running && points.at(-1);
            const x = live ? chart.scales.x.getPixelForValue(live.x) : NaN;
            const y = live ? chart.scales.y.getPixelForValue(live.y / HOUR) : NaN;
            dot.hidden = !live || x < chart.chartArea.left || x > chart.chartArea.right + 1
                || y < chart.chartArea.top || y > chart.chartArea.bottom;
            if (!dot.hidden) { dot.style.left = `${x}px`; dot.style.top = `${y}px`; }
        },
        updateHover(event) {
            if (!chart || !points.length) return;
            const bounds = this.$refs.plot.getBoundingClientRect();
            const x = event.clientX - bounds.left;
            const y = event.clientY - bounds.top;
            if (x < chart.chartArea.left || x > chart.chartArea.right
                || y < chart.chartArea.top || y > chart.chartArea.bottom) {
                this.clearHover();
                return;
            }
            this.renderHover(x);
        },
        renderHover(x) {
            if (!chart || !points.length) return;
            const time = chart.scales.x.getValueForPixel(x);
            if (x < chart.chartArea.left || x > chart.chartArea.right) {
                this.clearHover();
                return;
            }
            hoverPixel = x;
            const inHistory = time >= points[0].x && time <= points.at(-1).x;
            const tooltip = this.$refs.hover;
            if (tooltip) {
                this.$refs.hoverTime.textContent = new Intl.DateTimeFormat(locale(), {
                    dateStyle: 'medium', timeStyle: 'short',
                }).format(new Date(time));
                this.$refs.hoverBalance.textContent = inHistory
                    ? balanceLabel(valueAtCounterTime(points, time)) : '—';
                const average = !inHistory || !this.averageAvailable(this.averageTerm)
                    ? null : averageAt(time, this.averageWindow());
                this.$refs.hoverAverageRow.hidden = average == null;
                if (average != null) {
                    this.$refs.hoverAverageLabel.textContent = parent.t('addons.counterMovingAveragePeriod', {
                        period: parent.t(averageLabelKeys[this.averageTerm]),
                    });
                    this.$refs.hoverAverage.textContent = balanceLabel(average);
                }
                tooltip.hidden = false;
                tooltip.style.left = `${Math.max(8, Math.min(x + 14, this.$refs.plot.clientWidth - tooltip.offsetWidth - 8))}px`;
                tooltip.style.top = `${chart.chartArea.top + 8}px`;
            }
            chart.draw();
        },
        clearHover() {
            if (hoverPixel == null) return;
            hoverPixel = null;
            if (this.$refs.hover) this.$refs.hover.hidden = true;
            chart?.draw();
        },
        fitY() {
            if (!chart || !points.length || manualY) return;
            const from = chart.scales.x.min, to = chart.scales.x.max;
            let lowValue = Math.min(valueAtCounterTime(points, from), valueAtCounterTime(points, to));
            let highValue = Math.max(valueAtCounterTime(points, from), valueAtCounterTime(points, to));
            for (const point of points) if (point.x >= from && point.x <= to) {
                lowValue = Math.min(lowValue, point.y);
                highValue = Math.max(highValue, point.y);
            }
            if (this.averageTerm !== 'off') for (const point of chart.data.datasets[1].data) {
                if (point.x >= from && point.x <= to) {
                    lowValue = Math.min(lowValue, point.y * HOUR);
                    highValue = Math.max(highValue, point.y * HOUR);
                }
            }
            const low = lowValue / HOUR, high = highValue / HOUR;
            const pad = Math.max((high - low) * .08, 1 / 60);
            chart.options.scales.y.min = low - pad;
            chart.options.scales.y.max = high + pad;
            chart.update('none');
            this.positionOverlays();
        },
        render(resetView) {
            if (!chart || !snapshot) return;
            const now = this.now;
            lastPaintAt = now;
            const session = parent.counterSession;
            const live = session?.running ? counterValue(session, now) : null;
            points = counterRunPoints(snapshot, now, live);
            averageAt = counterAverageEvaluator(points);
            const day = counterDayChange(points, now);
            this.quoteValue = balanceLabel(day.current);
            this.quoteChange = balanceLabel(day.change);
            this.quotePercent = percentLabel(day.percent, locale());
            this.quoteDirection = day.change > 0 ? 'positive' : day.change < 0 ? 'negative' : 'flat';
            chart.data.datasets[0].data = toChartPoints(points);
            chart.data.datasets[0].label = parent.t('addons.counterBalance');
            const from = counterRangeStart(this.range, now, this.earliest);
            chart.data.datasets[1].label = parent.t('addons.counterMovingAveragePeriod', {
                period: parent.t(averageLabelKeys[this.averageTerm] || 'addons.counterAverageOff'),
            });
            const averageReady = this.averageAvailable(this.averageTerm);
            chart.data.datasets[1].hidden = !averageReady;
            if (resetView || following) {
                chart.options.scales.x.min = Math.min(from, now - 60_000);
                chart.options.scales.x.max = now;
            }
            const visibleFrom = chart.options.scales.x.min;
            const visibleTo = chart.options.scales.x.max;
            chart.data.datasets[1].data = !averageReady ? []
                : toChartPoints(counterMovingAverage(points, visibleFrom, visibleTo,
                    this.averageWindow(), averageAt));
            chart.update('none');
            this.fitY();
            this.positionOverlays();
            if (hoverPixel != null) this.renderHover(hoverPixel);
        },
    };
}
