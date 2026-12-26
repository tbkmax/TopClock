import en from './en.js';
import zhHans from './zh-Hans.js';
import zhHant from './zh-Hant.js';
import ja from './ja.js';

export const catalogs = Object.freeze({ en, 'zh-Hans': zhHans, 'zh-Hant': zhHant, ja });
export const supportedLanguages = Object.freeze(Object.keys(catalogs));
