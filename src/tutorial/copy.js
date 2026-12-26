// Tutorial copy is kept with the feature. Rows are English, Simplified Chinese,
// Traditional Chinese, and Japanese, matching the app's language resolver.
// {{message.key}} inserts a label from the Settings UI's shared translations.
import { translate } from '../i18n/index.js';

const languageIndex = { en: 0, 'zh-Hans': 1, 'zh-Hant': 2, ja: 3 };

const copy = {
    guideBrand: [' / GUIDE', ' / 教程', ' / 教學', ' / ガイド'],
    minimize: ['Minimize', '最小化', '最小化', '最小化'],
    closeGuide: ['Close guide', '关闭教程', '關閉教學', 'ガイドを閉じる'],
    getStarted: ['GET STARTED', '开始使用', '開始使用', 'はじめに'],
    welcome: ['Welcome to TopClock', '欢迎使用 TopClock', '歡迎使用 TopClock', 'TopClock へようこそ'],
    welcomeBody: ['Learn the real controls in a short guided tour. Your changes will be saved. You can replay it later from {{tab.general}}.', '通过简短教程练习实际操作。您的更改会保存。以后可从“{{tab.general}}”重新开始。', '透過簡短教學練習實際操作。您的變更會儲存。之後可從「{{tab.general}}」重新開始。', '実際の操作を短いガイドで練習します。変更は保存されます。後で「{{tab.general}}」から再開できます。'],
    language: ['Language', '语言', '語言', '言語'],
    system: ['System default', '跟随系统', '跟隨系統', 'システム設定に従う'],
    start: ['Start tutorial', '开始教程', '開始教學', 'ガイドを始める'],
    skip: ['Skip tutorial', '跳过教程', '略過教學', 'ガイドをスキップ'],
    step: ['Step {number} of {total}', '第 {number} 步，共 {total} 步', '第 {number} 步，共 {total} 步', 'ステップ {number} / {total}'],
    waiting: ['Try this in TopClock to continue.', '在 TopClock 中完成此操作以继续。', '在 TopClock 中完成此操作以繼續。', 'TopClock で操作すると次へ進みます。'],
    already: ['This is already set up. Continue when ready.', '此项已设置好。准备好后继续。', '此項已設定好。準備好後繼續。', '設定済みです。準備ができたら続けてください。'],
    continue: ['Continue', '继续', '繼續', '続ける'],
    back: ['Back', '上一步', '上一步', '戻る'],
    skipStep: ['Skip this step', '跳过这一步', '略過這一步', 'このステップをスキップ'],
    stop: ['End tutorial', '结束教程', '結束教學', 'ガイドを終了'],
    done: ['You are ready to use TopClock', '您已学会使用 TopClock', '您已學會使用 TopClock', 'TopClock を使う準備ができました'],
    doneBody: ['Your changes are saved. You can turn {{palette.title}} off anytime in {{app.settings}} > {{tab.general}}, or replay this guide there.', '您的更改已保存。随时可在“{{app.settings}} > {{tab.general}}”中关闭{{palette.title}}，或重播本教程。', '您的變更已儲存。隨時可在「{{app.settings}} > {{tab.general}}」中關閉{{palette.title}}，或重播本教學。', '変更は保存されました。{{palette.title}}は「{{app.settings}} > {{tab.general}}」でいつでも無効にでき、ガイドも再開できます。'],
    paletteOffAfterTour: ['{{palette.title}} is off. To use its key, turn {{palette.title}} on in {{app.settings}} > {{tab.general}}.', '{{palette.title}}已关闭。要使用其按键，请在“{{app.settings}} > {{tab.general}}”中开启。', '{{palette.title}}已關閉。要使用其按鍵，請在「{{app.settings}} > {{tab.general}}」中開啟。', '{{palette.title}}は無効です。キーを使うには「{{app.settings}} > {{tab.general}}」で有効にしてください。'],
    finish: ['Finish', '完成', '完成', '完了'],
    'move-clock.title': ['Move the clock', '移动时钟', '移動時鐘', '時計を移動'],
    'move-clock.body': ['Hold {modifier} and drag the desktop clock to a new position. Clicks pass through it when the key is released.', '按住 {modifier} 并拖动桌面时钟。松开按键后，点击会穿透时钟。', '按住 {modifier} 並拖曳桌面時鐘。放開按鍵後，點擊會穿透時鐘。', '{modifier} を押しながらデスクトップの時計をドラッグします。キーを離すとクリックは時計を通過します。'],
    'open-menu.title': ['Open the clock menu', '打开时钟菜单', '開啟時鐘選單', '時計のメニューを開く'],
    'open-menu.body': ['Hold {modifier} and right-click the clock. This menu contains {{app.settings}} and add-on controls.', '按住 {modifier} 并右键单击时钟。菜单包含“{{app.settings}}”和附加功能控制。', '按住 {modifier} 並以右鍵點擊時鐘。選單包含「{{app.settings}}」與附加功能控制。', '{modifier} を押しながら時計を右クリックします。「{{app.settings}}」とアドオン操作が表示されます。'],
    'open-settings.title': ['Open {{app.settings}}', '打开{{app.settings}}', '開啟{{app.settings}}', '{{app.settings}}を開く'],
    'open-settings.body': ['Choose {{app.settings}} in the clock menu. You can also left-click the TopClock tray icon.', '在时钟菜单中选择“{{app.settings}}”。也可以左键单击托盘中的 TopClock 图标。', '在時鐘選單中選擇「{{app.settings}}」。也可以按一下系統匣中的 TopClock 圖示。', '時計のメニューから「{{app.settings}}」を選びます。トレイの TopClock アイコンを左クリックしても開けます。'],
    'add-date.title': ['Add {{addons.date}}', '添加{{addons.date}}', '新增{{addons.date}}', '{{addons.date}}を追加'],
    'add-date.body': ['In {{app.settings}} > {{tab.addons}}, choose + {{addons.addButton}} if {{addons.yours}} is showing. Select {{addons.addButton}} on the {{addons.date}} card. Its page opens.', '在“{{app.settings}} > {{tab.addons}}”中，若显示“{{addons.yours}}”，先点“+ {{addons.addButton}}”。点击“{{addons.date}}”卡片上的“{{addons.addButton}}”，打开详情页。', '在「{{app.settings}} > {{tab.addons}}」中，若顯示「{{addons.yours}}」，先點「+ {{addons.addButton}}」。點擊「{{addons.date}}」卡片上的「{{addons.addButton}}」，開啟詳細頁面。', '「{{app.settings}} > {{tab.addons}}」で「{{addons.yours}}」が表示中なら「+ {{addons.addButton}}」を選びます。「{{addons.date}}」カードの「{{addons.addButton}}」で詳細ページが開きます。'],
    'add-timer.title': ['Add {{addons.timer}}', '添加{{addons.timer}}', '新增{{addons.timer}}', '{{addons.timer}}を追加'],
    'add-timer.body': ['Click the {{tab.addons}} tab again to return to the layout. Choose + {{addons.addButton}}, then {{addons.addButton}} on the {{addons.timer}} card. Its page opens.', '再次点击“{{tab.addons}}”选项卡返回布局。选择“+ {{addons.addButton}}”，再点“{{addons.timer}}”卡片上的“{{addons.addButton}}”，打开详情页。', '再次點擊「{{tab.addons}}」分頁返回版面。選擇「+ {{addons.addButton}}」，再點「{{addons.timer}}」卡片上的「{{addons.addButton}}」，開啟詳細頁面。', 'もう一度「{{tab.addons}}」タブをクリックして配置画面に戻ります。「+ {{addons.addButton}}」を選び、「{{addons.timer}}」カードの「{{addons.addButton}}」で詳細ページを開きます。'],
    'move-addon.title': ['Move an add-on', '移动附加功能', '移動附加功能', 'アドオンを移動'],
    'move-addon.body': ['Click the {{tab.addons}} tab again for the centered {{addons.yours}} layout. Drag the grip on {{addons.date}} or {{addons.timer}} above or below the clock, or reorder them.', '再次点击“{{tab.addons}}”选项卡，返回居中的“{{addons.yours}}”布局。拖动“{{addons.date}}”或“{{addons.timer}}”的手柄，移到时钟上下或调整顺序。', '再次點擊「{{tab.addons}}」分頁，返回置中的「{{addons.yours}}」版面。拖曳「{{addons.date}}」或「{{addons.timer}}」的把手，移到時鐘上下或調整順序。', 'もう一度「{{tab.addons}}」タブをクリックして中央の「{{addons.yours}}」に戻ります。「{{addons.date}}」か「{{addons.timer}}」のハンドルで時計の上下や順番を変えます。'],
    'combine.title': ['Combine {{addons.date}} and {{addons.timer}}', '组合{{addons.date}}和{{addons.timer}}', '組合{{addons.date}}與{{addons.timer}}', '{{addons.date}}と{{addons.timer}}を結合'],
    'combine.body': ['On the {{addons.yours}} page, drag the grip on {{addons.date}} onto the middle of the {{addons.timer}} card, or the other way around.', '在“{{addons.yours}}”页面，将“{{addons.date}}”的手柄拖到“{{addons.timer}}”卡片中间，或反向操作。', '在「{{addons.yours}}」頁面，將「{{addons.date}}」的把手拖到「{{addons.timer}}」卡片中間，或反向操作。', '「{{addons.yours}}」画面で「{{addons.date}}」のハンドルを「{{addons.timer}}」カードの中央へドラッグします。逆でも構いません。'],
    'split.title': ['{{addons.split}} {{addons.combined}}', '{{addons.split}}{{addons.combined}}', '{{addons.split}}{{addons.combined}}', '{{addons.combined}}を{{addons.split}}'],
    'split.body': ['Select {{addons.split}} on the {{addons.combined}} card. {{addons.date}} and {{addons.timer}} become separate again.', '在“{{addons.combined}}”卡片上选择“{{addons.split}}”，“{{addons.date}}”和“{{addons.timer}}”会再次分开。', '在「{{addons.combined}}」卡片上選擇「{{addons.split}}」，「{{addons.date}}」與「{{addons.timer}}」會再次分開。', '「{{addons.combined}}」カードで「{{addons.split}}」を選びます。「{{addons.date}}」と「{{addons.timer}}」が再び別々になります。'],
    'menu-timer.title': ['Control {{addons.timer}} from the menu', '从菜单控制{{addons.timer}}', '從選單控制{{addons.timer}}', 'メニューで{{addons.timer}}を操作'],
    'menu-timer.body': ['Hold {modifier}, right-click the clock, and choose a {{addons.timer}} {{addons.start}} or {{addons.pause}} action. You can control add-ons without opening {{app.settings}}.', '按住 {modifier}，右键单击时钟，然后选择“{{addons.timer}}”的“{{addons.start}}”或“{{addons.pause}}”操作，无需打开“{{app.settings}}”。', '按住 {modifier}，以右鍵點擊時鐘，然後選擇「{{addons.timer}}」的「{{addons.start}}」或「{{addons.pause}}」操作，無須開啟「{{app.settings}}」。', '{modifier} を押しながら時計を右クリックし、「{{addons.timer}}」の「{{addons.start}}」または「{{addons.pause}}」を選びます。「{{app.settings}}」を開く必要はありません。'],
    'change-modifier.title': ['Change {{shortcuts.modifier}}', '更改{{shortcuts.modifier}}', '變更{{shortcuts.modifier}}', '{{shortcuts.modifier}}を変更'],
    'change-modifier.body': ['In {{app.settings}} > {{tab.shortcuts}}, choose a different {{shortcuts.modifier}}. Use that key for clock dragging and right-clicking afterward.', '在“{{app.settings}} > {{tab.shortcuts}}”中选择其他“{{shortcuts.modifier}}”。之后用新按键拖动或右键单击时钟。', '在「{{app.settings}} > {{tab.shortcuts}}」中選擇其他「{{shortcuts.modifier}}」。之後用新按鍵拖曳或右鍵點擊時鐘。', '「{{app.settings}} > {{tab.shortcuts}}」で別の「{{shortcuts.modifier}}」を選びます。以後はそのキーで時計を操作します。'],
    'enable-palette.title': ['Turn on {{palette.title}}', '开启{{palette.title}}', '開啟{{palette.title}}', '{{palette.title}}を有効化'],
    'enable-palette.body': ['In {{app.settings}} > {{tab.general}}, turn on {{palette.title}}. If no key is set, choose one in {{tab.shortcuts}} first. It must differ from the {{shortcuts.modifier}}.', '在“{{app.settings}} > {{tab.general}}”中开启“{{palette.title}}”。如未设置按键，请先在“{{tab.shortcuts}}”中选择，且不能与“{{shortcuts.modifier}}”相同。', '在「{{app.settings}} > {{tab.general}}」中開啟「{{palette.title}}」。如未設定按鍵，請先在「{{tab.shortcuts}}」中選擇，且不能與「{{shortcuts.modifier}}」相同。', '「{{app.settings}} > {{tab.general}}」で「{{palette.title}}」を有効にします。キーが未設定なら先に「{{tab.shortcuts}}」で選びます。「{{shortcuts.modifier}}」とは別にしてください。'],
    'use-palette.title': ['Use {{palette.title}}', '使用{{palette.title}}', '使用{{palette.title}}', '{{palette.title}}を使う'],
    'use-palette.body': ['Hold the palette key ({paletteKey}), move the pointer to an action, then release the key. Choose a {{addons.timer}} action or add-on switch.', '按住调色盘按键（{paletteKey}），将鼠标移至操作项后松开。可选择“{{addons.timer}}”操作或附加功能开关。', '按住調色盤按鍵（{paletteKey}），將游標移至操作項後放開。可選擇「{{addons.timer}}」操作或附加功能開關。', 'パレットキー（{paletteKey}）を押し、操作へポインターを動かしてから離します。「{{addons.timer}}」操作かアドオン切替を選びます。'],
};

export function tutorialText(language, key, vars = {}) {
    const row = copy[key];
    const text = row?.[languageIndex[language] ?? 0] || row?.[0] || key;
    return text.replace(/\{\{([\w.]+)\}\}/g, (_, name) => translate(language, name))
        .replace(/\{(\w+)\}/g, (_, name) => String(vars[name] ?? `{${name}}`));
}
