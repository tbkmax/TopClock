// Tutorial copy is kept with the feature. Rows are English, Simplified Chinese,
// Traditional Chinese, and Japanese, matching the app's language resolver.
const languageIndex = { en: 0, 'zh-Hans': 1, 'zh-Hant': 2, ja: 3 };

const copy = {
    guideBrand: [' / GUIDE', ' / 教程', ' / 教學', ' / ガイド'],
    minimize: ['Minimize', '最小化', '最小化', '最小化'],
    closeGuide: ['Close guide', '关闭教程', '關閉教學', 'ガイドを閉じる'],
    getStarted: ['GET STARTED', '开始使用', '開始使用', 'はじめに'],
    welcome: ['Welcome to TopClock', '欢迎使用 TopClock', '歡迎使用 TopClock', 'TopClock へようこそ'],
    welcomeBody: ['Learn the real controls in a short guided tour. Your changes will be saved. You can replay it later from General.', '通过简短教程练习实际操作。您的更改会保存。以后可从“常规”重新开始。', '透過簡短教學練習實際操作。您的變更會儲存。之後可從「一般」重新開始。', '実際の操作を短いガイドで練習します。変更は保存されます。後で「一般」から再開できます。'],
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
    doneBody: ['Your clock and add-on changes are saved. Open General to replay this guide any time.', '时钟和附加功能的更改已保存。随时可从“常规”重播教程。', '時鐘和附加功能的變更已儲存。隨時可從「一般」重播教學。', '時計とアドオンの変更は保存されました。「一般」からいつでも再開できます。'],
    paletteOffAfterTour: ['Mouse palette is off after the last step. To use its key again, turn Mouse palette on in Settings > General.', '完成最后一步后，鼠标调色盘处于关闭状态。要再次使用其按键，请在“设置 > 常规”中开启。', '完成最後一步後，滑鼠調色盤處於關閉狀態。要再次使用其按鍵，請在「設定 > 一般」中開啟。', '最後のステップでマウスパレットは無効になっています。キーを再び使うには「設定 > 一般」で有効にしてください。'],
    finish: ['Finish', '完成', '完成', '完了'],
    'move-clock.title': ['Move the clock', '移动时钟', '移動時鐘', '時計を移動'],
    'move-clock.body': ['Hold {modifier} and drag the desktop clock to a new position. Clicks pass through it when the key is released.', '按住 {modifier} 并拖动桌面时钟。松开按键后，点击会穿透时钟。', '按住 {modifier} 並拖曳桌面時鐘。放開按鍵後，點擊會穿透時鐘。', '{modifier} を押しながらデスクトップの時計をドラッグします。キーを離すとクリックは時計を通過します。'],
    'open-menu.title': ['Open the clock menu', '打开时钟菜单', '開啟時鐘選單', '時計のメニューを開く'],
    'open-menu.body': ['Hold {modifier} and right-click the clock. This menu contains Settings and add-on controls.', '按住 {modifier} 并右键单击时钟。菜单包含设置和附加功能控制。', '按住 {modifier} 並以右鍵點擊時鐘。選單包含設定與附加功能控制。', '{modifier} を押しながら時計を右クリックします。設定とアドオン操作が表示されます。'],
    'open-settings.title': ['Open Settings', '打开设置', '開啟設定', '設定を開く'],
    'open-settings.body': ['Choose Settings in the clock menu. You can also left-click the TopClock tray icon.', '在时钟菜单中选择“设置”。也可以左键单击托盘中的 TopClock 图标。', '在時鐘選單中選擇「設定」。也可以按一下系統匣中的 TopClock 圖示。', '時計のメニューから「設定」を選びます。トレイの TopClock アイコンを左クリックしても開けます。'],
    'add-date.title': ['Add Date', '添加日期', '新增日期', '日付を追加'],
    'add-date.body': ['In Settings, open Add-ons, select Add, then add Date. It appears beside the desktop clock.', '在设置中打开“附加功能”，选择“添加”，再添加“日期”。', '在設定中開啟「附加功能」，選擇「新增」，再新增「日期」。', '設定の「アドオン」で「追加」を選び、「日付」を追加します。'],
    'add-timer.title': ['Add Timer', '添加计时器', '新增計時器', 'タイマーを追加'],
    'add-timer.body': ['Use Add in the Add-ons tab again and choose Timer.', '再次使用“附加功能”中的“添加”，选择“计时器”。', '再次使用「附加功能」中的「新增」，選擇「計時器」。', '「アドオン」の「追加」から「タイマー」を選びます。'],
    'move-addon.title': ['Move an add-on', '移动附加功能', '移動附加功能', 'アドオンを移動'],
    'move-addon.body': ['Drag the grip on Date or Timer in the right layout rail. Drop it above or below the clock, or change their order.', '拖动右侧布局栏中日期或计时器的手柄，将其放在时钟上方、下方或改变顺序。', '拖曳右側配置欄中日期或計時器的把手，將其放在時鐘上方、下方或改變順序。', '右側の配置欄で日付かタイマーのハンドルをドラッグし、時計の上下や順番を変えます。'],
    'combine.title': ['Combine Date and Timer', '组合日期和计时器', '組合日期與計時器', '日付とタイマーを結合'],
    'combine.body': ['Drag one add-on onto the middle of the other add-on card in the layout rail.', '在布局栏中将一个附加功能拖到另一个卡片的中间。', '在配置欄中將一個附加功能拖到另一個卡片的中間。', '配置欄で一方をもう一方のカード中央へドラッグします。'],
    'split.title': ['Split the combination', '拆分组合', '拆分組合', '結合を解除'],
    'split.body': ['Select Split on the Combined card. Date and Timer become separate again.', '在“组合”卡片上选择“拆分”，日期和计时器会再次分开。', '在「組合」卡片上選擇「拆分」，日期和計時器會再次分開。', '「結合」カードで「分割」を選びます。日付とタイマーが再び別々になります。'],
    'menu-timer.title': ['Control Timer from the menu', '从菜单控制计时器', '從選單控制計時器', 'メニューでタイマーを操作'],
    'menu-timer.body': ['Hold {modifier}, right-click the clock, and choose a Timer Start or Pause action. You can control add-ons without opening Settings.', '按住 {modifier}，右键单击时钟，然后选择计时器的开始或暂停。', '按住 {modifier}，以右鍵點擊時鐘，然後選擇計時器的開始或暫停。', '{modifier} を押しながら時計を右クリックし、タイマーの開始または一時停止を選びます。'],
    'change-modifier.title': ['Change the interaction key', '更改交互按键', '變更互動按鍵', '操作キーを変更'],
    'change-modifier.body': ['In Settings > Shortcuts, choose a different Interaction Modifier. Use that key for clock dragging and right-clicking afterward.', '在“设置 > 快捷键”中选择其他交互修饰键。之后用新按键拖动或右键单击时钟。', '在「設定 > 快速鍵」中選擇其他互動修飾鍵。之後用新按鍵拖曳或右鍵點擊時鐘。', '設定の「ショートカット」で別の操作用修飾キーを選びます。以後はそのキーで時計を操作します。'],
    'enable-palette.title': ['Turn on the mouse palette', '开启鼠标调色盘', '開啟滑鼠調色盤', 'マウスパレットを有効化'],
    'enable-palette.body': ['In Settings > General, turn on Mouse palette. Its key is shown in Shortcuts and must differ from the Interaction Modifier.', '在“设置 > 常规”中开启鼠标调色盘。其按键显示在“快捷键”中，不能与交互按键相同。', '在「設定 > 一般」中開啟滑鼠調色盤。其按鍵顯示在「快速鍵」中，不能與互動按鍵相同。', '設定の「一般」でマウスパレットを有効にします。キーは「ショートカット」で確認でき、操作キーとは別にします。'],
    'use-palette.title': ['Use the mouse palette', '使用鼠标调色盘', '使用滑鼠調色盤', 'マウスパレットを使う'],
    'use-palette.body': ['Hold the palette key ({paletteKey}), move the pointer to an action, then release the key. Choose a Timer action or add-on switch.', '按住调色盘按键（{paletteKey}），将鼠标移至操作项后松开。可选择计时器操作或附加功能开关。', '按住調色盤按鍵（{paletteKey}），將游標移至操作項後放開。可選擇計時器操作或附加功能開關。', 'パレットキー（{paletteKey}）を押し、操作へポインターを動かしてから離します。タイマー操作かアドオン切替を選びます。'],
    'disable-palette.title': ['Turn off the mouse palette', '关闭鼠标调色盘', '關閉滑鼠調色盤', 'マウスパレットを無効化'],
    'disable-palette.body': ['Return to Settings > General and turn Mouse palette off. You can enable it again whenever you want.', '返回“设置 > 常规”，关闭鼠标调色盘。以后可随时重新开启。', '返回「設定 > 一般」，關閉滑鼠調色盤。之後可隨時重新開啟。', '設定の「一般」に戻り、マウスパレットを無効にします。いつでも再び有効にできます。'],
};

export function tutorialText(language, key, vars = {}) {
    const row = copy[key];
    const text = row?.[languageIndex[language] ?? 0] || row?.[0] || key;
    return text.replace(/\{(\w+)\}/g, (_, name) => String(vars[name] ?? `{${name}}`));
}
