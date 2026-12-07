(finished TODO will be in Completed.md, only search if necessary)
(UI design generally should follow DESIGN.md)

### TODO 1: basic feature implementations, On top clock (Completed)

### TODO 2: setting window (Partially archive in Completed)
- [x] increase setting window size to discord like, which mainly for future better add-on report (I will want to let add-on counter can show graph and other better TODO list display, this just mention for design not ask for do in this time), which I expect in add-on will have right side discord user like which function as now's layout configure, and remove edit let user click specific add-on will show the detail or any information in middle (which right side only handle layout, on/off, adding add-on). Follow DESIGN.md. For clock, Shortcuts, General as spent sometimes to design improvements (please search internet if there is Alpine.js example for references) based on larger setting window size (now can have better separation of setting to put related setting together to let UI more readable for user), for layout should generate few possible direction design for decisions

### TODO 3: Clock tab in setting (Partially archive in Completed)
- [x] add default transparency settings (not when mouse on one, is default transparency, which by default is 0%), this transparency is including add-on (not include sub menu and palette)
- [x] a switch of that only show clock when reach on the hour, and if that is on also have another option to also shows on 30, which default is off, and when that switch on will show 1 minute long and hide, the hide is include add-on, but if turn on mouse palette that will still appear

### TODO 4: General tab in setting (Completed)

### TODO 5: Add-on tab (Partially archive in Completed)
- [ ] Add-on improvements: Counter rename to Tracker: Automatically detect active use of user-configured apps or websites in TopClock. Decide how to detect a running source, define "active use," measure CPU/memory cost, and check Microsoft Store requirements before implementation. for future when user manually start/pause for count up or down the session will be consider as manual (or give this type a better name). Its Details view assigns each configured source a count-up or count-down type. Record when each source is active, its type, each session, overall time, and per-source totals for future graphs. The clock shows only the currently active source's session in `HH:MM:SS`, starting at zero each time; it does not show the aggregate. Follow Counter's color treatment. Offer auto-hide when no configured source is active (default off), and show a yellow setup reminder when no source is configured. If Tracker is combined and inactive, show only the other member while keeping its alignment. TopClock alone originates detection-based Start/Stop; a future web client may display synced status or history but cannot detect local activity. Tracker storage and detection are separate from the Counter database change. See the [connected time concept](concept/CONNECTED_TIME_MODEL.md). (for future web services is not mandatory web services, the main different between user sync with or not is web will have complete graph, leaderboard, report)
- [ ] Add-on Todo List improve: project: 
- [ ] Add-on Todo List improve: specific time: 
- [ ] Add-on Todo List improve: priority: 
- [ ] Add-on Todo List improve: better search: 
- [ ] Add-on Todo List improve: better completed search: 
- [ ] Add-on Todo List improve: better completed search: 
- [ ] Add-on Todo List improve: start time, remind system: 
- [ ] Add-on Todo List improve: Gantt Chart: 
- [ ] Add-on Counter improve: Chart: 
- [ ] Counter storage compatibility exit: Keep the old v2 tables as the real Default balance during the middle releases so an accidental launch of the immediately preceding build still works. After checking Microsoft Partner Center adoption and considering GitHub/developer installs, choose a final release deliberately; the example of five updates is not a fixed deadline. Migrate pure v1/v2 and staged databases into one schema without losing names, selection, balances, or history; remove the temporary two-storage-path code only after migration and downgrade-boundary tests. Follow [the implementation and removal plan](feature/COUNTER_COMPATIBILITY_ROLLOUT.md).
- [ ] every add-on will have `only display when pressing Interaction Modifier mode`, default is off, and is separate with different add-on

### TODO 6: Rename project, fix Readme, add icon (Completed)

### TODO 7: Shortcut Tab (Completed)

### TODO 8: Update system (Completed)

### TODO9: code structure maintain (Completed)

### TODO10: Publish (Completed)

### TODO 11: Pages (Completed)

### TODO 12: Mouse palette (Completed)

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
