export function fittingFontSize(availableWidth, minimum, maximum, measure) {
    if (measure(maximum) <= availableWidth) return maximum;
    if (measure(minimum) > availableWidth) return minimum;

    let lower = minimum;
    let upper = maximum;
    while (upper - lower > 0.1) {
        const middle = (lower + upper) / 2;
        if (measure(middle) <= availableWidth) lower = middle;
        else upper = middle;
    }
    return Math.floor(lower * 10) / 10;
}

export function fittingTextLayout(availableWidth, minimum, maximum, measure) {
    const fontSize = fittingFontSize(availableWidth, minimum, maximum, measure);
    return { fontSize, wrap: measure(fontSize) > availableWidth };
}

export function registerFitTextDirective(Alpine) {
    Alpine.directive('fit-text', (element, { expression, modifiers }, { cleanup }) => {
        const minimum = Number(expression) || 11;
        const maximum = Number.parseFloat(getComputedStyle(element).fontSize);
        const wrapWhenNeeded = modifiers.includes('wrap');
        let lastWidth = -1;
        let frame = 0;
        let disposed = false;

        const fit = () => {
            if (disposed) return;
            cancelAnimationFrame(frame);
            frame = requestAnimationFrame(() => {
                const width = element.clientWidth;
                if (!width) return;
                if (wrapWhenNeeded) element.style.whiteSpace = 'nowrap';
                const layout = fittingTextLayout(width, minimum, maximum, (size) => {
                    element.style.fontSize = `${size}px`;
                    return element.scrollWidth;
                });
                element.style.fontSize = `${layout.fontSize}px`;
                if (wrapWhenNeeded && layout.wrap) {
                    element.style.whiteSpace = 'normal';
                    element.style.overflowWrap = 'anywhere';
                }
            });
        };

        const resizeObserver = new ResizeObserver(() => {
            const width = element.clientWidth;
            if (width !== lastWidth) {
                lastWidth = width;
                fit();
            }
        });
        resizeObserver.observe(element.parentElement);
        resizeObserver.observe(element);
        const textObserver = new MutationObserver(fit);
        textObserver.observe(element, { childList: true, characterData: true, subtree: true });
        document.fonts?.ready.then(fit);
        document.fonts?.addEventListener('loadingdone', fit);
        fit();

        cleanup(() => {
            disposed = true;
            cancelAnimationFrame(frame);
            resizeObserver.disconnect();
            textObserver.disconnect();
            document.fonts?.removeEventListener('loadingdone', fit);
        });
    });
}
