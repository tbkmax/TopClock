// Settings-only motion for the value bubble. Numeric values and persistence stay with Alpine.
export function registerRangeControlMotion() {
    let active = null;
    document.addEventListener('pointerdown', (event) => {
        const input = event.target.closest?.('.range-control input[type="range"]');
        if (!input) return;
        active = input.closest('.range-control');
        active.style.setProperty('--range-tilt', '0deg');
    });
    window.addEventListener('pointermove', (event) => {
        if (!active) return;
        const tilt = Math.max(-18, Math.min(18, -2 * event.movementX));
        active.style.setProperty('--range-tilt', `${tilt}deg`);
    });
    const finish = () => {
        if (active) active.style.setProperty('--range-tilt', '0deg');
        active = null;
    };
    window.addEventListener('pointerup', finish);
    window.addEventListener('pointercancel', finish);
    window.addEventListener('blur', finish);
}
