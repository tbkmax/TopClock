### TODO 1: basic feature implementations, On top clock
- [x] create a always on top clock, with transparent window (only show the clock itself)
- [x] the default is white font color, with black outline (both of this should be setting in future, now don't need)
- [x] follow DESIGN.md
- [x] when user hold ctrl can drag and move the clock
- [x] when user ctrl + right click will show the drop down menu, now only show the quit
- [x] add animation for drop down menu (reference alpine.js style animation for that)
- [x] clock should also have animation

### TODO 2: setting window
- [x] when open it will create a icon in indicator bar, which click there will open setting page, right click will show the menu, currently only have quit
- [x] setting page should be follow DESIGN.md and use Alpine.js code reference include the animations
- [x] the minimize, and close button and window itself should also be part of design not using Windows own one
- [x] no full screen button, the size should not be able to change
- [x] the setting page should have different tab, which will include: Clock, Add-on, Shortcut, General
- [x] Clock tab is for setting like blink or not, font color, outline color, size..... should be reflect to the real one while changing (Not implment all of this right now, do few simple one create place holder fo rest)
- [x] Add-on tab is for like below clock can let user add timer or other region's clock (Not implement right now)
- [x] Shortcut tab, list all the shortcut
- [x] General tab is for setting like turn on open this when PC open or that kind of settings
- [x] add when user hold ctrl right click also will show setting
- [x] increase setting window size to discord like, which mainly for future better add-on report (I will want to let add-on counter can show graph and other better TODO list display, this just mention for design not ask for do in this time), which I expect in add-on will have right side discord user like which function as now's layout configure, and remove edit let user click specific add-on will show the detail or any information in middle (which right side only handle layout, on/off, adding add-on). Follow DESIGN.md. For clock, Shortcuts, General as spent sometimes to design improvements (please search internet if there is Alpine.js example for references) based on larger setting window size (now can have better separation of setting to put related setting together to let UI more readable for user), for layout should generate few possible direction design for decisions

### TODO 3: Clock tab in setting
- [x] 24 or 12 hour time should be this page, and for 12 let user choose have AM PM or not
- [x] let user can set hour minute second in what every they like (can be H:M:S H:M M:S H M S)
- [x] also add outline size change slider
- [x] let user can choose font, make sure this app can run fully offline, so use font from user's PC's font family as default (but also add other modern way but if can't reach just make sure it will not have issues)
- [x] and make the current animation as default but search for Alpine.js and adding more animation choice (the color or other setting about animation should try to align with DESIGN.md)
- [x] at the bottom add a reset position button, which put clock to the center to prevent user place clock to some where unreachable (Consider about Multiple Displays support (which reset position will reflect on all display))
- [x] add default transparency settings (not when mouse on one, is default transparency, which by default is 0%), this transparency is including add-on (not include sub menu and palette)
- [x] a switch of that only show clock when reach on the hour, and if that is on also have another option to also shows on 30, which default is off, and when that switch on will show 1 minute long and hide, the hide is include add-on, but if turn on mouse palette that will still appear

### TODO 4: General tab in setting
- [x] place a button to open where all setting file were locate in this PC
- [x] currently the clock will only display in main display, which when user have multiple screen it won't show it other, make it by default will show on all display (even user plug in new screen after app open show detect and shows) (also position of each screen can be customizable and should be remember). For this on in general tab, add a setting that will have check box for user to select which screen to show the clock (which default will check all the box)

### TODO 5: Add-on tab
- [x] 2026-12-13 Todo List improvements: projects with No project and All views, colors, deletion choices, and connected or single-task transfer; visual dependency graphs with edge insertion and deletion rewiring; creation/completion timestamps, priority, managed tags, search, due filters, persistent manual order, and No/in-progress/completed states. Recurring occurrences generate independently through the configurable week horizon, with optional end date and scoped edits/deletion; large missed batches require Keep or Skip. Optional due time and off-by-default overdue alerts use the shared notification inbox. Start reminders and planned state were removed by product decision. See the [implementation plan](feature/TODO_LIST_IMPROVEMENT_PLAN.md); native Windows live acceptance remains in the folder backlogs.
- [x] 2026-11-17 combine system update 1: a combined card has separate switches for both members and a Combined control that shows on when either member is on; clicking it turns both off, then back on together. Mixed member states stay paired. The menu shows separate Combined-marked switches; the palette uses a compact chain mark and a full selected-label readout. One visible member is centered at the paired size. Frontend and Rust checks pass; live Windows behavior remains in the [combined add-on backlog](../src/doc/backlog.md#combined-add-on-live-acceptance).
- [x] 2026-11-13 Counter fix: positive and negative balances use blue and red while running, and lighter blue and red when stopped, so the activity state is clearer at small text sizes. The same colors appear in the clock and Settings preview.
- [x] Design add-on system which user can add or remove the add-on which in this TODO will be consider as default add-on
- [x] Add-on can be place up or down of clock usually will be smaller text or even button to change any feature
- [x] Add-on will share space in up and down of clock which always consider about how to place it to make sure there is no conflict
- [x] dashboard: has place for user to customize the order of add-on that is turn on and text size of add-on, which for example add-on date and add-on
- [x] Add-on 1: date: when turn on can choose y-m-d or m-d or even d
- [x] Add-on 2: region clock: when turn on can choose which other region's time, text size will control in dashboard, the clock animation or design will follow the clock setting in clock tab (when change in clock tab here should also reflect)
- [x] Add-on 3: timer: when turn on will have a timer, which can set the shortcut for start stop and reset; all shortcut settings are configured exclusively in the Shortcut tab, not in the Add-on tab. Also when user press ctrl (which this key is configure in shortcut also) and click that timer it can start or stop the timer, and ctrl + right click's drop down menu will show reset timer also (only if this add on is turn on)
- [x] Add-on 4: Progress bar: a bar that user can set the progress which have several mode: 1. date progress mode (user can set start date and end date, which start date by default will be set that day, and progress bar will display based on start date, current date, end. which color will change in period it is in starting period, near half, and close to end data and finished color). 2. time progress (user can set start time and end time, and this one will restart everyday if not turn off (for example start=2am end=3am, than after everyday before 2am is 0 progress, between 2 and 3 bar will in progress, after 3am will stay finished until next day), for this mode time progress will have option of auto hide after finished (which still set around 1 minutes after finished and hide), also this time progress mode can set multiple start and end time set, and finished hide will only happened when all of it in one day is finished, will have finished animation to remind user that it is finished, other than that is similar to date progress), which this add-on can have multiple (for example user want one time progress and one date progress) animation and style of progress bar should use reference of example of Alpine.js and DESIGN.md
- [x] Add-on 5: Counter (name it if there is any better one): add a add-on that this add-on will hold a timer that user can start in both directions, for example when user can use this as a counter toward playing decrease and working increase that time, which this timer should accept the minus and positive state, that this is for long use so it should able to auto change time scale, that should consider if user have serval hour should change to day : hour, in start should be hour : minute, if hour grow to 3 digits change to day : hour, if that is within 1 hour than hour : minute, should have reset button but should have notification to ask user are you sure to do that, in on-top layout when it is minus don't use minus sign use color to inform user (so check design.md to choose positive and negative color), also for submenu should only have start positive and start negative (name it better if there is) should not have reset, reset should only in add-on setting page, this timer should not automatically reset if user restart or close app, if user quit top clock before stop this counter just stop and save it automatically, this counter's timer is nothing relate to other timer or progress's time count
- [x] Add-on 5 fix 1: Counter now shows a blue glyph glow while counting up or red while counting down, independently of its signed text color. The app-wide slider in catalog-only Counter Details adjusts intensity from 0% to 100%; its 50% default uses the clock's Ctrl shadow opacities with a tighter blur. The effect stays on Counter in a combined row and disappears on Stop. Live Windows appearance checks remain in the [Counter acceptance backlog](../src/doc/backlog.md#counter-live-windows-acceptance).
- [x] combine feature: in add-on page let drag add-on can put one add-on on another add-on which means it will show add-on left and right (some add-on are not allow, for example progress bar), in that case the ratio of size will keep, that two will combine to one card which turn on and off is together, and both will still have edit menu but that combine card one time should only allow one of the to open edit bar, and it will have another new shared size use for adjust size, and the drag button will exist for left add-on and right add-on that it can use for switch left and right or drag out to let it go back to 2 separate card (in that case just delete shared size)
- [x] progress bar update 1: when progress is turn on and mod is countdown ctrl+right click menu will show progress name > and start pause and a quick set time button (like 10 min, 30 min, 60 min), and this will only show in menu when progress is turn on and is set to countdown, make sure the state change of start and pause will also sync with the start pause button in settings pages and multi progress will not have issues or conflict
- [x] add submenu for timer: base on progress bar update 1, which when timer is on no matter is stopwatch or countdown will show mode which user can switch there, in both mode will have reset, and in stopwatch mode will have start and pause, and in countdown mode just do like progress bar countdown which it will have detail page for modify presets, and same set style
- [x] Add-on Counter database change: Add local Counter transition and interval history for future graphs while preserving its signed balance and current behavior. This is the first database step, distinct from Tracker's future source detection and per-app history. Follow the [Counter database implementation plan](plan/COUNTER_DATABASE_CHANGE.md).
- [x] Add-on Todo List: add a Todo list add-on that in setting page can add new or set complete, completed one will stay for few minutes after mark completed and auto put that to achieve after that, for on top UI it is not combine able and when user click specific TODO with ctrl it means mark complete and the one mark completed should go to the button, for sub menu and palette should be possible to add new and like other add-on have show and hide switch, and in setting have another feature that will have `only display when pressing Interaction Modifier mode` (also will add to other so design architecture for long term reuseable way), and have a feature that can set daily, weekly, monthly TODO, or set daily in specific day, for sub menu and palette's add new only means add a TODO it will shows a screen to do that for TODO have name, due date, repeat (daily weekly monthly) description, default is no due date no repeat which after user reach that add TODO window user normally just need to type what directly and press enter if they don't want to do anything, TODO list display can set that display today only or include any week in future (default display up to 2 weeks), for on top UI of each TODO left most is place to mark done middle is name right most is an color ball indicator that gray means no due date red mean overdue yellow means due Today Blue means any other that have due date, the order is overdue -> gray -> due today -> any other, when ctrl + click mark done means mark done but when click TODO itself means open a card that include detail info about that. Also be consider about UI design in on top because to much word might be hard to read, default will let `only display when pressing Interaction Modifier mode` stay on, and have a background window for that TODO (find a better design that with dark color but also modern a little bit transparent style), for now that background don't use in always shows mode
- [x] every add-on will have `only display when pressing Interaction Modifier mode`, default is off, and is separate with different add-on
- [x] Add-on Todo List improve: better UI
- [x] Add-on Todo List improve: better add todo input

### TODO 6: Rename project, fix Readme, add icon
- [x] read though the project and suggest the better names that is not used (should list more than 5)
- [x] after select by user fix name use in this project include readme
- [x] generate icon based on project and name select by user using svg and replace the ico files 
- [x] fix Readme to modern simple README, include a banner  


### TODO 7: Shortcut Tab
- [x] Dedicated Shortcuts tab added to Settings with full ClickHouse / DESIGN.md styling
- [x] All shortcuts (including add-on shortcuts) are configured exclusively in the Shortcut tab
- [x] Clear visual separation between TopClock default shortcuts box and Add-on shortcuts box
- [x] Configurable interaction modifier key (`Ctrl`, `Alt`, `Shift`) polled natively in Win32 pointer monitor
- [x] Interactive key recording and "Clear" (unbind to None / no shortcut) functionality
- [x] Automated internal conflict detection flagging duplicate key combinations across actions
- [x] Add-on shortcuts locked/disabled when add-on is turned off, and editable when turned on
- [x] "Reset All Shortcuts to Default" action button
- [x] Dropdown menu dynamically displays configured hotkeys

### TODO 8: Update system
- [x] Lightweight GitHub Releases API update reminder (Option 1) without internal dropper/self-replacement code, keeping binary 100% free of Windows Defender heuristic flags
- [x] Zero corporate key purchases or private signing key management needed
- [x] General preferences UI additions:
  - Dynamic version indicator (`v0.0.0` default in dev)
  - Automatic update check toggle switch (`auto_check_updates` persisted in settings)
  - Software Updates status display with semver comparison against GitHub Releases
  - "Check for updates" manual check button
  - "Download Update ↗" action button opening the release page directly in the default browser
- [x] Fast GitHub Actions release workflow publishing NSIS setup installer, portable executable, and SHA-256 checksums
- [x] Detailed documentation and step-by-step guide added to `doc/UPDATE_SYSTEM.md`

### TODO 11: Pages
- [x] create github pages for a home page and (and home page should have access point direct to microsoft store download page) a tab for tutorial/guide of how to use, follow doc/DESIGN.md, write into pages folder, search for reference of Alpine.js example to apply the design and animation.
- [x] create svg or screenshot if needed, or use any exist assets
- [x] have tab for specific how to use for each add-on (home page is for general how to use like ctrl + drag to move clock and how to reset position, how to adjust setting)
- [x] have tab for specific detail about what update in each versions
- [x] use github pages publish it
- [x] update microsoft store side description to include this

### TODO 12: Mouse palette (General and Shortcuts)
- [x] Run the [mouse palette live Windows acceptance](../src/doc/backlog.md#mouse-palette-live-windows-acceptance), including modifier conflicts, three-ring actions, cancellation, Settings save-and-close, multi-display behavior, click-through, tray, and position restore. The palette is a global control surface configured in General and Shortcuts; it has no Add-on instance. See the [feature record](feature/MOUSE_PALETTE_PLAN.md).

### TODO 13: First install tutorial
- [x] add a first install interactive tutorial, that will guide how to use assume that user know nothing about this program, and this tutorial will be possible to start again in general page, tutorial list:
- [x] 1. how to move clock
- [x] 2. how to open submenu
- [x] 3. how to open setting
- [x] 4. how to add add-on (use date and timer as example)
- [x] 5. how to move add-on's position
- [x] 6. how to add combine add-on and split combine add-on (Date and timer)
- [x] 7. how to use submenu to control add-on
- [x] 8. how to change ctrl to other keys
- [x] 9. how to use mouse palette (turn it on and use it; mention it can be turned off anytime in General)
- [x] make sure the user can skip tutorial at the beginning or any steps, and in first start tutorial screen should be possible to set language
- [x] Add any of necessary part that I forgot to mention
- [x] fix other languages specific name didn't fit same in tutorial and real name 

### TODO 14: Notification Tab
- [x] create a Notification page, it should have button to click to open setting page, but the default UI for Notification Tab should be clean, only have notification, setting button. notification will have read and unread state, and each notification will have send from which add-on, and what message. For UI difference in read and unread notification should be clear that for order unread will be at top and read will go to button and order in read and unread also order by when it sent. each notification card will also have delete button. UI design should follow DESIGN.md. For where entry of notification page should be will be replace where it is "CLOCK RUNNING v?.?.?" places completely (also don't need that green light use to show it works), and notification should use icon only and also consider the icon for if there is notification. For unread and read notification's difference should be different (read should not attract user's attention). for send from which add-on's add-on name should user some UI design to make it clear no just pure text. 
- [x] Notification system: create a notification system that can use by different add-on, in general user can set that: how notification show (sound only, message only, sound+message(default)), what notification sound (user can pick, prepare different for user to pick), also consider about for rare case if two add-on send notification in exactly same time can handle well. For notification that only show sound will leave that notification as unread, but if notification have message it will mark read in Notification Tab even user didn't open Notification Tab. In add-on site will have permission to set notification always as read to prevent remind in Notification Tab (for example for timer that won't show any valuable message and normally only need sound to remind). And Notification system can accept add-on to set customize sound (which add-on page user can set different sound provide by add-on), but in notification setting can also set force all Notification use user set in Notification setting page (default off). have auto delete read Notification feature, default is 1 hour, user can set 1 hour, 1 day, 1 week, 1 month, never. add-on side also have can decide how notification show (sound only, message only, sound+message), which notification setting also can set force all Notification use user set in Notification setting. Also consider this system's different language capability issues, I currently think about to make it decide by add-on that sending and the message, other than user customize message will be possible to change language auto after change app language. Add-on can set notification that have to be hit check.
- [x] Notification: Notification will not use window build-in one, it will be possible for each add-on have it own UI, for example for timer will like IPhone's timer which will have button for make sure user really see that timer when finished or remind me laster (snooze) and stop directly, so different add-on have some right to decide the UI it shows and button it has. the window it self will be TODO list window likes (if window it self is reuseable than user that directly or create a class and let both use that class for better management in future), which I expected different from TODO window can choose position, Notification will always in the most button (I user TODO list window as example to make sure if someone usually place TopClock at button of screen will also possible to let Notification shows correctly)
