const STORAGE_KEY = 'topclock.addonInspectorFolded.v1';
const SECTION_KEYS = new Set(['chart', 'management', 'options', 'behavior', 'preferences', 'appearance']);

export function readInspectorFolds(storage) {
    try {
        const saved = JSON.parse((storage || globalThis.localStorage)?.getItem(STORAGE_KEY) || '{}');
        if (!saved || typeof saved !== 'object' || Array.isArray(saved)) return {};
        return Object.fromEntries(Object.entries(saved)
            .filter(([id, sections]) => id && Array.isArray(sections))
            .map(([id, sections]) => [id, sections.filter((section) => SECTION_KEYS.has(section))])
            .filter(([, sections]) => sections.length));
    } catch {
        return {};
    }
}

export function isInspectorSectionOpen(folds, id, section) {
    return !Array.isArray(folds[id]) || !folds[id].includes(section);
}

export function toggleInspectorSection(folds, id, section) {
    if (!SECTION_KEYS.has(section)) return folds;
    const current = Array.isArray(folds[id]) ? folds[id] : [];
    const next = current.includes(section)
        ? current.filter((item) => item !== section)
        : [...current, section];
    const result = { ...folds };
    if (next.length) result[id] = next;
    else delete result[id];
    return result;
}

export function setInspectorSectionsOpen(folds, id, sections, open) {
    const available = new Set(sections.filter((section) => SECTION_KEYS.has(section)));
    const current = Array.isArray(folds[id]) ? folds[id] : [];
    const next = open
        ? current.filter((section) => !available.has(section))
        : [...new Set([...current, ...available])];
    const result = { ...folds };
    if (next.length) result[id] = next;
    else delete result[id];
    return result;
}

export function retainInspectorFolds(folds, addons) {
    const ids = new Set(addons.map((addon) => addon.id));
    return Object.fromEntries(Object.entries(folds).filter(([id]) => ids.has(id)));
}

export function writeInspectorFolds(folds, storage) {
    try {
        (storage || globalThis.localStorage)?.setItem(STORAGE_KEY, JSON.stringify(folds));
    } catch { /* Folding still works for this Settings session. */ }
}
