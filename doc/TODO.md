(finished TODO will be in Completed.md, only search if necessary)
(UI design generally should follow DESIGN.md)

### TODO 1: basic feature implementations, On top clock (Completed)

### TODO 2: setting window (Partially archive in Completed)
- [x] increase setting window size to discord like, which mainly for future better add-on report (I will want to let add-on counter can show graph and other better TODO list display, this just mention for design not ask for do in this time), which I expect in add-on will have right side discord user like which function as now's layout configure, and remove edit let user click specific add-on will show the detail or any information in middle (which right side only handle layout, on/off, adding add-on). Follow DESIGN.md. For clock, Shortcuts, General as spent sometimes to design improvements (please search internet if there is Alpine.js example for references) based on larger setting window size (now can have better separation of setting to put related setting together to let UI more readable for user), for layout should generate few possible direction design for decisions

### TODO 3: Clock tab in setting (Partially archive in Completed)

### TODO 4: General tab in setting (Completed)

### TODO 5: Add-on tab (Partially archive in Completed)
- [ ] Add-on improvements: Counter rename to Tracker: Automatically detect active use of user-configured apps or websites in TopClock. Decide how to detect a running source, define "active use," measure CPU/memory cost, and check Microsoft Store requirements before implementation. for future when user manually start/pause for count up or down the session will be consider as manual (or give this type a better name). Its Details view assigns each configured source a count-up or count-down type. Record when each source is active, its type, each session, overall time, and per-source totals for future graphs. The clock shows only the currently active source's session in `HH:MM:SS`, starting at zero each time; it does not show the aggregate. Follow Counter's color treatment. Offer auto-hide when no configured source is active (default off), and show a yellow setup reminder when no source is configured. If Tracker is combined and inactive, show only the other member while keeping its alignment. TopClock alone originates detection-based Start/Stop; a future web client may display synced status or history but cannot detect local activity. Tracker storage and detection are separate from the Counter database change. See the [connected time concept](concept/CONNECTED_TIME_MODEL.md). (for future web services is not mandatory web services, the main different between user sync with or not is web will have complete graph, leaderboard, report)
- [ ] Add-on Todo List improve: project: 
- [ ] Add-on Todo List improve: specific time: 
- [ ] Add-on Todo List improve: priority: star mark
- [ ] Add-on Todo List improve: sort: by due date, by priority, created date, manual (memorize user's arrange even switch to other)
- [ ] Add-on Todo List improve: search: by title or Description or project or tag
- [ ] Add-on Todo List improve: filter: due today, overdue, due this week, no due date
- [ ] Add-on Todo List improve: tag
- [ ] Add-on Todo List improve: created date, completed time, remind system: 
- [ ] Add-on Todo List improve: Gantt Chart: 
- [ ] Counter storage compatibility exit: Keep the old v2 tables as the real Default balance during the middle releases so an accidental launch of the immediately preceding build still works. After checking Microsoft Partner Center adoption and considering GitHub/developer installs, choose a final release deliberately; the example of five updates is not a fixed deadline. Migrate pure v1/v2 and staged databases into one schema without losing names, selection, balances, or history; remove the temporary two-storage-path code only after migration and downgrade-boundary tests. Follow [the implementation and removal plan](feature/COUNTER_COMPATIBILITY_ROLLOUT.md).
- [ ] every add-on will have `only display when pressing Interaction Modifier mode`, default is off, and is separate with different add-on

### TODO 6: Rename project, fix Readme, add icon (Completed)

### TODO 7: Shortcut Tab (Completed)

### TODO 8: Update system (Completed)

### TODO9: code structure maintain (Completed)

### TODO10: Publish (Completed)

### TODO 11: Pages (Completed)

### TODO 12: Mouse palette (Completed)

### TODO 13: First install tutorial  (Partially archive in Completed)
- [ ] fix other languages specific name didn't fit same in tutorial and real name 
