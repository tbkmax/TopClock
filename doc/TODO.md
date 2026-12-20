(finished TODO will be in Completed.md, only search if necessary)
(UI design generally should follow DESIGN.md)

### TODO 1: basic feature implementations, On top clock (Partially archive in Completed)
- [ ] add more language supports

### TODO 2: setting window (Completed)

### TODO 3: Clock tab in setting (Partially archive in Completed)

### TODO 4: General tab in setting (Completed)

### TODO 5: Add-on tab (Partially archive in Completed)
- [ ] Add-on improvements: Counter rename to Tracker: Automatically detect active use of user-configured apps or websites in TopClock. Decide how to detect a running source, define "active use," measure CPU/memory cost, and check Microsoft Store requirements before implementation. for future when user manually start/pause for count up or down the session will be consider as manual (or give this type a better name). Its Details view assigns each configured source a count-up or count-down type. Record when each source is active, its type, each session, overall time, and per-source totals for future graphs. The clock shows only the currently active source's session in `HH:MM:SS`, starting at zero each time; it does not show the aggregate. Follow Counter's color treatment. Offer auto-hide when no configured source is active (default off), and show a yellow setup reminder when no source is configured. If Tracker is combined and inactive, show only the other member while keeping its alignment. TopClock alone originates detection-based Start/Stop; a future web client may display synced status or history but cannot detect local activity. Tracker storage and detection are separate from the Counter database change. See the [connected time concept](concept/CONNECTED_TIME_MODEL.md). (for future web services is not mandatory web services, the main different between user sync with or not is web will have complete graph, leaderboard, report)
- [ ] (WIP) Add-on Todo List improve: better UI
- [ ] (WIP) Add-on Todo List improve: better add todo input
- [ ] (WIP) Add-on Todo List improve: Todo Template
- [ ] (WIP) Add-on Todo List improve: Gantt Chart:
- [ ] (WIP) Add-on Todo List improve: Recurring task variables
- [ ] Counter storage compatibility exit: Keep the old v2 tables as the real Default balance during the middle releases so an accidental launch of the immediately preceding build still works. After checking Microsoft Partner Center adoption and considering GitHub/developer installs, choose a final release deliberately; the example of five updates is not a fixed deadline. Migrate pure v1/v2 and staged databases into one schema without losing names, selection, balances, or history; remove the temporary two-storage-path code only after migration and downgrade-boundary tests. Then separate migration, runtime storage, transition, and read responsibilities where useful so the unified implementation remains maintainable. Follow [the implementation and removal plan](feature/COUNTER_COMPATIBILITY_ROLLOUT.md).
- [ ] Add-on: event reminder
- [ ]


### TODO 6: Rename project, fix Readme, add icon (Completed)

### TODO 7: Shortcut Tab (Completed)

### TODO 8: Update system (Completed)

### TODO9: code structure maintain (Completed)

### TODO10: Publish (Completed)

### TODO 11: Pages (Completed)

### TODO 12: Mouse palette (Completed)

### TODO 13: First install tutorial  (Partially archive in Completed)
- [ ] fix other languages specific name didn't fit same in tutorial and real name 

### TODO 14: Notification Tab (Completed)
