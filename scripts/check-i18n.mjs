import { readFileSync, readdirSync, statSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { join, relative } from 'node:path';
import { catalogs, supportedLanguages } from '../src/i18n/locales/index.js';
import { languageOptions } from '../src/i18n/index.js';
import { steps } from '../src/tutorial/steps.js';
import { guideActions } from '../src/tutorial/presentation.js';
import { addonCatalog } from '../src/addons/registry.js';
import { colonAnimations, numberAnimations } from '../src/clock/clock-animations.js';

const root = fileURLToPath(new URL('../', import.meta.url));
const errors = [];
const fail = (message) => errors.push(message);
const refs = (text) => [...new Set([...text.matchAll(/\{\{([\w.]+)\}\}/g)].map((match) => match[1]))].sort();
const vars = (text) => [...new Set([...text.matchAll(/(?<!\{)\{(\w+)\}(?!\})/g)].map((match) => match[1]))].sort();
const same = (left, right) => JSON.stringify(left) === JSON.stringify(right);
const english = catalogs.en;
const keys = Object.keys(english).sort();
const addonKinds = addonCatalog.map(({ kind }) => kind);
const repeatKinds = ['none', 'daily', 'weekly', 'monthly'];
const priorities = ['high', 'medium', 'low'];
const weekdays = Array.from({ length: 7 }, (_, day) => String(day));
const dynamicKeyFamilies = {
    'addons.counterState': ['positive', 'negative', 'zero'],
    'addons.todoPriority': priorities,
};
const dynamicTemplates = {
    'addons.${addon.kind}': addonKinds.map((kind) => `addons.${kind}`),
    'addons.${item.kind}': addonKinds.map((kind) => `addons.${kind}`),
    'addons.${item.kind}Description': addonKinds.map((kind) => `addons.${kind}Description`),
    'addons.todoRepeat${this.input.repeat_kind}': repeatKinds.map((kind) => `addons.todoRepeat${kind}`),
    'addons.todoRepeat${task.repeat_kind}': repeatKinds.map((kind) => `addons.todoRepeat${kind}`),
    'addons.todoPriority${this.input.priority}': priorities.map((priority) => `addons.todoPriority${priority}`),
    'addons.todoDay${i}': weekdays.map((day) => `addons.todoDay${day}`),
    'addons.todoDay${day}': weekdays.map((day) => `addons.todoDay${day}`),
    'animation.${animation.value}': [...new Set([...colonAnimations, ...numberAnimations].map(({ value }) => `animation.${value}`))],
    'shortcuts.${shortcutActionKey(action.key)}': ['openSettings', 'quit', 'timerToggle', 'timerReset'].map((action) => `shortcuts.${action}`),
    '${step.id}.title': steps.map(({ id }) => `tutorial.${id}.title`),
    'tutorial.${key}': [], // copy.js delegates all guide keys to the catalog.
};
const requiredLanguages = ['en', 'zh-Hans', 'zh-Hant', 'ja'];

if (!same(supportedLanguages, requiredLanguages)) fail('Supported language set differs from the four shipped locales');
if (!same(supportedLanguages, languageOptions.filter(({ value }) => value !== 'system').map(({ value }) => value))) {
    fail('Language picker and bundled locale files differ');
}

for (const language of supportedLanguages) {
    const catalog = catalogs[language];
    const source = readFileSync(join(root, 'src', 'i18n', 'locales', `${language}.js`), 'utf8');
    const declarations = [...source.matchAll(/^\s*"([^"\n]+)":/gm)].map((match) => match[1]);
    if (declarations.length !== new Set(declarations).size) fail(`${language}: duplicate key declaration`);
    const localeKeys = Object.keys(catalog).sort();
    if (declarations.length !== localeKeys.length) fail(`${language}: use one quoted declaration per key`);
    for (const key of keys.filter((key) => !(key in catalog))) fail(`${language}: missing ${key}`);
    for (const key of localeKeys.filter((key) => !(key in english))) fail(`${language}: extra ${key}`);
    for (const key of localeKeys) {
        const value = catalog[key];
        if (typeof value !== 'string' || !value.trim()) { fail(`${language}: empty or invalid ${key}`); continue; }
        const withoutPlaceholders = value.replace(/\{\{[\w.]+\}\}/g, '').replace(/\{\w+\}/g, '');
        if (/[{}]/.test(withoutPlaceholders)) fail(`${language}: malformed placeholder in ${key}`);
        if (!same(vars(value), vars(english[key] ?? ''))) fail(`${language}: variables differ in ${key}`);
        if (!same(refs(value), refs(english[key] ?? ''))) fail(`${language}: control references differ in ${key}`);
        for (const reference of refs(value)) if (!(reference in catalog)) fail(`${language}: ${key} refers to missing ${reference}`);
    }
}

function visit(key, chain = []) {
    if (chain.includes(key)) { fail(`Reference cycle: ${[...chain, key].join(' -> ')}`); return; }
    for (const reference of refs(english[key] || '')) visit(reference, [...chain, key]);
}
for (const key of keys) visit(key);
for (const [prefix, suffixes] of Object.entries(dynamicKeyFamilies)) {
    for (const suffix of suffixes) if (!(`${prefix}${suffix}` in english)) fail(`Missing dynamic key ${prefix}${suffix}`);
}
for (const [template, expanded] of Object.entries(dynamicTemplates)) {
    for (const key of expanded) if (!(key in english)) fail(`Dynamic lookup ${template} can request missing ${key}`);
}

// A step naming a control must use its actual UI key in every locale.
const guideControls = {
    minimize: ['app.minimize'],
    language: ['general.language'],
    system: ['general.system'],
    welcomeBody: ['tab.general'],
    doneBody: ['palette.title', 'app.settings', 'tab.general'],
    paletteOffAfterTour: ['palette.title', 'app.settings', 'tab.general'],
    'move-clock.title': [],
    'open-menu.title': [],
    'open-settings.title': ['app.settings'],
    'add-date.title': ['addons.date'],
    'add-timer.title': ['addons.timer'],
    'move-addon.title': [],
    'combine.title': ['addons.date', 'addons.timer'],
    'split.title': ['addons.split', 'addons.combined'],
    'menu-timer.title': ['addons.timer'],
    'change-modifier.title': ['shortcuts.modifier'],
    'enable-palette.title': ['palette.title'],
    'use-palette.title': ['palette.title'],
};
for (const step of steps) {
    const title = `${step.id}.title`;
    if (!(title in guideControls)) fail(`Guide step ${title} needs a control-reference declaration`);
    const actions = guideActions[step.id];
    if (!Array.isArray(actions) || actions.length === 0) { fail(`Guide step ${step.id} needs action rows`); continue; }
    for (const action of actions) {
        const message = `tutorial.${action.key}`;
        if (!(message in english)) { fail(`Guide action ${message} is missing`); continue; }
        const hint = action.hint;
        const labels = hint?.labels || (hint?.label && hint.type !== 'gesture' ? [hint.label] : []);
        for (const label of labels) {
            if (!(label in english)) fail(`Guide hint ${action.key} names unknown control ${label}`);
            if (!refs(english[message]).includes(label)) fail(`Guide action ${message} must reference its hinted control ${label}`);
        }
        if (hint?.type === 'gesture' && !(`tutorial.${hint.label}` in english)) fail(`Guide gesture ${hint.label} is missing`);
    }
}
for (const id of Object.keys(guideActions)) if (!steps.some((step) => step.id === id)) fail(`Guide actions have unknown step ${id}`);
for (const [message, required] of Object.entries(guideControls)) {
    if (!(`tutorial.${message}` in english)) fail(`Guide control declaration has no tutorial.${message} message`);
    for (const language of supportedLanguages) {
        const actual = refs(catalogs[language][`tutorial.${message}`] || '');
        if (!same(actual, [...required].sort())) fail(`${language}: tutorial.${message} must reference ${required.join(', ') || '(no controls)'}`);
    }
}

function sourceFiles(folder) {
    return readdirSync(folder).flatMap((name) => {
        if (['doc', 'locales', 'tests', 'node_modules'].includes(name)) return [];
        const path = join(folder, name);
        return statSync(path).isDirectory() ? sourceFiles(path) : /\.(?:js|html)$/.test(name) && !name.endsWith('.test.js') ? [path] : [];
    });
}
for (const path of [...sourceFiles(join(root, 'src')), ...sourceFiles(join(root, 'windows'))]) {
    const source = readFileSync(path, 'utf8');
    const patterns = [
        /data-i18n-(?:text|title|aria-label|placeholder)=["']([^"']+)["']/g,
        /\bt\(\s*["']([\w.-]+)["']/g,
        /\btranslate\(\s*[^,)\n]+,\s*["']([\w.-]+)["']/g,
    ];
    for (const pattern of patterns) for (const match of source.matchAll(pattern)) {
        const key = path.endsWith(`${join('windows', 'tutorial.html')}`) && pattern === patterns[1]
            ? `tutorial.${match[1]}` : match[1];
        if (!(key in english) && !(key in dynamicKeyFamilies)) fail(`${relative(root, path)}: unknown translation key ${key}`);
    }
    for (const pattern of [/\bt\(\s*`([^`]+)`/g, /\btranslate\(\s*[^,\n]+,\s*`([^`]+)`/g]) {
        for (const match of source.matchAll(pattern)) {
            if (!(match[1] in dynamicTemplates)) fail(`${relative(root, path)}: declare dynamic translation lookup ${match[1]}`);
        }
    }
    for (const match of source.matchAll(/\bt\(\s*["']([\w.-]+)["']\s*\+/g)) {
        if (!(match[1] in dynamicKeyFamilies)) fail(`${relative(root, path)}: declare concatenated translation lookup ${match[1]}`);
    }
}

// The native tray cannot import JavaScript; enforce parity for its shared Quit action.
const tray = readFileSync(join(root, 'src-tauri', 'src', 'windows', 'tray.rs'), 'utf8');
for (const language of supportedLanguages) {
    const match = language === 'en'
        ? tray.match(/_ => \("([^"]+)", "([^"]+)"\)/)
        : tray.match(new RegExp(`"${language}" => \\(\"([^\"]+)\", \"([^\"]+)\"\\)`));
    if (!match) { fail(`Tray: missing ${language} label`); continue; }
    if (match[1] !== catalogs[language]['app.quit']) fail(`Tray: ${language} Quit differs from app.quit`);
    if (!match[2].toLocaleLowerCase().includes(catalogs[language]['app.settings'].toLocaleLowerCase())) {
        fail(`Tray: ${language} tooltip does not use the Settings name`);
    }
}

if (errors.length) {
    for (const error of errors) console.error(`i18n: ${error}`);
    process.exitCode = 1;
} else {
    console.log(`i18n: ${keys.length} keys across ${supportedLanguages.length} languages verified`);
}
