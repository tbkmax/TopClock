// Presents native selects as floating menus. Alpine supplies the current value;
// the native select carries user choices and change events to existing handlers.
let activeDropdown = null;
let nextId = 0;

export function reconcileDropdownSelection(select, value) {
    if (select.multiple || value == null) return;
    const expected = String(value);
    if (select.value !== expected && [...select.options].some((option) => option.value === expected)) {
        select.value = expected;
    }
}

export function registerDropdown(Alpine) {
    Alpine.directive('dropdown', (select, { expression }, { evaluateLater, effect, cleanup }) => {
        const trigger = document.createElement('button');
        const caption = document.createElement('span');
        const chevron = document.createElement('span');
        const panel = document.createElement('div');
        const panelId = `dropdown-${++nextId}`;
        let options = [];
        let selectedIndex = 0;
        let open = false;
        let frame = 0;
        const readModel = evaluateLater(expression);

        trigger.type = 'button';
        trigger.className = `dropdown-trigger ${select.className}`.trim();
        trigger.setAttribute('aria-haspopup', 'listbox');
        trigger.setAttribute('aria-controls', panelId);
        trigger.setAttribute('aria-expanded', 'false');
        chevron.className = 'dropdown-chevron';
        chevron.setAttribute('aria-hidden', 'true');
        chevron.textContent = '⌄';
        trigger.append(caption, chevron);
        panel.id = panelId;
        panel.className = 'dropdown-panel';
        panel.setAttribute('role', 'listbox');
        panel.hidden = true;
        select.before(trigger);
        select.dropdownTrigger = trigger;
        select.classList.add('dropdown-native');
        select.tabIndex = -1;
        select.setAttribute('aria-hidden', 'true');
        document.body.append(panel);

        const position = () => {
            if (!open) return;
            if (!trigger.getClientRects().length) { close(); return; }
            const rect = trigger.getBoundingClientRect();
            const width = Math.min(Math.max(rect.width, 210), window.innerWidth - 20);
            const left = Math.max(10, Math.min(rect.left, window.innerWidth - width - 10));
            const below = window.innerHeight - rect.bottom;
            const above = rect.top;
            const placeAbove = below < 220 && above > below;
            panel.style.width = `${width}px`;
            panel.style.left = `${left}px`;
            panel.style.maxHeight = `${Math.max(90, (placeAbove ? above : below) - 18)}px`;
            panel.style.top = placeAbove ? `${Math.max(10, rect.top - Math.min(panel.scrollHeight, above - 18) - 8)}px` : `${rect.bottom + 8}px`;
        };
        const close = (restoreFocus = false) => {
            if (!open) return;
            open = false;
            panel.hidden = true;
            trigger.setAttribute('aria-expanded', 'false');
            if (activeDropdown?.close === close) activeDropdown = null;
            if (restoreFocus) trigger.focus();
        };
        const focusOption = (index) => {
            const items = [...panel.querySelectorAll('[role="option"]:not([aria-disabled="true"])')];
            if (!items.length) return;
            const target = items[Math.max(0, Math.min(index, items.length - 1))];
            target.focus();
        };
        const openPanel = (focus = false, last = false) => {
            if (trigger.disabled) return;
            if (activeDropdown && activeDropdown.close !== close) activeDropdown.close();
            open = true;
            activeDropdown = { close };
            panel.hidden = false;
            trigger.setAttribute('aria-expanded', 'true');
            position();
            if (focus) focusOption(last ? options.length - 1 : selectedIndex);
        };
        const choose = (value) => {
            if (select.value !== value) {
                select.value = value;
                select.dispatchEvent(new Event('change', { bubbles: true }));
            }
            sync();
            close(true);
        };
        const sync = () => {
            readModel((value) => reconcileDropdownSelection(select, value));
            options = [...select.options].map((option) => ({ value: option.value, label: option.textContent.trim(), disabled: option.disabled }));
            selectedIndex = Math.max(0, options.findIndex((option) => option.value === select.value));
            caption.textContent = options[selectedIndex]?.label || '';
            trigger.disabled = select.disabled;
            trigger.title = select.title;
            const label = select.getAttribute('aria-label');
            if (label) trigger.setAttribute('aria-label', `${label}: ${caption.textContent}`);
            else trigger.removeAttribute('aria-label');
            panel.setAttribute('aria-label', label || select.closest('label')?.querySelector('span')?.textContent || caption.textContent);
            panel.replaceChildren(...options.map((option, index) => {
                const button = document.createElement('button');
                button.type = 'button';
                button.className = 'dropdown-option';
                button.setAttribute('role', 'option');
                button.setAttribute('aria-selected', String(index === selectedIndex));
                button.setAttribute('aria-disabled', String(option.disabled));
                button.disabled = option.disabled;
                button.textContent = option.label;
                button.addEventListener('click', () => choose(option.value));
                return button;
            }));
            if (open) position();
        };
        const scheduleSync = () => {
            cancelAnimationFrame(frame);
            frame = requestAnimationFrame(sync);
        };
        const onTriggerKey = (event) => {
            if (event.key === 'ArrowDown' || event.key === 'ArrowUp' || event.key === 'Enter' || event.key === ' ') {
                event.preventDefault();
                openPanel(true, event.key === 'ArrowUp');
            } else if (event.key === 'Escape' && open) {
                event.preventDefault(); event.stopPropagation(); close(true);
            }
        };
        const onPanelKey = (event) => {
            const items = [...panel.querySelectorAll('[role="option"]:not([aria-disabled="true"])')];
            const index = items.indexOf(document.activeElement);
            if (event.key === 'Escape') { event.preventDefault(); event.stopPropagation(); close(true); }
            else if (event.key === 'Tab') {
                const dialog = select.closest('[role="dialog"]');
                const scope = dialog || document;
                event.preventDefault();
                const controls = [...scope.querySelectorAll('button, input, select, textarea, a[href], [tabindex]')]
                    .filter((item) => !item.disabled && item.tabIndex >= 0 && !item.classList.contains('dropdown-native') && item.getClientRects().length);
                const triggerIndex = controls.indexOf(trigger);
                const next = dialog
                    ? (triggerIndex + (event.shiftKey ? -1 : 1) + controls.length) % controls.length
                    : triggerIndex + (event.shiftKey ? -1 : 1);
                close();
                controls[next]?.focus();
            }
            else if (['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(event.key)) {
                event.preventDefault();
                const next = event.key === 'Home' ? 0 : event.key === 'End' ? items.length - 1
                    : (index + (event.key === 'ArrowDown' ? 1 : -1) + items.length) % items.length;
                items[next]?.focus();
            }
        };
        const onOutside = (event) => { if (open && !panel.contains(event.target) && !trigger.contains(event.target)) close(); };
        const onFocusOutside = (event) => { if (open && !panel.contains(event.target) && event.target !== trigger) close(); };
        const observer = new MutationObserver(scheduleSync);
        observer.observe(select, { attributes: true, childList: true, characterData: true, subtree: true });
        effect(() => readModel(() => scheduleSync()));
        select.addEventListener('change', scheduleSync);
        trigger.addEventListener('click', (event) => { event.preventDefault(); event.stopPropagation(); open ? close() : openPanel(); });
        trigger.addEventListener('keydown', onTriggerKey);
        panel.addEventListener('keydown', onPanelKey);
        document.addEventListener('pointerdown', onOutside, true);
        document.addEventListener('focusin', onFocusOutside, true);
        window.addEventListener('resize', position);
        window.addEventListener('scroll', position, true);
        scheduleSync();
        cleanup(() => {
            close();
            cancelAnimationFrame(frame);
            observer.disconnect();
            select.removeEventListener('change', scheduleSync);
            document.removeEventListener('pointerdown', onOutside, true);
            document.removeEventListener('focusin', onFocusOutside, true);
            window.removeEventListener('resize', position);
            window.removeEventListener('scroll', position, true);
            trigger.remove();
            panel.remove();
            delete select.dropdownTrigger;
        });
    });
}
