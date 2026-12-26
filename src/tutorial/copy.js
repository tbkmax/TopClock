import { translate } from '../i18n/index.js';

// Tutorial messages share the UI catalog so named controls resolve through
// the same translation path as their visible labels.
export function tutorialText(language, key, vars = {}) {
    return translate(language, `tutorial.${key}`, vars);
}
